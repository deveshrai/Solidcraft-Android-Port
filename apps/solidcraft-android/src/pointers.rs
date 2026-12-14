//! The window's pointer events with their source, for upstream's raw input stream
//! (`solidcraft_ui_egui::input_sources`, docs/input-sources.md), as the desktop's
//! `winit_pointers.rs` makes it, with what Android says about each pointer (the patched winit's
//! `pointer_details`): a pen is a pen or its eraser, with its barrel buttons, pressure and tilt,
//! and its touches are named a pen's. Upstream's pen handling (the pen buttons' jobs, the pen
//! wheel, a pen's taps and strokes) then works on Android (#5, #12).
//!
//! A pen reaches egui as a touch, as a finger does; a pen that touches down with a barrel button
//! held reaches it as that button's click until it lifts (the patched winit), as a browser
//! reports one.
//!
//! A hovering pen moves egui's pointer only once it has gone a few points
//! ([`AndroidPointers::steady_hover`]): a hand holding a pen above the screen trembles, and egui
//! shows a tooltip only while the pointer stays still.

use std::time::Instant;

use egui::Pos2;
use solidcraft_ui_egui::input_sources::{MAX_CONTACTS, Phase, PointerEvent, PointerFrame, Source, Tilt};
use winit::event::{ElementState, MouseButton, TouchPhase, WindowEvent};

/// The mouse's id in the stream; touches and pens use Android's pointer ids.
const MOUSE: i64 = -1;

/// How far a hovering pen goes before egui's pointer follows it, in points.
const HOVER_STEADY: f32 = 4.0;

/// The tool behind an event, as Android names it.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Finger,
    Pen,
    Eraser,
    Mouse,
    Palm,
    Unknown,
}

/// What Android says about the pointer behind an event.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Details {
    pub tool: Tool,
    pub id: u64,
    pub barrel: bool,
    pub side: bool,
    pub contact: bool,
    pub pressure: f32,
    /// Radians from the screen's normal, and Android's orientation (radians clockwise from the
    /// screen's up).
    pub tilt: Option<(f32, f32)>,
}

#[cfg(target_os = "android")]
impl From<winit::platform::android::PointerDetails> for Details {
    fn from(d: winit::platform::android::PointerDetails) -> Self {
        use winit::platform::android::PointerTool;
        let tool = match d.tool {
            PointerTool::Finger => Tool::Finger,
            PointerTool::Stylus => Tool::Pen,
            PointerTool::Eraser => Tool::Eraser,
            PointerTool::Mouse => Tool::Mouse,
            PointerTool::Palm => Tool::Palm,
            PointerTool::Unknown => Tool::Unknown,
        };
        Details { tool, id: d.id, barrel: d.barrel, side: d.side, contact: d.contact, pressure: d.pressure, tilt: d.tilt }
    }
}

impl Details {
    /// The pen's source, or `None` for anything else.
    fn pen(&self) -> Option<Source> {
        match self.tool {
            Tool::Pen => Some(Source::Pen),
            Tool::Eraser => Some(Source::Eraser),
            _ => None,
        }
    }

    /// The pen's buttons held, as a web `buttons` bitmask: its tip (or eraser) while it touches,
    /// its barrel buttons as the right and middle buttons.
    fn pen_buttons(&self, source: Source) -> u16 {
        let tip = if source == Source::Eraser { 32 } else { 1 };
        [(self.contact, tip), (self.barrel, 2), (self.side, 4)].iter().filter(|(held, _)| *held).fold(0, |bits, (_, bit)| bits | bit)
    }

    /// The pen's angle: altitude from the screen, azimuth from +x toward +y (down the screen).
    fn pen_tilt(&self) -> Tilt {
        let Some((tilt, orientation)) = self.tilt.filter(|(t, o)| t.is_finite() && o.is_finite()) else {
            return Tilt::default();
        };
        let tau = std::f32::consts::TAU;
        Tilt {
            altitude: Some(std::f32::consts::FRAC_PI_2 - tilt),
            azimuth: Some((orientation - std::f32::consts::FRAC_PI_2).rem_euclid(tau)),
            ..Tilt::default()
        }
    }
}

