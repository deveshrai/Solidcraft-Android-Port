use std::cell::Cell;
use std::collections::VecDeque;
use std::hash::Hash;
use std::marker::PhantomData;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

use android_activity::input::{
    Axis, ButtonState, InputEvent, KeyAction, Keycode, MetaState, MotionAction, MotionEvent, ToolType,
};
use android_activity::{
    AndroidApp, AndroidAppWaker, ConfigurationRef, InputStatus, MainEvent, Rect,
};
use tracing::{debug, trace, warn};

use crate::cursor::Cursor;
use crate::dpi::{PhysicalPosition, PhysicalSize, Position, Size};
use crate::error;
use crate::error::EventLoopError;
use crate::event::{self, Force, InnerSizeWriter, StartCause};
use crate::event_loop::{self, ActiveEventLoop as RootAEL, ControlFlow, DeviceEvents};
use crate::platform::pump_events::PumpStatus;
use crate::platform_impl::Fullscreen;
use crate::window::{
    self, CursorGrabMode, CustomCursor, CustomCursorSource, ImePurpose, ResizeDirection, Theme,
    WindowButtons, WindowLevel,
};

mod keycodes;

// SolidCraft: the pointer behind the window event being delivered (`pointer_details`), set around
// each callback a `MotionEvent` makes.
thread_local! {
    static POINTER: Cell<Option<crate::platform::android::PointerDetails>> = const { Cell::new(None) };
}

pub(crate) fn pointer_details() -> Option<crate::platform::android::PointerDetails> {
    POINTER.with(Cell::get)
}

/// What Android says about `pointer`, with the buttons `buttons` held.
fn details(
    pointer: &android_activity::input::Pointer<'_>,
    buttons: ButtonState,
    contact: bool,
) -> crate::platform::android::PointerDetails {
    use crate::platform::android::PointerTool;
    let tool = match pointer.tool_type() {
        ToolType::Finger => PointerTool::Finger,
        ToolType::Stylus => PointerTool::Stylus,
        ToolType::Eraser => PointerTool::Eraser,
        ToolType::Mouse => PointerTool::Mouse,
        ToolType::Palm => PointerTool::Palm,
        _ => PointerTool::Unknown,
    };
    let pen = matches!(tool, PointerTool::Stylus | PointerTool::Eraser);
    let (tilt, orientation) =
        (pointer.axis_value(Axis::Tilt), pointer.axis_value(Axis::Orientation));
    crate::platform::android::PointerDetails {
        tool,
        id: pointer.pointer_id() as u64,
        barrel: pen && (buttons.stylus_primary() || buttons.secondary()),
        side: pen && (buttons.stylus_secondary() || buttons.teriary()),
        contact,
        pressure: pointer.pressure(),
        // A pen without tilt reports both as 0: that is no reading.
        tilt: (pen && (tilt != 0.0 || orientation != 0.0)).then_some((tilt, orientation)),
    }
}

/// A pen's barrel buttons as mouse buttons: the first the right button, the second the middle.
fn pen_buttons(held: ButtonState) -> ButtonState {
    let mut bits = 0;
    if held.stylus_primary() || held.secondary() {
        bits |= ndk_bits::SECONDARY;
    }
    if held.stylus_secondary() || held.teriary() {
        bits |= ndk_bits::TERTIARY;
    }
    ButtonState(bits)
}

/// `AMOTION_EVENT_BUTTON_*`, as `ButtonState` reads them.
mod ndk_bits {
    pub const SECONDARY: u32 = 1 << 1;
    pub const TERTIARY: u32 = 1 << 2;
}

/// SolidCraft: the `ButtonState` bit a pen's button sent as a key stands for: Android's stylus
/// button keys, and `KEYCODE_F21` (334, Android 15), which OPPO's Bluetooth pen sends.
fn pen_key_bit(keycode: u32) -> Option<u32> {
    const F21: u32 = 334;
    const STYLUS_BUTTON_PRIMARY: u32 = 308;
    const STYLUS_BUTTON_SECONDARY: u32 = 309;
    match keycode {
        F21 | STYLUS_BUTTON_PRIMARY => Some(ndk_bits::SECONDARY),
        STYLUS_BUTTON_SECONDARY => Some(ndk_bits::TERTIARY),
        _ => None,
    }
}

/// SolidCraft: a key the app learned as its pen's button, whether the app is learning one now, and
/// the key that came while it was: a key code in the high half, a scan code in the low one, 0 for
/// none.
static LEARNED_KEY: AtomicU64 = AtomicU64::new(0);
static LEARNING_KEY: AtomicBool = AtomicBool::new(false);
static HEARD_KEY: AtomicU64 = AtomicU64::new(0);

/// SolidCraft: the display's density as the activity last read it, 0 before it has. The glue's own
/// configuration comes from the asset manager the activity started with, which keeps the display
/// size of that moment.
static DENSITY: AtomicU32 = AtomicU32::new(0);

pub(crate) fn set_density(dpi: u32) {
    DENSITY.store(dpi, Ordering::Relaxed);
}

fn key_pair(key: u32, scan: u32) -> u64 {
    u64::from(key) << 32 | u64::from(scan)
}

pub(crate) fn set_pen_key(key: Option<(u32, u32)>) {
    LEARNED_KEY.store(key.map_or(0, |(key, scan)| key_pair(key, scan)), Ordering::Relaxed);
}

pub(crate) fn learn_pen_key(on: bool) {
    if !LEARNING_KEY.swap(on, Ordering::Relaxed) {
        HEARD_KEY.store(0, Ordering::Relaxed);
    }
}

pub(crate) fn take_heard_key() -> Option<(u32, u32)> {
    let heard = HEARD_KEY.swap(0, Ordering::Relaxed);
    (heard != 0).then_some(((heard >> 32) as u32, heard as u32))
}

/// Whether a key is the learned one: by its key code, or by its scan code when Android has no name
/// for it.
fn is_learned_key(key: u32, scan: u32) -> bool {
    let learned = LEARNED_KEY.load(Ordering::Relaxed);
    learned != 0
        && if key != 0 { (learned >> 32) as u32 == key } else { learned == key_pair(0, scan) }
}

/// SolidCraft: how long after a pen was last seen its button, sent as a key, still clicks where
/// it was: a pen's button press can take it out of hover range.
const PEN_KEY_WINDOW: Duration = Duration::from_secs(5);

/// Deliver `event` with `pointer` as the pointer behind it.
fn with_pointer<R>(pointer: crate::platform::android::PointerDetails, deliver: impl FnOnce() -> R) -> R {
    POINTER.with(|p| p.set(Some(pointer)));
    let r = deliver();
    POINTER.with(|p| p.set(None));
    r
}