/// The window's pointer events since the last frame.
pub struct AndroidPointers {
    frame: PointerFrame,
    start: Instant,
    /// Where the mouse cursor (or a pen reported as one) is, in points.
    cursor: Option<Pos2>,
    /// The mouse buttons held, as a web `buttons` bitmask.
    buttons: u16,
    /// The touches down now, first first: the first is the primary one.
    touches: Vec<u64>,
    /// Whether the cursor is a pen above the screen, its button held or not: a click of the button
    /// trembles too, and egui counts it a click only while it stays within a few points.
    pen_hovering: bool,
    /// Where egui's pointer was last let move to while the pen hovers.
    hover_anchor: Option<Pos2>,
}

impl Default for AndroidPointers {
    fn default() -> Self {
        Self {
            frame: PointerFrame::default(),
            start: Instant::now(),
            cursor: None,
            buttons: 0,
            touches: Vec::new(),
            pen_hovering: false,
            hover_anchor: None,
        }
    }
}

/// A mouse button's bit in a web `buttons` bitmask and its web `button` number; `None` for a
/// further button, which has neither.
fn button_bits(button: MouseButton) -> Option<(u16, u8)> {
    Some(match button {
        MouseButton::Left => (1, 0),
        MouseButton::Right => (2, 2),
        MouseButton::Middle => (4, 1),
        MouseButton::Back => (8, 3),
        MouseButton::Forward => (16, 4),
        MouseButton::Other(_) => return None,
    })
}

/// Physical pixels to points; `None` for a scale or position that is not a usable number.
fn points(x: f64, y: f64, pixels_per_point: f32) -> Option<Pos2> {
    let pos = egui::pos2(x as f32, y as f32) / pixels_per_point;
    (pixels_per_point.is_finite() && pixels_per_point > 0.0 && pos.is_finite()).then_some(pos)
}

/// A pointer id's bits as the stream's id, so every id stays its own.
fn stream_id(id: u64) -> i64 {
    i64::from_ne_bytes(id.to_ne_bytes())
}