pub(crate) use crate::cursor::{
    NoCustomCursor as PlatformCustomCursor, NoCustomCursor as PlatformCustomCursorSource,
};
pub(crate) use crate::icon::NoIcon as PlatformIcon;

static HAS_FOCUS: AtomicBool = AtomicBool::new(true);

/// Returns the minimum `Option<Duration>`, taking into account that `None`
/// equates to an infinite timeout, not a zero timeout (so can't just use
/// `Option::min`)
fn min_timeout(a: Option<Duration>, b: Option<Duration>) -> Option<Duration> {
    a.map_or(b, |a_timeout| b.map_or(Some(a_timeout), |b_timeout| Some(a_timeout.min(b_timeout))))
}

struct PeekableReceiver<T> {
    recv: mpsc::Receiver<T>,
    first: Option<T>,
}

impl<T> PeekableReceiver<T> {
    pub fn from_recv(recv: mpsc::Receiver<T>) -> Self {
        Self { recv, first: None }
    }

    pub fn has_incoming(&mut self) -> bool {
        if self.first.is_some() {
            return true;
        }
        match self.recv.try_recv() {
            Ok(v) => {
                self.first = Some(v);
                true
            },
            Err(mpsc::TryRecvError::Empty) => false,
            Err(mpsc::TryRecvError::Disconnected) => {
                warn!("Channel was disconnected when checking incoming");
                false
            },
        }
    }

    pub fn try_recv(&mut self) -> Result<T, mpsc::TryRecvError> {
        if let Some(first) = self.first.take() {
            return Ok(first);
        }
        self.recv.try_recv()
    }
}

#[derive(Clone)]
struct SharedFlagSetter {
    flag: Arc<AtomicBool>,
}
impl SharedFlagSetter {
    pub fn set(&self) -> bool {
        self.flag.compare_exchange(false, true, Ordering::AcqRel, Ordering::Relaxed).is_ok()
    }
}

struct SharedFlag {
    flag: Arc<AtomicBool>,
}

// Used for queuing redraws from arbitrary threads. We don't care how many
// times a redraw is requested (so don't actually need to queue any data,
// we just need to know at the start of a main loop iteration if a redraw
// was queued and be able to read and clear the state atomically)
impl SharedFlag {
    pub fn new() -> Self {
        Self { flag: Arc::new(AtomicBool::new(false)) }
    }

    pub fn setter(&self) -> SharedFlagSetter {
        SharedFlagSetter { flag: self.flag.clone() }
    }

    pub fn get_and_reset(&self) -> bool {
        self.flag.swap(false, std::sync::atomic::Ordering::AcqRel)
    }
}

#[derive(Clone)]
pub struct RedrawRequester {
    flag: SharedFlagSetter,
    waker: AndroidAppWaker,
}

impl RedrawRequester {
    fn new(flag: &SharedFlag, waker: AndroidAppWaker) -> Self {
        RedrawRequester { flag: flag.setter(), waker }
    }

    pub fn request_redraw(&self) {
        if self.flag.set() {
            // Only explicitly try to wake up the main loop when the flag
            // value changes
            self.waker.wake();
        }
    }
}

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct KeyEventExtra {}

pub struct EventLoop<T: 'static> {
    pub(crate) android_app: AndroidApp,
    window_target: event_loop::ActiveEventLoop,
    redraw_flag: SharedFlag,
    user_events_sender: mpsc::Sender<T>,
    user_events_receiver: PeekableReceiver<T>, // must wake looper whenever something gets sent
    loop_running: bool,                        // Dispatched `NewEvents<Init>`
    running: bool,
    pending_redraw: bool,
    cause: StartCause,
    ignore_volume_keys: bool,
    combining_accent: Option<char>,
    // SolidCraft: the modifiers last reported (`ModifiersChanged`) and the mouse buttons last seen
    // held, so a mouse is reported as one (cursor, buttons, wheel) instead of as a finger.
    modifiers: crate::keyboard::ModifiersState,
    mouse_buttons: ButtonState,
    // SolidCraft: a pen touched down with a barrel button held: until it lifts it is reported as
    // that button's click (a right-click for the first), as a browser reports one, not as a touch.
    pen_button_contact: bool,
    // SolidCraft: where a pen was last seen (hovering or touching), when, and what it was; whether
    // it hovers now; and the barrel buttons held as keys (`pen_key`), as `ButtonState` bits.
    pen_seen: Option<(PhysicalPosition<f64>, Instant, crate::platform::android::PointerDetails)>,
    pen_hovering: bool,
    pen_touching: bool,
    pen_key_buttons: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct PlatformSpecificEventLoopAttributes {
    pub(crate) android_app: Option<AndroidApp>,
    pub(crate) ignore_volume_keys: bool,
}

impl Default for PlatformSpecificEventLoopAttributes {
    fn default() -> Self {
        Self { android_app: Default::default(), ignore_volume_keys: true }
    }
}

impl<T: 'static> EventLoop<T> {
    pub(crate) fn new(
        attributes: &PlatformSpecificEventLoopAttributes,
    ) -> Result<Self, EventLoopError> {
        let (user_events_sender, user_events_receiver) = mpsc::channel();

        let android_app = attributes.android_app.as_ref().expect(
            "An `AndroidApp` as passed to android_main() is required to create an `EventLoop` on \
             Android",
        );
        let redraw_flag = SharedFlag::new();

        Ok(Self {
            android_app: android_app.clone(),
            window_target: event_loop::ActiveEventLoop {
                p: ActiveEventLoop {
                    app: android_app.clone(),
                    control_flow: Cell::new(ControlFlow::default()),
                    exit: Cell::new(false),
                    redraw_requester: RedrawRequester::new(
                        &redraw_flag,
                        android_app.create_waker(),
                    ),
                },
                _marker: PhantomData,
            },
            redraw_flag,
            user_events_sender,
            user_events_receiver: PeekableReceiver::from_recv(user_events_receiver),
            loop_running: false,
            running: false,
            pending_redraw: false,
            cause: StartCause::Init,
            ignore_volume_keys: attributes.ignore_volume_keys,
            combining_accent: None,
            modifiers: Default::default(),
            mouse_buttons: ButtonState(0),
            pen_button_contact: false,
            pen_seen: None,
            pen_hovering: false,
            pen_touching: false,
            pen_key_buttons: 0,
        })
    }

    fn single_iteration<F>(&mut self, main_event: Option<MainEvent<'_>>, callback: &mut F)
    where
        F: FnMut(event::Event<T>, &RootAEL),
    {
        trace!("Mainloop iteration");

        let cause = self.cause;
        let mut pending_redraw = self.pending_redraw;
        let mut resized = false;

        callback(event::Event::NewEvents(cause), self.window_target());

        if let Some(event) = main_event {
            trace!("Handling main event {:?}", event);

            match event {
                MainEvent::InitWindow { .. } => {
                    callback(event::Event::Resumed, self.window_target());
                },
                MainEvent::TerminateWindow { .. } => {
                    callback(event::Event::Suspended, self.window_target());
                },
                MainEvent::WindowResized { .. } => resized = true,
                MainEvent::RedrawNeeded { .. } => pending_redraw = true,
                MainEvent::ContentRectChanged { .. } => {
                    warn!("TODO: find a way to notify application of content rect change");
                },
                MainEvent::GainedFocus => {
                    HAS_FOCUS.store(true, Ordering::Relaxed);
                    callback(
                        event::Event::WindowEvent {
                            window_id: window::WindowId(WindowId),
                            event: event::WindowEvent::Focused(true),
                        },
                        self.window_target(),
                    );
                },
                MainEvent::LostFocus => {
                    HAS_FOCUS.store(false, Ordering::Relaxed);
                    callback(
                        event::Event::WindowEvent {
                            window_id: window::WindowId(WindowId),
                            event: event::WindowEvent::Focused(false),
                        },
                        self.window_target(),
                    );
                },
                MainEvent::ConfigChanged { .. } => {
                    let monitor = MonitorHandle::new(self.android_app.clone());
                    let old_scale_factor = monitor.scale_factor();
                    let scale_factor = monitor.scale_factor();
                    if (scale_factor - old_scale_factor).abs() < f64::EPSILON {
                        let new_inner_size = Arc::new(Mutex::new(
                            MonitorHandle::new(self.android_app.clone()).size(),
                        ));
                        let event = event::Event::WindowEvent {
                            window_id: window::WindowId(WindowId),
                            event: event::WindowEvent::ScaleFactorChanged {
                                inner_size_writer: InnerSizeWriter::new(Arc::downgrade(
                                    &new_inner_size,
                                )),
                                scale_factor,
                            },
                        };
                        callback(event, self.window_target());
                    }
                },
                MainEvent::LowMemory => {
                    callback(event::Event::MemoryWarning, self.window_target());
                },
                MainEvent::Start => {
                    // XXX: how to forward this state to applications?
                    warn!("TODO: forward onStart notification to application");
                },
                MainEvent::Resume { .. } => {
                    debug!("App Resumed - is running");
                    self.running = true;
                },
                MainEvent::SaveState { .. } => {
                    // XXX: how to forward this state to applications?
                    // XXX: also how do we expose state restoration to apps?
                    warn!("TODO: forward saveState notification to application");
                },
                MainEvent::Pause => {
                    debug!("App Paused - stopped running");
                    self.running = false;
                },
                MainEvent::Stop => {
                    // XXX: how to forward this state to applications?
                    warn!("TODO: forward onStop notification to application");
                },
                MainEvent::Destroy => {
                    // XXX: maybe exit mainloop to drop things before being
                    // killed by the OS?
                    warn!("TODO: forward onDestroy notification to application");
                },
                MainEvent::InsetsChanged { .. } => {
                    // XXX: how to forward this state to applications?
                    warn!("TODO: handle Android InsetsChanged notification");
                },
                unknown => {
                    trace!("Unknown MainEvent {unknown:?} (ignored)");
                },
            }
        } else {
            trace!("No main event to handle");
        }

        // temporarily decouple `android_app` from `self` so we aren't holding
        // a borrow of `self` while iterating
        let android_app = self.android_app.clone();

        // Process input events
        match android_app.input_events_iter() {
            Ok(mut input_iter) => loop {
                let read_event =
                    input_iter.next(|event| self.handle_input_event(&android_app, event, callback));

                if !read_event {
                    break;
                }
            },
            Err(err) => {
                tracing::warn!("Failed to get input events iterator: {err:?}");
            },
        }

        // Empty the user event buffer
        {
            while let Ok(event) = self.user_events_receiver.try_recv() {
                callback(crate::event::Event::UserEvent(event), self.window_target());
            }
        }

        if self.running {
            if resized {
                let size = if let Some(native_window) = self.android_app.native_window().as_ref() {
                    let width = native_window.width() as _;
                    let height = native_window.height() as _;
                    PhysicalSize::new(width, height)
                } else {
                    PhysicalSize::new(0, 0)
                };
                let event = event::Event::WindowEvent {
                    window_id: window::WindowId(WindowId),
                    event: event::WindowEvent::Resized(size),
                };
                callback(event, self.window_target());
            }

            pending_redraw |= self.redraw_flag.get_and_reset();
            if pending_redraw {
                pending_redraw = false;
                let event = event::Event::WindowEvent {
                    window_id: window::WindowId(WindowId),
                    event: event::WindowEvent::RedrawRequested,
                };
                callback(event, self.window_target());
            }
        }

        // This is always the last event we dispatch before poll again
        callback(event::Event::AboutToWait, self.window_target());

        self.pending_redraw = pending_redraw;
    }

    fn handle_input_event<F>(
        &mut self,
        android_app: &AndroidApp,
        event: &InputEvent<'_>,
        callback: &mut F,
    ) -> InputStatus
    where
        F: FnMut(event::Event<T>, &RootAEL),
    {
        let mut input_status = InputStatus::Handled;
        match event {
            InputEvent::MotionEvent(motion_event) => {
                let window_id = window::WindowId(WindowId);
                let device_id = event::DeviceId(DeviceId(motion_event.device_id()));
                // SolidCraft: Shift/Ctrl/Alt held with a click or a wheel turn.
                self.update_modifiers(motion_event.meta_state(), callback);
                // SolidCraft: a mouse (or a touchpad driving the pointer) moves the cursor and
                // presses buttons; only fingers and styluses are touches.
                let mouse = motion_event.pointer_count() > 0
                    && motion_event.pointer_at_index(0).tool_type() == ToolType::Mouse;
                if mouse {
                    let pointer = motion_event.pointer_at_index(0);
                    let buttons = motion_event.button_state();
                    with_pointer(details(&pointer, buttons, false), || {
                        self.handle_mouse_event(motion_event, device_id, false, callback)
                    });
                    return input_status;
                }
                // SolidCraft: a lone pen touching down with a barrel button held is that button's
                // click until it lifts.
                if motion_event.pointer_count() == 1 {
                    let pointer = motion_event.pointer_at_index(0);
                    let pen = matches!(pointer.tool_type(), ToolType::Stylus | ToolType::Eraser);
                    let buttons = motion_event.button_state();
                    let action = motion_event.action();
                    let barrel = buttons.stylus_primary()
                        || buttons.secondary()
                        || buttons.stylus_secondary()
                        || buttons.teriary();
                    if pen && action == MotionAction::Down && barrel {
                        self.pen_button_contact = true;
                    }
                    // SolidCraft: a hovering pen is the pointer, as a browser reports one: it
                    // hovers, and a barrel button clicked is that button's click at the pointer,
                    // from the press until it is let go.
                    let hover = matches!(
                        action,
                        MotionAction::HoverEnter
                            | MotionAction::HoverMove
                            | MotionAction::HoverExit
                            | MotionAction::ButtonPress
                            | MotionAction::ButtonRelease
                    );
                    if pen {
                        let at = PhysicalPosition { x: pointer.x() as f64, y: pointer.y() as f64 };
                        self.pen_seen = Some((at, Instant::now(), details(&pointer, buttons, false)));
                        self.pen_hovering = hover && action != MotionAction::HoverExit;
                        self.pen_touching =
                            !hover && !matches!(action, MotionAction::Up | MotionAction::Cancel);
                    }
                    if pen && hover && !self.pen_button_contact {
                        with_pointer(details(&pointer, buttons, false), || {
                            self.handle_mouse_event(motion_event, device_id, true, callback)
                        });
                        return input_status;
                    }
                    if pen && self.pen_button_contact {
                        let lifted = matches!(action, MotionAction::Up | MotionAction::Cancel);
                        with_pointer(details(&pointer, buttons, !lifted), || {
                            self.handle_mouse_event(motion_event, device_id, true, callback)
                        });
                        if lifted {
                            self.pen_button_contact = false;
                        }
                        return input_status;
                    }
                }

                let phase = match motion_event.action() {
                    MotionAction::Down | MotionAction::PointerDown => {
                        Some(event::TouchPhase::Started)
                    },
                    MotionAction::Up | MotionAction::PointerUp => Some(event::TouchPhase::Ended),
                    MotionAction::Move => Some(event::TouchPhase::Moved),
                    MotionAction::Cancel => Some(event::TouchPhase::Cancelled),
                    _ => {
                        None // TODO mouse events
                    },
                };
                if let Some(phase) = phase {
                    let pointers: Box<dyn Iterator<Item = android_activity::input::Pointer<'_>>> =
                        match phase {
                            event::TouchPhase::Started | event::TouchPhase::Ended => {
                                Box::new(std::iter::once(
                                    motion_event.pointer_at_index(motion_event.pointer_index()),
                                ))
                            },
                            event::TouchPhase::Moved | event::TouchPhase::Cancelled => {
                                Box::new(motion_event.pointers())
                            },
                        };

                    for pointer in pointers {
                        let contact = !matches!(
                            phase,
                            event::TouchPhase::Ended | event::TouchPhase::Cancelled
                        );
                        let about = details(&pointer, motion_event.button_state(), contact);
                        let location =
                            PhysicalPosition { x: pointer.x() as _, y: pointer.y() as _ };
                        trace!(
                            "Input event {device_id:?}, {phase:?}, loc={location:?}, \
                             pointer={pointer:?}"
                        );
                        let event = event::Event::WindowEvent {
                            window_id,
                            event: event::WindowEvent::Touch(event::Touch {
                                device_id,
                                phase,
                                location,
                                id: pointer.pointer_id() as u64,
                                force: Some(Force::Normalized(pointer.pressure() as f64)),
                            }),
                        };
                        with_pointer(about, || callback(event, self.window_target()));
                    }
                }
            },
            InputEvent::KeyEvent(key) => {
                // SolidCraft: modifiers come from the key event's meta state (Android has no
                // separate modifier events), before the key they modify.
                self.update_modifiers(key.meta_state(), callback);
                // SolidCraft: a pen's button that comes as a key (a Bluetooth pen's) is the
                // barrel button held, while the pen was just seen.
                let (code, scan) = (u32::from(key.key_code()), key.scan_code() as u32);
                // Back, Home, volume and power work on while a pen's button is being learned.
                if LEARNING_KEY.load(Ordering::Relaxed) && !matches!(code, 3 | 4 | 24 | 25 | 26 | 164) {
                    if key.action() == KeyAction::Down {
                        HEARD_KEY.store(key_pair(code, scan), Ordering::Relaxed);
                    }
                    return input_status;
                }
                let learned = is_learned_key(code, scan).then_some(ndk_bits::SECONDARY);
                if let Some(bit) = learned.or_else(|| pen_key_bit(code)) {
                    let device_id = event::DeviceId(DeviceId(key.device_id()));
                    if self.pen_key(bit, key.action() == KeyAction::Down, device_id, callback) {
                        return input_status;
                    }
                }
                match key.key_code() {
                    // Flag keys related to volume as unhandled. While winit does not have a way for
                    // applications to configure what keys to flag as handled,
                    // this appears to be a good default until winit
                    // can be configured.
                    Keycode::VolumeUp | Keycode::VolumeDown | Keycode::VolumeMute
                        if self.ignore_volume_keys =>
                    {
                        input_status = InputStatus::Unhandled
                    },
                    keycode => {
                        let state = match key.action() {
                            KeyAction::Down => event::ElementState::Pressed,
                            KeyAction::Up => event::ElementState::Released,
                            _ => event::ElementState::Released,
                        };

                        let key_char = keycodes::character_map_and_combine_key(
                            android_app,
                            key,
                            &mut self.combining_accent,
                        );

                        let logical_key = keycodes::to_logical(key_char, keycode);
                        let text = if state == event::ElementState::Pressed {
                            logical_key.to_text().map(smol_str::SmolStr::new)
                        } else {
                            None
                        };

                        let event = event::Event::WindowEvent {
                            window_id: window::WindowId(WindowId),
                            event: event::WindowEvent::KeyboardInput {
                                device_id: event::DeviceId(DeviceId(key.device_id())),
                                event: event::KeyEvent {
                                    state,
                                    physical_key: keycodes::to_physical_key(keycode),
                                    logical_key,
                                    location: keycodes::to_location(keycode),
                                    repeat: key.repeat_count() > 0,
                                    text,
                                    platform_specific: KeyEventExtra {},
                                },
                                is_synthetic: false,
                            },
                        };
                        callback(event, self.window_target());
                    },
                }
            },
            _ => {
                warn!("Unknown android_activity input event {event:?}")
            },
        }

        input_status
    }

    // SolidCraft: report the modifiers held, when they changed.
    fn update_modifiers<F>(&mut self, meta: MetaState, callback: &mut F)
    where
        F: FnMut(event::Event<T>, &RootAEL),
    {
        let modifiers = modifiers_from_meta(meta);
        if modifiers != self.modifiers {
            self.modifiers = modifiers;
            let event = event::Event::WindowEvent {
                window_id: window::WindowId(WindowId),
                event: event::WindowEvent::ModifiersChanged(modifiers.into()),
            };
            callback(event, self.window_target());
        }
    }

    // SolidCraft: a pen's button sent as a key (`pen_key_bit`) pressed or let go: the barrel's
    // click where the pen was last seen, as for a barrel button held while hovering. `false`
    // when it is not the pen's (no pen seen just now, or the pen touches): then it is a key.
    fn pen_key<F>(
        &mut self,
        bit: u32,
        down: bool,
        device_id: event::DeviceId,
        callback: &mut F,
    ) -> bool
    where
        F: FnMut(event::Event<T>, &RootAEL),
    {
        let held = self.pen_key_buttons & bit != 0;
        let Some((position, seen, about)) = self.pen_seen else { return held };
        if down && (held || self.pen_touching || seen.elapsed() > PEN_KEY_WINDOW) {
            return held;
        }
        if !down && !held {
            return false;
        }
        self.pen_key_buttons = if down { self.pen_key_buttons | bit } else { self.pen_key_buttons & !bit };
        let now = ButtonState(self.mouse_buttons.0 & !bit | (self.pen_key_buttons & bit));
        let pressed = ButtonState(self.pen_key_buttons);
        let about = crate::platform::android::PointerDetails {
            barrel: pressed.secondary(),
            side: pressed.teriary(),
            contact: false,
            ..about
        };
        let window_id = window::WindowId(WindowId);
        with_pointer(about, || {
            let mut send = |event, this: &Self| {
                callback(event::Event::WindowEvent { window_id, event }, this.window_target())
            };
            if down && !self.pen_hovering {
                send(event::WindowEvent::CursorEntered { device_id }, self);
            }
            send(event::WindowEvent::CursorMoved { device_id, position }, self);
            let before = self.mouse_buttons;
            self.mouse_buttons = now;
            for (button, was, is) in [
                (event::MouseButton::Right, before.secondary(), now.secondary()),
                (event::MouseButton::Middle, before.teriary(), now.teriary()),
            ] {
                if was != is {
                    let state =
                        if is { event::ElementState::Pressed } else { event::ElementState::Released };
                    send(event::WindowEvent::MouseInput { device_id, state, button }, self);
                }
            }
            if !down && !self.pen_hovering && self.pen_key_buttons == 0 {
                send(event::WindowEvent::CursorLeft { device_id }, self);
            }
        });
        true
    }

    // SolidCraft: a mouse event as the cursor's position, the buttons that went down or up since
    // the last one and the wheel, as winit reports a mouse on the desktop. `pen`: a pen touching
    // with a barrel button held, whose buttons are the barrel's (the first the right button, the
    // second the middle one); it leaves when it lifts.
    fn handle_mouse_event<F>(
        &mut self,
        motion_event: &MotionEvent<'_>,
        device_id: event::DeviceId,
        pen: bool,
        callback: &mut F,
    ) where
        F: FnMut(event::Event<T>, &RootAEL),
    {
        let window_id = window::WindowId(WindowId);
        let pointer = motion_event.pointer_at_index(0);
        let position = PhysicalPosition { x: pointer.x() as f64, y: pointer.y() as f64 };
        let action = motion_event.action();
        let mut send = |event, this: &Self| {
            callback(event::Event::WindowEvent { window_id, event }, this.window_target())
        };
        match action {
            MotionAction::HoverExit if !pen => {
                send(event::WindowEvent::CursorLeft { device_id }, self);
                return;
            },
            MotionAction::HoverEnter => send(event::WindowEvent::CursorEntered { device_id }, self),
            _ => {},
        }
        send(event::WindowEvent::CursorMoved { device_id, position }, self);
        if action == MotionAction::Scroll {
            // Android: positive VSCROLL is the wheel turned away from the user, positive HSCROLL
            // a scroll to the right; winit: positive moves the content right and down.
            let v = pointer.axis_value(Axis::Vscroll);
            let h = pointer.axis_value(Axis::Hscroll);
            if v != 0.0 || h != 0.0 {
                let delta = event::MouseScrollDelta::LineDelta(-h, v);
                let phase = event::TouchPhase::Moved;
                send(event::WindowEvent::MouseWheel { device_id, delta, phase }, self);
            }
            return;
        }
        // Every button whose state changed, from the state the event carries (a cancelled
        // gesture lets go of them all).
        let now = if action == MotionAction::Cancel
            || (pen && matches!(action, MotionAction::Up | MotionAction::HoverExit))
        {
            ButtonState(0)
        } else if pen {
            ButtonState(pen_buttons(motion_event.button_state()).0 | self.pen_key_buttons)
        } else {
            motion_event.button_state()
        };
        let before = self.mouse_buttons;
        self.mouse_buttons = now;
        for (button, was, is) in [
            (event::MouseButton::Left, before.primary(), now.primary()),
            (event::MouseButton::Right, before.secondary(), now.secondary()),
            (event::MouseButton::Middle, before.teriary(), now.teriary()),
            (event::MouseButton::Back, before.back(), now.back()),
            (event::MouseButton::Forward, before.forward(), now.forward()),
        ] {
            if was != is {
                let state =
                    if is { event::ElementState::Pressed } else { event::ElementState::Released };
                send(event::WindowEvent::MouseInput { device_id, state, button }, self);
            }
        }
        // A pen leaves when it lifts or goes out of range, letting go of the keys held for it.
        if pen && matches!(action, MotionAction::Up | MotionAction::Cancel | MotionAction::HoverExit) {
            self.pen_key_buttons = 0;
            send(event::WindowEvent::CursorLeft { device_id }, self);
        }
    }

    pub fn run<F>(mut self, event_handler: F) -> Result<(), EventLoopError>
    where
        F: FnMut(event::Event<T>, &event_loop::ActiveEventLoop),
    {
        self.run_on_demand(event_handler)
    }

    pub fn run_on_demand<F>(&mut self, mut event_handler: F) -> Result<(), EventLoopError>
    where
        F: FnMut(event::Event<T>, &event_loop::ActiveEventLoop),
    {
        loop {
            match self.pump_events(None, &mut event_handler) {
                PumpStatus::Exit(0) => {
                    break Ok(());
                },
                PumpStatus::Exit(code) => {
                    break Err(EventLoopError::ExitFailure(code));
                },
                _ => {
                    continue;
                },
            }
        }
    }

    pub fn pump_events<F>(&mut self, timeout: Option<Duration>, mut callback: F) -> PumpStatus
    where
        F: FnMut(event::Event<T>, &RootAEL),
    {
        if !self.loop_running {
            self.loop_running = true;

            // Reset the internal state for the loop as we start running to
            // ensure consistent behaviour in case the loop runs and exits more
            // than once
            self.pending_redraw = false;
            self.cause = StartCause::Init;

            // run the initial loop iteration
            self.single_iteration(None, &mut callback);
        }

        // Consider the possibility that the `StartCause::Init` iteration could
        // request to Exit
        if !self.exiting() {
            self.poll_events_with_timeout(timeout, &mut callback);
        }
        if self.exiting() {
            self.loop_running = false;

            callback(event::Event::LoopExiting, self.window_target());

            PumpStatus::Exit(0)
        } else {
            PumpStatus::Continue
        }
    }

    fn poll_events_with_timeout<F>(&mut self, mut timeout: Option<Duration>, mut callback: F)
    where
        F: FnMut(event::Event<T>, &RootAEL),
    {
        let start = Instant::now();

        self.pending_redraw |= self.redraw_flag.get_and_reset();

        timeout =
            if self.running && (self.pending_redraw || self.user_events_receiver.has_incoming()) {
                // If we already have work to do then we don't want to block on the next poll
                Some(Duration::ZERO)
            } else {
                let control_flow_timeout = match self.control_flow() {
                    ControlFlow::Wait => None,
                    ControlFlow::Poll => Some(Duration::ZERO),
                    ControlFlow::WaitUntil(wait_deadline) => {
                        Some(wait_deadline.saturating_duration_since(start))
                    },
                };

                min_timeout(control_flow_timeout, timeout)
            };

        let app = self.android_app.clone(); // Don't borrow self as part of poll expression
        app.poll_events(timeout, |poll_event| {
            let mut main_event = None;

            match poll_event {
                android_activity::PollEvent::Wake => {
                    // In the X11 backend it's noted that too many false-positive wake ups
                    // would cause the event loop to run continuously. They handle this by
                    // re-checking for pending events (assuming they cover all
                    // valid reasons for a wake up).
                    //
                    // For now, user_events and redraw_requests are the only reasons to expect
                    // a wake up here so we can ignore the wake up if there are no events/requests.
                    // We also ignore wake ups while suspended.
                    self.pending_redraw |= self.redraw_flag.get_and_reset();
                    if !self.running
                        || (!self.pending_redraw && !self.user_events_receiver.has_incoming())
                    {
                        return;
                    }
                },
                android_activity::PollEvent::Timeout => {},
                android_activity::PollEvent::Main(event) => {
                    main_event = Some(event);
                },
                unknown_event => {
                    warn!("Unknown poll event {unknown_event:?} (ignored)");
                },
            }

            self.cause = match self.control_flow() {
                ControlFlow::Poll => StartCause::Poll,
                ControlFlow::Wait => StartCause::WaitCancelled { start, requested_resume: None },
                ControlFlow::WaitUntil(deadline) => {
                    if Instant::now() < deadline {
                        StartCause::WaitCancelled { start, requested_resume: Some(deadline) }
                    } else {
                        StartCause::ResumeTimeReached { start, requested_resume: deadline }
                    }
                },
            };

            self.single_iteration(main_event, &mut callback);
        });
    }

    pub fn window_target(&self) -> &event_loop::ActiveEventLoop {
        &self.window_target
    }

    pub fn create_proxy(&self) -> EventLoopProxy<T> {
        EventLoopProxy {
            user_events_sender: self.user_events_sender.clone(),
            waker: self.android_app.create_waker(),
        }
    }

    fn control_flow(&self) -> ControlFlow {
        self.window_target.p.control_flow()
    }

    fn exiting(&self) -> bool {
        self.window_target.p.exiting()
    }
}