impl AndroidPointers {
    /// Note one window event of the main window, with what Android said about its pointer.
    pub fn note(&mut self, event: &WindowEvent, details: Option<Details>, pixels_per_point: f32) {
        let time = self.start.elapsed().as_secs_f64();
        // A pen reported as a mouse (touching with a barrel button held) stays a pen.
        let pen = details.and_then(|d| Some((d, d.pen()?)));
        let pointer = |phase, pos, buttons, button| {
            let mut e = match pen {
                Some((d, source)) => {
                    let mut e = PointerEvent::new(source, stream_id(d.id), phase, pos, time);
                    e.sample.pressure = d.contact.then_some(d.pressure);
                    e.sample.tilt = d.pen_tilt();
                    e
                }
                None => PointerEvent::new(Source::Mouse, MOUSE, phase, pos, time),
            };
            e.buttons = buttons;
            e.button = button;
            e
        };
        match event {
            WindowEvent::CursorMoved { position, .. } => {
                let Some(pos) = points(position.x, position.y, pixels_per_point) else { return };
                self.cursor = Some(pos);
                self.pen_hovering = pen.is_some_and(|(d, _)| !d.contact);
                self.frame.push(pointer(Phase::Move, pos, self.buttons, None));
            }
            WindowEvent::CursorEntered { .. } => {
                if let Some(pos) = self.cursor {
                    self.frame.push(pointer(Phase::Enter, pos, self.buttons, None));
                }
            }
            WindowEvent::CursorLeft { .. } => {
                self.pen_hovering = false;
                if let Some(pos) = self.cursor {
                    self.frame.push(pointer(Phase::Leave, pos, self.buttons, None));
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let bits = button_bits(*button);
                let pressed = *state == ElementState::Pressed;
                self.pen_hovering = pen.is_some_and(|(d, _)| !d.contact);
                if let Some((bit, _)) = bits {
                    if pressed {
                        self.buttons |= bit;
                    } else {
                        self.buttons &= !bit;
                    }
                }
                let Some(pos) = self.cursor else { return };
                let phase = if pressed { Phase::Down } else { Phase::Up };
                self.frame.push(pointer(phase, pos, self.buttons, bits.map(|(_, number)| number)));
            }
            WindowEvent::Touch(touch) => {
                self.pen_hovering = false;
                let Some(pos) = points(touch.location.x, touch.location.y, pixels_per_point) else { return };
                let phase = match touch.phase {
                    TouchPhase::Started => Phase::Down,
                    TouchPhase::Moved => Phase::Move,
                    TouchPhase::Ended => Phase::Up,
                    TouchPhase::Cancelled => Phase::Cancel,
                };
                if phase == Phase::Down && !self.touches.contains(&touch.id) && self.touches.len() < MAX_CONTACTS {
                    self.touches.push(touch.id);
                }
                let is_primary = self.touches.first() == Some(&touch.id);
                if matches!(phase, Phase::Up | Phase::Cancel) {
                    self.touches.retain(|t| *t != touch.id);
                }
                let id = stream_id(touch.id);
                let ends = matches!(phase, Phase::Up | Phase::Cancel);
                let e = match pen.filter(|(d, _)| d.id == touch.id) {
                    Some((d, source)) => {
                        let mut e = PointerEvent::new(source, id, phase, pos, time);
                        e.buttons = if ends { 0 } else { d.pen_buttons(source) };
                        let tip = if source == Source::Eraser { 5 } else { 0 };
                        e.button = matches!(phase, Phase::Down | Phase::Up).then_some(tip);
                        e.sample.pressure = (!ends).then_some(d.pressure);
                        e.sample.tilt = d.pen_tilt();
                        self.frame.note_touch_source(egui::TouchId::from(touch.id), source);
                        e
                    }
                    None => {
                        let mut e = PointerEvent::new(Source::Touch, id, phase, pos, time);
                        e.is_primary = is_primary;
                        e.buttons = u16::from(!ends);
                        e.button = matches!(phase, Phase::Down | Phase::Up).then_some(0);
                        e.sample.pressure = touch.force.map(|f| f.normalized() as f32);
                        if details.is_some_and(|d| d.id == touch.id && matches!(d.tool, Tool::Finger | Tool::Palm)) {
                            self.frame.note_touch_source(egui::TouchId::from(touch.id), Source::Touch);
                        }
                        e
                    }
                };
                self.frame.push(e);
            }
            WindowEvent::Focused(false) => {
                self.pen_hovering = false;
                self.buttons = 0;
                self.touches.clear();
                self.frame.lost = true;
            }
            _ => {}
        }
    }

    /// Keep egui's pointer still while a hovering pen only trembles: a move less than
    /// [`HOVER_STEADY`] from where the pointer last went is dropped from the frame's input. The
    /// raw stream keeps every move.
    pub fn steady_hover(&mut self, events: &mut Vec<egui::Event>) {
        if !self.pen_hovering {
            self.hover_anchor = None;
            return;
        }
        events.retain(|e| match e {
            egui::Event::PointerMoved(p) => match self.hover_anchor {
                Some(anchor) if anchor.distance(*p) < HOVER_STEADY => false,
                _ => {
                    self.hover_anchor = Some(*p);
                    true
                }
            },
            _ => true,
        });
    }

    /// The events since the last frame, once.
    pub fn take(&mut self) -> PointerFrame {
        std::mem::take(&mut self.frame)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use winit::dpi::PhysicalPosition;
    use winit::event::{DeviceId, Force, Touch};

    fn touch(id: u64, phase: TouchPhase, x: f64) -> WindowEvent {
        WindowEvent::Touch(Touch {
            device_id: DeviceId::dummy(),
            phase,
            location: PhysicalPosition::new(x, 40.0),
            force: Some(Force::Normalized(0.5)),
            id,
        })
    }

    fn pen(id: u64, contact: bool, barrel: bool) -> Details {
        Details { tool: Tool::Pen, id, barrel, side: false, contact, pressure: 0.25, tilt: Some((0.5, std::f32::consts::FRAC_PI_2)) }
    }

    /// A pen's touches are the pen's, named so, with its pressure, angle and tip; a finger's stay
    /// a finger's.
    #[test]
    fn a_pen_touch_is_the_pens() {
        let mut p = AndroidPointers::default();
        p.note(&touch(3, TouchPhase::Started, 10.0), Some(pen(3, true, false)), 2.0);
        p.note(&touch(3, TouchPhase::Moved, 12.0), Some(pen(3, true, true)), 2.0);
        p.note(&touch(3, TouchPhase::Ended, 12.0), Some(pen(3, false, false)), 2.0);
        let finger = Details { tool: Tool::Finger, tilt: None, ..pen(4, true, false) };
        p.note(&touch(4, TouchPhase::Started, 30.0), Some(finger), 2.0);
        let f = p.take();
        assert_eq!(f.events.len(), 4);
        let down = &f.events[0];
        assert_eq!((down.source, down.id, down.phase, down.buttons, down.button), (Source::Pen, 3, Phase::Down, 1, Some(0)));
        assert_eq!(down.sample.pos, egui::pos2(5.0, 20.0));
        assert_eq!(down.sample.pressure, Some(0.25));
        assert_eq!(down.sample.tilt.altitude, Some(std::f32::consts::FRAC_PI_2 - 0.5));
        assert_eq!(down.sample.tilt.azimuth, Some(0.0), "leaning right is azimuth 0");
        assert_eq!(f.events[1].buttons, 1 | 2, "the barrel pressed mid-stroke");
        assert_eq!((f.events[2].phase, f.events[2].buttons, f.events[2].sample.pressure), (Phase::Up, 0, None));
        assert_eq!((f.events[3].source, f.events[3].buttons), (Source::Touch, 1));
        assert_eq!(f.touch_sources, vec![(egui::TouchId::from(3), Source::Pen), (egui::TouchId::from(4), Source::Touch)]);
    }

    /// A pen touching with its barrel button held comes as a right-click (the patched winit):
    /// it stays the pen, with the barrel's bit, and leaves when it lifts.
    #[test]
    fn a_barrel_click_is_the_pens_right_click() {
        let mut p = AndroidPointers::default();
        let held = Some(pen(7, true, true));
        p.note(&WindowEvent::CursorMoved { device_id: DeviceId::dummy(), position: PhysicalPosition::new(100.0, 60.0) }, held, 2.0);
        p.note(&WindowEvent::MouseInput { device_id: DeviceId::dummy(), state: ElementState::Pressed, button: MouseButton::Right }, held, 2.0);
        let lifted = Some(pen(7, false, true));
        p.note(&WindowEvent::MouseInput { device_id: DeviceId::dummy(), state: ElementState::Released, button: MouseButton::Right }, lifted, 2.0);
        p.note(&WindowEvent::CursorLeft { device_id: DeviceId::dummy() }, lifted, 2.0);
        let f = p.take();
        assert!(f.events.iter().all(|e| e.source == Source::Pen && e.id == 7 && e.sample.pos == egui::pos2(50.0, 30.0)));
        let phases: Vec<_> = f.events.iter().map(|e| (e.phase, e.buttons, e.button)).collect();
        assert_eq!(phases, vec![(Phase::Move, 0, None), (Phase::Down, 2, Some(2)), (Phase::Up, 0, Some(2)), (Phase::Leave, 0, None)]);
    }

    /// A barrel button clicked with the pen hovering comes as a right-click too (the patched
    /// winit): the pen's, with the barrel's bit and no tip or pressure, and it leaves when let go.
    #[test]
    fn a_barrel_click_while_hovering_is_the_pens_right_click() {
        let mut p = AndroidPointers::default();
        let held = Some(pen(7, false, true));
        p.note(&WindowEvent::CursorEntered { device_id: DeviceId::dummy() }, held, 2.0);
        p.note(&WindowEvent::CursorMoved { device_id: DeviceId::dummy(), position: PhysicalPosition::new(100.0, 60.0) }, held, 2.0);
        p.note(&WindowEvent::MouseInput { device_id: DeviceId::dummy(), state: ElementState::Pressed, button: MouseButton::Right }, held, 2.0);
        let let_go = Some(pen(7, false, false));
        p.note(&WindowEvent::MouseInput { device_id: DeviceId::dummy(), state: ElementState::Released, button: MouseButton::Right }, let_go, 2.0);
        p.note(&WindowEvent::CursorLeft { device_id: DeviceId::dummy() }, let_go, 2.0);
        let f = p.take();
        assert!(f.events.iter().all(|e| e.source == Source::Pen && e.id == 7 && e.sample.pressure.is_none()));
        let down: Vec<_> = f.events.iter().filter(|e| e.phase == Phase::Down).map(|e| (e.buttons, e.button)).collect();
        assert_eq!(down, vec![(2, Some(2))], "the barrel alone, no tip");
        assert_eq!(f.events.last().map(|e| (e.phase, e.buttons)), Some((Phase::Leave, 0)));
    }

    /// A pen hovering with no button held is the pen's hover (the patched winit sends it as the
    /// cursor): moves with no buttons and no pressure, and it leaves when it goes out of range.
    #[test]
    fn a_hovering_pen_is_the_pens_hover() {
        let mut p = AndroidPointers::default();
        let hovering = Some(pen(9, false, false));
        p.note(&WindowEvent::CursorEntered { device_id: DeviceId::dummy() }, hovering, 1.0);
        p.note(&WindowEvent::CursorMoved { device_id: DeviceId::dummy(), position: PhysicalPosition::new(40.0, 20.0) }, hovering, 1.0);
        p.note(&WindowEvent::CursorLeft { device_id: DeviceId::dummy() }, hovering, 1.0);
        let f = p.take();
        assert!(f.events.iter().all(|e| e.source == Source::Pen && e.id == 9 && e.buttons == 0 && e.sample.pressure.is_none()));
        assert!(f.events.iter().all(|e| e.phase != Phase::Down), "a hover presses nothing");
        assert_eq!(f.events.last().map(|e| e.phase), Some(Phase::Leave));
    }

    /// A hovering pen's tremble leaves egui's pointer still, so a tooltip can open; a real move
    /// still moves it, and a mouse or a touching pen is never held back. The raw stream keeps
    /// every move.
    #[test]
    fn a_hovering_pens_tremble_leaves_the_pointer_still() {
        let moved = |x: f64, y: f64| WindowEvent::CursorMoved { device_id: DeviceId::dummy(), position: PhysicalPosition::new(x, y) };
        let kept = |p: &mut AndroidPointers, at: [f32; 2]| {
            let mut events = vec![egui::Event::PointerMoved(egui::pos2(at[0], at[1]))];
            p.steady_hover(&mut events);
            !events.is_empty()
        };
        let mut p = AndroidPointers::default();
        let hovering = Some(pen(9, false, false));
        p.note(&moved(40.0, 20.0), hovering, 1.0);
        assert!(kept(&mut p, [40.0, 20.0]), "the first place it hovers");
        p.note(&moved(42.5, 21.0), hovering, 1.0);
        assert!(!kept(&mut p, [42.5, 21.0]), "a tremble of under four points");
        p.note(&moved(39.0, 18.0), hovering, 1.0);
        assert!(!kept(&mut p, [39.0, 18.0]));
        p.note(&moved(46.0, 20.0), hovering, 1.0);
        assert!(kept(&mut p, [46.0, 20.0]), "a real move");
        assert_eq!(p.take().events.len(), 4, "the stream has every move");
        // Its button clicked while it hovers: the tremble during the click stays out too, so the
        // click stays a click and not a short right-drag.
        let barrel = Some(pen(9, false, true));
        let right = |state| WindowEvent::MouseInput { device_id: DeviceId::dummy(), state, button: MouseButton::Right };
        p.note(&right(ElementState::Pressed), barrel, 1.0);
        p.note(&moved(48.0, 21.5), barrel, 1.0);
        assert!(!kept(&mut p, [48.0, 21.5]), "a tremble with the button held");
        p.note(&right(ElementState::Released), hovering, 1.0);
        p.take();
        // The pen touches: its moves go through, and the next hover starts afresh.
        p.note(&touch(9, TouchPhase::Started, 46.0), Some(pen(9, true, false)), 1.0);
        assert!(kept(&mut p, [47.0, 20.0]));
        p.note(&moved(47.0, 20.0), hovering, 1.0);
        assert!(kept(&mut p, [47.0, 20.0]));
        // A mouse is never held back.
        let mouse = Details { tool: Tool::Mouse, tilt: None, ..pen(0, false, false) };
        p.note(&moved(48.0, 20.0), Some(mouse), 1.0);
        assert!(kept(&mut p, [48.0, 20.0]));
        assert!(kept(&mut p, [48.5, 20.0]));
    }

    /// The eraser end is the eraser, its contact the eraser bit; a mouse stays the mouse.
    #[test]
    fn the_eraser_and_the_mouse() {
        let mut p = AndroidPointers::default();
        let eraser = Details { tool: Tool::Eraser, tilt: None, ..pen(2, true, false) };
        p.note(&touch(2, TouchPhase::Started, 10.0), Some(eraser), 1.0);
        let mouse = Details { tool: Tool::Mouse, tilt: None, ..pen(0, false, false) };
        p.note(&WindowEvent::CursorMoved { device_id: DeviceId::dummy(), position: PhysicalPosition::new(5.0, 5.0) }, Some(mouse), 1.0);
        let f = p.take();
        assert_eq!((f.events[0].source, f.events[0].buttons, f.events[0].button), (Source::Eraser, 32, Some(5)));
        assert_eq!(f.events[0].sample.tilt, Tilt::default(), "no angle reported, none made up");
        assert_eq!((f.events[1].source, f.events[1].id), (Source::Mouse, MOUSE));
    }

    /// Unusable scales, positions and angles are dropped; losing the focus loses every contact.
    #[test]
    fn hostile_values_and_lost_focus() {
        let mut p = AndroidPointers::default();
        p.note(&touch(1, TouchPhase::Started, f64::NAN), Some(pen(1, true, false)), 1.0);
        p.note(&touch(1, TouchPhase::Started, 1.0), Some(pen(1, true, false)), 0.0);
        let wild = Details { pressure: f32::NAN, tilt: Some((f32::INFINITY, 0.0)), ..pen(u64::MAX, true, false) };
        p.note(&touch(u64::MAX, TouchPhase::Started, 1.0), Some(wild), 1.0);
        p.note(&WindowEvent::Focused(false), None, 1.0);
        let f = p.take();
        assert_eq!(f.events.len(), 1);
        assert_eq!(f.events[0].id, -1, "the id keeps its bits");
        assert_eq!(f.events[0].sample.pressure, None);
        assert_eq!(f.events[0].sample.tilt, Tilt::default());
        assert!(f.lost);
    }
}