pub struct EventLoopProxy<T: 'static> {
    user_events_sender: mpsc::Sender<T>,
    waker: AndroidAppWaker,
}

impl<T: 'static> Clone for EventLoopProxy<T> {
    fn clone(&self) -> Self {
        EventLoopProxy {
            user_events_sender: self.user_events_sender.clone(),
            waker: self.waker.clone(),
        }
    }
}

impl<T> EventLoopProxy<T> {
    pub fn send_event(&self, event: T) -> Result<(), event_loop::EventLoopClosed<T>> {
        self.user_events_sender.send(event).map_err(|err| event_loop::EventLoopClosed(err.0))?;
        self.waker.wake();
        Ok(())
    }
}

pub struct ActiveEventLoop {
    pub(crate) app: AndroidApp,
    control_flow: Cell<ControlFlow>,
    exit: Cell<bool>,
    redraw_requester: RedrawRequester,
}

impl ActiveEventLoop {
    pub fn primary_monitor(&self) -> Option<MonitorHandle> {
        Some(MonitorHandle::new(self.app.clone()))
    }

    pub fn create_custom_cursor(&self, source: CustomCursorSource) -> CustomCursor {
        let _ = source.inner;
        CustomCursor { inner: PlatformCustomCursor }
    }

    pub fn available_monitors(&self) -> VecDeque<MonitorHandle> {
        let mut v = VecDeque::with_capacity(1);
        v.push_back(MonitorHandle::new(self.app.clone()));
        v
    }

    #[inline]
    pub fn listen_device_events(&self, _allowed: DeviceEvents) {}

    #[cfg(feature = "rwh_05")]
    #[inline]
    pub fn raw_display_handle_rwh_05(&self) -> rwh_05::RawDisplayHandle {
        rwh_05::RawDisplayHandle::Android(rwh_05::AndroidDisplayHandle::empty())
    }

    #[inline]
    pub fn system_theme(&self) -> Option<Theme> {
        None
    }

    #[cfg(feature = "rwh_06")]
    #[inline]
    pub fn raw_display_handle_rwh_06(
        &self,
    ) -> Result<rwh_06::RawDisplayHandle, rwh_06::HandleError> {
        Ok(rwh_06::RawDisplayHandle::Android(rwh_06::AndroidDisplayHandle::new()))
    }

    pub(crate) fn set_control_flow(&self, control_flow: ControlFlow) {
        self.control_flow.set(control_flow)
    }

    pub(crate) fn control_flow(&self) -> ControlFlow {
        self.control_flow.get()
    }

    pub(crate) fn exit(&self) {
        self.exit.set(true)
    }

    pub(crate) fn clear_exit(&self) {
        self.exit.set(false)
    }

    pub(crate) fn exiting(&self) -> bool {
        self.exit.get()
    }

    pub(crate) fn owned_display_handle(&self) -> OwnedDisplayHandle {
        OwnedDisplayHandle
    }
}

#[derive(Clone)]
pub(crate) struct OwnedDisplayHandle;

impl OwnedDisplayHandle {
    #[cfg(feature = "rwh_05")]
    #[inline]
    pub fn raw_display_handle_rwh_05(&self) -> rwh_05::RawDisplayHandle {
        rwh_05::AndroidDisplayHandle::empty().into()
    }

    #[cfg(feature = "rwh_06")]
    #[inline]
    pub fn raw_display_handle_rwh_06(
        &self,
    ) -> Result<rwh_06::RawDisplayHandle, rwh_06::HandleError> {
        Ok(rwh_06::AndroidDisplayHandle::new().into())
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub(crate) struct WindowId;

impl WindowId {
    pub const fn dummy() -> Self {
        WindowId
    }
}

impl From<WindowId> for u64 {
    fn from(_: WindowId) -> Self {
        0
    }
}

impl From<u64> for WindowId {
    fn from(_: u64) -> Self {
        Self
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct DeviceId(i32);

impl DeviceId {
    pub const fn dummy() -> Self {
        DeviceId(0)
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PlatformSpecificWindowAttributes;

pub(crate) struct Window {
    app: AndroidApp,
    redraw_requester: RedrawRequester,
}

impl Window {
    pub(crate) fn new(
        el: &ActiveEventLoop,
        _window_attrs: window::WindowAttributes,
    ) -> Result<Self, error::OsError> {
        // FIXME this ignores requested window attributes

        Ok(Self { app: el.app.clone(), redraw_requester: el.redraw_requester.clone() })
    }

    pub(crate) fn maybe_queue_on_main(&self, f: impl FnOnce(&Self) + Send + 'static) {
        f(self)
    }

    pub(crate) fn maybe_wait_on_main<R: Send>(&self, f: impl FnOnce(&Self) -> R + Send) -> R {
        f(self)
    }

    pub fn id(&self) -> WindowId {
        WindowId
    }

    pub fn primary_monitor(&self) -> Option<MonitorHandle> {
        Some(MonitorHandle::new(self.app.clone()))
    }

    pub fn available_monitors(&self) -> VecDeque<MonitorHandle> {
        let mut v = VecDeque::with_capacity(1);
        v.push_back(MonitorHandle::new(self.app.clone()));
        v
    }

    pub fn current_monitor(&self) -> Option<MonitorHandle> {
        Some(MonitorHandle::new(self.app.clone()))
    }

    pub fn scale_factor(&self) -> f64 {
        MonitorHandle::new(self.app.clone()).scale_factor()
    }

    pub fn request_redraw(&self) {
        self.redraw_requester.request_redraw()
    }

    pub fn pre_present_notify(&self) {}

    pub fn inner_position(&self) -> Result<PhysicalPosition<i32>, error::NotSupportedError> {
        Err(error::NotSupportedError::new())
    }

    pub fn outer_position(&self) -> Result<PhysicalPosition<i32>, error::NotSupportedError> {
        Err(error::NotSupportedError::new())
    }

    pub fn set_outer_position(&self, _position: Position) {
        // no effect
    }

    pub fn inner_size(&self) -> PhysicalSize<u32> {
        self.outer_size()
    }

    pub fn request_inner_size(&self, _size: Size) -> Option<PhysicalSize<u32>> {
        Some(self.inner_size())
    }

    pub fn outer_size(&self) -> PhysicalSize<u32> {
        MonitorHandle::new(self.app.clone()).size()
    }

    pub fn set_min_inner_size(&self, _: Option<Size>) {}

    pub fn set_max_inner_size(&self, _: Option<Size>) {}

    pub fn resize_increments(&self) -> Option<PhysicalSize<u32>> {
        None
    }

    pub fn set_resize_increments(&self, _increments: Option<Size>) {}

    pub fn set_title(&self, _title: &str) {}

    pub fn set_transparent(&self, _transparent: bool) {}

    pub fn set_blur(&self, _blur: bool) {}

    pub fn set_visible(&self, _visibility: bool) {}

    pub fn is_visible(&self) -> Option<bool> {
        None
    }

    pub fn set_resizable(&self, _resizeable: bool) {}

    pub fn is_resizable(&self) -> bool {
        false
    }

    pub fn set_enabled_buttons(&self, _buttons: WindowButtons) {}

    pub fn enabled_buttons(&self) -> WindowButtons {
        WindowButtons::all()
    }

    pub fn set_minimized(&self, _minimized: bool) {}

    pub fn is_minimized(&self) -> Option<bool> {
        None
    }

    pub fn set_maximized(&self, _maximized: bool) {}

    pub fn is_maximized(&self) -> bool {
        false
    }

    pub fn set_fullscreen(&self, _monitor: Option<Fullscreen>) {
        warn!("Cannot set fullscreen on Android");
    }

    pub fn fullscreen(&self) -> Option<Fullscreen> {
        None
    }

    pub fn set_decorations(&self, _decorations: bool) {}

    pub fn is_decorated(&self) -> bool {
        true
    }

    pub fn set_window_level(&self, _level: WindowLevel) {}

    pub fn set_window_icon(&self, _window_icon: Option<crate::icon::Icon>) {}

    pub fn set_ime_cursor_area(&self, _position: Position, _size: Size) {}

    pub fn set_ime_allowed(&self, allowed: bool) {
        if allowed {
            self.app.show_soft_input(true);
        } else {
            self.app.hide_soft_input(true);
        }
    }

    pub fn set_ime_purpose(&self, _purpose: ImePurpose) {}

    pub fn focus_window(&self) {}

    pub fn request_user_attention(&self, _request_type: Option<window::UserAttentionType>) {}

    pub fn set_cursor(&self, _: Cursor) {}

    pub fn set_cursor_position(&self, _: Position) -> Result<(), error::ExternalError> {
        Err(error::ExternalError::NotSupported(error::NotSupportedError::new()))
    }

    pub fn set_cursor_grab(&self, _: CursorGrabMode) -> Result<(), error::ExternalError> {
        Err(error::ExternalError::NotSupported(error::NotSupportedError::new()))
    }

    pub fn set_cursor_visible(&self, _: bool) {}

    pub fn drag_window(&self) -> Result<(), error::ExternalError> {
        Err(error::ExternalError::NotSupported(error::NotSupportedError::new()))
    }

    pub fn drag_resize_window(
        &self,
        _direction: ResizeDirection,
    ) -> Result<(), error::ExternalError> {
        Err(error::ExternalError::NotSupported(error::NotSupportedError::new()))
    }

    #[inline]
    pub fn show_window_menu(&self, _position: Position) {}

    pub fn set_cursor_hittest(&self, _hittest: bool) -> Result<(), error::ExternalError> {
        Err(error::ExternalError::NotSupported(error::NotSupportedError::new()))
    }

    #[cfg(feature = "rwh_04")]
    pub fn raw_window_handle_rwh_04(&self) -> rwh_04::RawWindowHandle {
        use rwh_04::HasRawWindowHandle;

        if let Some(native_window) = self.app.native_window().as_ref() {
            native_window.raw_window_handle()
        } else {
            panic!(
                "Cannot get the native window, it's null and will always be null before \
                 Event::Resumed and after Event::Suspended. Make sure you only call this function \
                 between those events."
            );
        }
    }

    #[cfg(feature = "rwh_05")]
    pub fn raw_window_handle_rwh_05(&self) -> rwh_05::RawWindowHandle {
        use rwh_05::HasRawWindowHandle;

        if let Some(native_window) = self.app.native_window().as_ref() {
            native_window.raw_window_handle()
        } else {
            panic!(
                "Cannot get the native window, it's null and will always be null before \
                 Event::Resumed and after Event::Suspended. Make sure you only call this function \
                 between those events."
            );
        }
    }

    #[cfg(feature = "rwh_05")]
    pub fn raw_display_handle_rwh_05(&self) -> rwh_05::RawDisplayHandle {
        rwh_05::RawDisplayHandle::Android(rwh_05::AndroidDisplayHandle::empty())
    }

    #[cfg(feature = "rwh_06")]
    // Allow the usage of HasRawWindowHandle inside this function
    #[allow(deprecated)]
    pub fn raw_window_handle_rwh_06(&self) -> Result<rwh_06::RawWindowHandle, rwh_06::HandleError> {
        use rwh_06::HasRawWindowHandle;

        if let Some(native_window) = self.app.native_window().as_ref() {
            native_window.raw_window_handle()
        } else {
            tracing::error!(
                "Cannot get the native window, it's null and will always be null before \
                 Event::Resumed and after Event::Suspended. Make sure you only call this function \
                 between those events."
            );
            Err(rwh_06::HandleError::Unavailable)
        }
    }

    #[cfg(feature = "rwh_06")]
    pub fn raw_display_handle_rwh_06(
        &self,
    ) -> Result<rwh_06::RawDisplayHandle, rwh_06::HandleError> {
        Ok(rwh_06::RawDisplayHandle::Android(rwh_06::AndroidDisplayHandle::new()))
    }

    pub fn config(&self) -> ConfigurationRef {
        self.app.config()
    }

    pub fn content_rect(&self) -> Rect {
        self.app.content_rect()
    }

    pub fn set_theme(&self, _theme: Option<Theme>) {}

    pub fn theme(&self) -> Option<Theme> {
        None
    }

    pub fn set_content_protected(&self, _protected: bool) {}

    pub fn has_focus(&self) -> bool {
        HAS_FOCUS.load(Ordering::Relaxed)
    }

    pub fn title(&self) -> String {
        String::new()
    }

    pub fn reset_dead_keys(&self) {}
}

#[derive(Default, Clone, Debug)]
pub struct OsError;

use std::fmt::{self, Display, Formatter};
impl Display for OsError {
    fn fmt(&self, fmt: &mut Formatter<'_>) -> Result<(), fmt::Error> {
        write!(fmt, "Android OS Error")
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct MonitorHandle {
    app: AndroidApp,
}
impl PartialOrd for MonitorHandle {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for MonitorHandle {
    fn cmp(&self, _other: &Self) -> std::cmp::Ordering {
        std::cmp::Ordering::Equal
    }
}

impl MonitorHandle {
    pub(crate) fn new(app: AndroidApp) -> Self {
        Self { app }
    }

    pub fn name(&self) -> Option<String> {
        Some("Android Device".to_owned())
    }

    pub fn size(&self) -> PhysicalSize<u32> {
        if let Some(native_window) = self.app.native_window() {
            PhysicalSize::new(native_window.width() as _, native_window.height() as _)
        } else {
            PhysicalSize::new(0, 0)
        }
    }

    pub fn position(&self) -> PhysicalPosition<i32> {
        (0, 0).into()
    }

    pub fn scale_factor(&self) -> f64 {
        // SolidCraft: the activity's reading, which follows a changed display size.
        let density = Some(DENSITY.load(Ordering::Relaxed)).filter(|&dpi| dpi > 0);
        density.or_else(|| self.app.config().density()).map(|dpi| dpi as f64 / 160.0).unwrap_or(1.0)
    }

    pub fn refresh_rate_millihertz(&self) -> Option<u32> {
        // FIXME no way to get real refresh rate for now.
        None
    }

    pub fn video_modes(&self) -> impl Iterator<Item = VideoModeHandle> {
        let size = self.size().into();
        // FIXME this is not the real refresh rate
        // (it is guaranteed to support 32 bit color though)
        std::iter::once(VideoModeHandle {
            size,
            bit_depth: 32,
            refresh_rate_millihertz: 60000,
            monitor: self.clone(),
        })
    }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct VideoModeHandle {
    size: (u32, u32),
    bit_depth: u16,
    refresh_rate_millihertz: u32,
    monitor: MonitorHandle,
}

impl VideoModeHandle {
    pub fn size(&self) -> PhysicalSize<u32> {
        self.size.into()
    }

    pub fn bit_depth(&self) -> u16 {
        self.bit_depth
    }

    pub fn refresh_rate_millihertz(&self) -> u32 {
        self.refresh_rate_millihertz
    }

    pub fn monitor(&self) -> MonitorHandle {
        self.monitor.clone()
    }
}

// SolidCraft: the modifier keys an Android meta state holds.
fn modifiers_from_meta(meta: MetaState) -> crate::keyboard::ModifiersState {
    use crate::keyboard::ModifiersState;
    let mut m = ModifiersState::empty();
    m.set(ModifiersState::SHIFT, meta.shift_on());
    m.set(ModifiersState::CONTROL, meta.ctrl_on());
    m.set(ModifiersState::ALT, meta.alt_on());
    m.set(ModifiersState::SUPER, meta.meta_on());
    m
}
