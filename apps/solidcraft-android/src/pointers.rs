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
//!
//! A tap of two fingers together is the finger's right-click, at the middle of the fingers, and a
//! tap of three is undo ([`AndroidPointers::finger_taps`], #13, #14): a finger has no button to
//! end a line, leave a tool or open a menu.

use std::collections::VecDeque;
use std::time::Instant;

use egui::Pos2;
use solidcraft_ui_egui::input_sources::{MAX_CONTACTS, Phase, PointerEvent, PointerFrame, Source, Tilt};
use winit::event::{ElementState, MouseButton, TouchPhase, WindowEvent};

/// The mouse's id in the stream; touches and pens use Android's pointer ids.
const MOUSE: i64 = -1;

/// How far a hovering pen goes before egui's pointer follows it, in points.
const HOVER_STEADY: f32 = 4.0;

/// The longest a tap of several fingers takes, from its first finger down to its last up, in
/// seconds.
const FINGER_TAP_TIME: f64 = 0.4;
/// How far each finger of a tap of several fingers may move, in points: fingers landing together
/// roll a little.
const FINGER_TAP_SLOP: f32 = 16.0;
/// How long a lone finger's press waits before egui has it, in seconds. Fingers tapped together
/// land tens of milliseconds apart; the first one's press must not reach a tool, which would take
/// it for a click or for the start of a press-and-drag shape.
const FINGER_PRESS_WAIT: f64 = 0.1;

/// A tap of several fingers together.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FingerTap {
    /// Two fingers: the right-click, at the middle of where they landed.
    Two(Pos2),
    /// Three fingers: undo.
    Three,
}

/// A lone finger's press, kept from egui for [`FINGER_PRESS_WAIT`].
#[derive(Debug)]
struct HeldPress {
    /// The finger.
    id: u64,
    /// Where it landed.
    landed: Pos2,
    /// When it landed.
    since: f64,
    /// egui-winit's press for it, taken out of egui's input.
    press: Option<egui::Event>,
    /// The pointer's moves since it landed, kept until egui has the press.
    moves: Vec<egui::Event>,
    /// It moved, or a pen joined: egui gets the press without the wait.
    let_go: bool,
    /// A second finger landed: the press, and its release, never reach egui.
    dropped: bool,
}

/// The fingers of a touch gesture since its first finger landed, for [`FingerTap`].
#[derive(Debug, Default)]
struct TapTracker {
    /// When the first finger landed.
    start: f64,
    /// Where each finger landed.
    landed: Vec<(u64, Pos2)>,
    /// The fingers down now.
    down: Vec<u64>,
    /// No tap: a finger moved, stayed too long, was cancelled, or a pen joined.
    spoiled: bool,
}

impl TapTracker {
    /// Note a finger's touch; at its last finger's lift, the tap it made, if any.
    fn note(&mut self, id: u64, phase: Phase, pos: Pos2, time: f64) -> Option<FingerTap> {
        match phase {
            Phase::Down => {
                if self.down.is_empty() {
                    *self = TapTracker { start: time, ..TapTracker::default() };
                }
                if !self.down.contains(&id) {
                    self.down.push(id);
                }
                if !self.landed.iter().any(|(i, _)| *i == id) {
                    self.landed.push((id, pos));
                }
                self.spoiled |= self.landed.len() > 3;
                None
            }
            Phase::Move | Phase::Up => {
                let strayed = self.landed.iter().any(|(i, at)| *i == id && at.distance(pos) > FINGER_TAP_SLOP);
                self.spoiled |= strayed || time - self.start > FINGER_TAP_TIME;
                if phase == Phase::Move {
                    return None;
                }
                self.down.retain(|d| *d != id);
                if !self.down.is_empty() || self.spoiled {
                    return None;
                }
                // Once, for the gesture's last lift.
                self.spoiled = true;
                let n = self.landed.len() as f32;
                let middle = self.landed.iter().fold(egui::Vec2::ZERO, |sum, (_, at)| sum + at.to_vec2()) / n;
                match self.landed.len() {
                    2 => Some(FingerTap::Two(middle.to_pos2())),
                    3 => Some(FingerTap::Three),
                    _ => None,
                }
            }
            Phase::Cancel => {
                self.down.retain(|d| *d != id);
                self.spoiled = true;
                None
            }
            _ => None,
        }
    }

    /// A pen, a lost focus or another tool ends any tap under way.
    fn spoil(&mut self) {
        self.spoiled = true;
    }
}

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
    /// The fingers of the touch gesture under way, for a tap of several.
    taps: TapTracker,
    /// A tap of several fingers made since the last frame.
    tapped: Option<FingerTap>,
    /// A finger that landed beside the first since the last frame, and where.
    joined: Option<(u64, Pos2)>,
    /// A lone finger's press while it waits to see whether more fingers come.
    held: Option<HeldPress>,
    /// What follows a lone finger's press (its moves, its release and the pointer's going), one
    /// entry for each frame to come: see [`Self::hold_press`].
    later: VecDeque<Vec<egui::Event>>,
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
            taps: TapTracker::default(),
            tapped: None,
            joined: None,
            held: None,
            later: VecDeque::new(),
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
                        self.taps.spoil();
                        if let Some(held) = self.held.as_mut() {
                            held.let_go = true;
                        }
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
                        if let Some(tap) = self.taps.note(touch.id, phase, pos, time) {
                            self.tapped = Some(tap);
                        }
                        let first_is_finger = self.touches.first().is_some_and(|t| self.taps.down.contains(t));
                        if phase == Phase::Down && self.touches.len() == 1 {
                            self.held = Some(HeldPress {
                                id: touch.id,
                                landed: pos,
                                since: time,
                                press: None,
                                moves: Vec::new(),
                                let_go: false,
                                dropped: false,
                            });
                        } else if phase == Phase::Down && self.taps.down.len() >= 2 && first_is_finger {
                            match self.held.as_mut() {
                                Some(held) => held.dropped = true,
                                None => self.joined = Some((touch.id, pos)),
                            }
                        } else if let Some(held) = self.held.as_mut().filter(|h| h.id == touch.id && phase == Phase::Move) {
                            held.let_go |= held.landed.distance(pos) > FINGER_TAP_SLOP;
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
                self.taps = TapTracker::default();
                self.joined = None;
                self.held = None;
                self.later.clear();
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

    /// A tap of several fingers, as the input it stands for: two fingers right-click at their
    /// middle, three press Ctrl+Z (undo, as the keyboard's shortcut does, so a tool or a text
    /// field undoes its own step). It waits for a frame without touches: in the frame the last
    /// finger lifts, the view still takes the fingers for a pan, and a right-click there finds
    /// nothing under it. True while one waits, so the caller asks for that frame.
    ///
    /// egui makes the first finger the mouse: its press would reach a tool as a click where it
    /// is let go (a point in the Line tool), or, once another finger moved the pointer, as a
    /// press-and-drag (a rectangle). So a lone finger's press waits [`FINGER_PRESS_WAIT`]: a
    /// second finger landing meanwhile drops it and its release; a lift, a slide or the wait's
    /// end hands it to egui, where the finger landed. A second finger that comes later moves the
    /// pointer to it, so the first finger's press is a drag, not a click.
    pub fn finger_taps(&mut self, events: &mut Vec<egui::Event>) -> bool {
        let due = self.later.pop_front();
        let mut holding = self.hold_press(events, self.start.elapsed().as_secs_f64());
        if let Some(due) = due {
            // Moved and let go in one frame, egui would see no drag.
            if due.iter().any(|e| matches!(e, egui::Event::PointerMoved(_)))
                && let Some(i) = primary_at(events, 0, false)
            {
                self.later.push_front(take_release(events, i));
            }
            events.splice(0..0, due);
        }
        holding |= !self.later.is_empty();
        if let Some((id, pos)) = self.joined.take() {
            let landed =
                |e: &egui::Event| matches!(e, egui::Event::Touch { id: t, phase: egui::TouchPhase::Start, .. } if *t == egui::TouchId::from(id));
            let at = events.iter().position(landed).map_or(events.len(), |i| i + 1);
            events.insert(at, egui::Event::PointerMoved(pos));
        }
        if self.tapped.is_some() && events.iter().any(|e| matches!(e, egui::Event::Touch { .. })) {
            return true;
        }
        match self.tapped.take() {
            Some(FingerTap::Two(pos)) => {
                events.push(egui::Event::PointerMoved(pos));
                for pressed in [true, false] {
                    events.push(egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Secondary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    });
                }
            }
            Some(FingerTap::Three) => {
                let ctrl = egui::Modifiers { ctrl: true, command: true, ..egui::Modifiers::NONE };
                for pressed in [true, false] {
                    events.push(egui::Event::Key { key: egui::Key::Z, physical_key: None, pressed, repeat: false, modifiers: ctrl });
                }
            }
            None => {}
        }
        holding
    }

    /// [`Self::finger_taps`]'s wait for a lone finger's press, at `now`; true while it waits.
    ///
    /// egui gives a press to the widgets of the frame before, where the pointer is by the end of
    /// the press's own frame. So the press never comes in the frame the finger landed in, and the
    /// moves since then come a frame after it: a handle that is there only under the pointer (a
    /// Move arrow) has a frame to show itself, and the view under it doesn't take the drag (#23).
    /// A finger lifted within the wait has its release (with egui-winit's `PointerGone`) in a
    /// frame of its own too: with the press, egui finds no pointer to hit-test the release
    /// against, and a widget that waits for egui's click (a ribbon group's label) never opens
    /// (#20).
    fn hold_press(&mut self, events: &mut Vec<egui::Event>, now: f64) -> bool {
        let Some(held) = self.held.as_mut() else { return false };
        let finger = egui::TouchId::from(held.id);
        let touch_at = |events: &[egui::Event], phase: egui::TouchPhase| {
            events.iter().position(|e| matches!(e, egui::Event::Touch { id, phase: p, .. } if *id == finger && *p == phase))
        };
        // egui-winit presses for the finger just after its touch.
        let mut taken_at = None;
        if held.press.is_none()
            && let Some(start) = touch_at(events, egui::TouchPhase::Start)
            && let Some(i) = primary_at(events, start, true)
        {
            held.press = Some(events.remove(i));
            taken_at = Some(i);
        }
        let lifted = touch_at(events, egui::TouchPhase::End);
        let cancelled = touch_at(events, egui::TouchPhase::Cancel).is_some();
        if held.dropped {
            if let Some(end) = lifted
                && let Some(i) = primary_at(events, end, false)
            {
                events.remove(i);
            }
            if lifted.is_some() || cancelled {
                self.held = None;
            }
            return false;
        }
        let Some(press) = held.press.take() else {
            // Not egui-winit's pointer finger: nothing to hold.
            if lifted.is_some() || cancelled || now - held.since >= FINGER_PRESS_WAIT {
                self.held = None;
            }
            return self.held.is_some();
        };
        if cancelled {
            self.held = None;
            return false;
        }
        held.moves.extend(take_moves(events, taken_at.unwrap_or(0)));
        let mut release = Vec::new();
        let mut at = 0;
        if let Some(end) = touch_at(events, egui::TouchPhase::End) {
            at = events.len();
            if let Some(i) = primary_at(events, end, false) {
                release = take_release(events, i);
                at = i;
            }
        } else if taken_at.is_some() || !held.let_go && now - held.since < FINGER_PRESS_WAIT {
            held.press = Some(press);
            return true;
        }
        if taken_at.is_some() {
            self.later.push_back(vec![press]);
        } else {
            events.insert(at, press);
        }
        self.later.extend([std::mem::take(&mut held.moves), release].into_iter().filter(|frame| !frame.is_empty()));
        self.held = None;
        false
    }

    /// The events since the last frame, once.
    pub fn take(&mut self) -> PointerFrame {
        std::mem::take(&mut self.frame)
    }
}

/// Where in `events`, from `from`, the primary button is pressed or let go.
fn primary_at(events: &[egui::Event], from: usize, pressed: bool) -> Option<usize> {
    let is = |e: &egui::Event| matches!(e, egui::Event::PointerButton { button: egui::PointerButton::Primary, pressed: p, .. } if *p == pressed);
    events.get(from..).and_then(|rest| rest.iter().position(is)).map(|i| from + i)
}

/// Take the release at `at` out of `events`, with the `PointerGone` egui-winit puts after a
/// finger's.
fn take_release(events: &mut Vec<egui::Event>, at: usize) -> Vec<egui::Event> {
    let gone = events.get(at + 1).is_some_and(|e| matches!(e, egui::Event::PointerGone));
    events.drain(at..at + 1 + usize::from(gone)).collect()
}

/// Take the pointer's moves out of `events`, from `from`.
fn take_moves(events: &mut Vec<egui::Event>, from: usize) -> Vec<egui::Event> {
    let (moves, rest) = events.split_off(from.min(events.len())).into_iter().partition(|e| matches!(e, egui::Event::PointerMoved(_)));
    events.extend::<Vec<_>>(rest);
    moves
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

    fn finger(id: u64) -> Option<Details> {
        Some(Details { tool: Tool::Finger, tilt: None, ..pen(id, true, false) })
    }

    /// Fingers `ids` land at x = 10, 50, 90… (y = 40, scale 1), stay, and lift; the input the tap
    /// stands for.
    fn tap_of(p: &mut AndroidPointers, ids: &[u64], moved: f64) -> Vec<egui::Event> {
        for (n, id) in ids.iter().enumerate() {
            p.note(&touch(*id, TouchPhase::Started, 10.0 + 40.0 * n as f64), finger(*id), 1.0);
        }
        // The frame they landed in.
        p.finger_taps(&mut Vec::new());
        for (n, id) in ids.iter().enumerate() {
            p.note(&touch(*id, TouchPhase::Moved, 10.0 + 40.0 * n as f64 + moved), finger(*id), 1.0);
        }
        for (n, id) in ids.iter().enumerate() {
            p.note(&touch(*id, TouchPhase::Ended, 10.0 + 40.0 * n as f64 + moved), finger(*id), 1.0);
        }
        let mut events = Vec::new();
        p.finger_taps(&mut events);
        events
    }

    /// Two fingers tapped together right-click at the middle of where they landed; three press
    /// Ctrl+Z (#13, #14).
    #[test]
    fn a_tap_of_two_fingers_right_clicks_and_of_three_undoes() {
        let mut p = AndroidPointers::default();
        let two = tap_of(&mut p, &[1, 2], 3.0);
        let middle = egui::pos2(30.0, 40.0);
        assert_eq!(
            two,
            vec![
                egui::Event::PointerMoved(middle),
                egui::Event::PointerButton { pos: middle, button: egui::PointerButton::Secondary, pressed: true, modifiers: egui::Modifiers::NONE },
                egui::Event::PointerButton { pos: middle, button: egui::PointerButton::Secondary, pressed: false, modifiers: egui::Modifiers::NONE },
            ]
        );
        let three = tap_of(&mut p, &[3, 4, 5], 0.0);
        assert!(matches!(
            three.as_slice(),
            [
                egui::Event::Key { key: egui::Key::Z, pressed: true, modifiers: m, .. },
                egui::Event::Key { key: egui::Key::Z, pressed: false, .. },
            ] if m.ctrl && m.command && !m.shift
        ));
        assert!(tap_of(&mut p, &[6, 7], 0.0).len() == 3, "the next tap counts too");
        let mut none = Vec::new();
        p.finger_taps(&mut none);
        assert!(none.is_empty(), "once per tap");
    }

    /// The tap waits out the frame its fingers lift in, where the view still takes them for a
    /// pan, and asks for the next frame.
    #[test]
    fn a_tap_waits_for_a_frame_without_touches() {
        let mut p = AndroidPointers::default();
        for (n, id) in [1u64, 2].iter().enumerate() {
            p.note(&touch(*id, TouchPhase::Started, 10.0 + 40.0 * n as f64), finger(*id), 1.0);
        }
        p.finger_taps(&mut Vec::new());
        for (n, id) in [1u64, 2].iter().enumerate() {
            p.note(&touch(*id, TouchPhase::Ended, 10.0 + 40.0 * n as f64), finger(*id), 1.0);
        }
        let lift = egui::Event::Touch {
            device_id: egui::TouchDeviceId(0),
            id: egui::TouchId(2),
            phase: egui::TouchPhase::End,
            pos: egui::pos2(50.0, 40.0),
            force: None,
        };
        let mut events = vec![lift.clone()];
        assert!(p.finger_taps(&mut events), "it waits");
        assert_eq!(events, vec![lift]);
        let mut events = Vec::new();
        assert!(!p.finger_taps(&mut events));
        assert_eq!(events.len(), 3, "then right-clicks");
    }

    /// egui-winit's input for a touch: its touch event, and the pointer it moves for the first.
    fn egui_touch(id: u64, phase: egui::TouchPhase, x: f32) -> egui::Event {
        egui::Event::Touch { device_id: egui::TouchDeviceId(0), id: egui::TouchId::from(id), phase, pos: egui::pos2(x, 40.0), force: None }
    }

    fn primary(x: f32, pressed: bool) -> egui::Event {
        egui::Event::PointerButton { pos: egui::pos2(x, 40.0), button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE }
    }

    /// A lone finger's press waits; a second finger landing meanwhile drops it and its release, so
    /// a tool sees neither a click nor a press-and-drag (#17: a two-finger tap drew a rectangle).
    #[test]
    fn a_second_finger_drops_the_first_fingers_waiting_press() {
        let mut p = AndroidPointers::default();
        p.note(&touch(1, TouchPhase::Started, 10.0), finger(1), 1.0);
        let moved = egui::Event::PointerMoved(egui::pos2(10.0, 40.0));
        let mut events = vec![egui_touch(1, egui::TouchPhase::Start, 10.0), moved.clone(), primary(10.0, true)];
        assert!(p.finger_taps(&mut events), "it waits");
        assert_eq!(events, vec![egui_touch(1, egui::TouchPhase::Start, 10.0), moved], "the press held back");
        p.note(&touch(2, TouchPhase::Started, 50.0), finger(2), 1.0);
        let mut events = vec![egui_touch(2, egui::TouchPhase::Start, 50.0)];
        assert!(!p.finger_taps(&mut events));
        assert_eq!(events, vec![egui_touch(2, egui::TouchPhase::Start, 50.0)], "no press, no pointer move");
        p.note(&touch(1, TouchPhase::Ended, 10.0), finger(1), 1.0);
        let mut events = vec![egui_touch(1, egui::TouchPhase::End, 10.0), primary(10.0, false), egui::Event::PointerGone];
        p.finger_taps(&mut events);
        assert_eq!(events, vec![egui_touch(1, egui::TouchPhase::End, 10.0), egui::Event::PointerGone], "nor its release");
    }

    /// A lone finger's press reaches egui where it landed: before its release when it lifts (a
    /// tap), when it slides, or when the wait is over. A pen's press never waits.
    #[test]
    fn a_lone_fingers_press_reaches_egui() {
        let mut p = AndroidPointers::default();
        let landed = |p: &mut AndroidPointers, id: u64| {
            p.note(&touch(id, TouchPhase::Started, 10.0), finger(id), 1.0);
            let mut events = vec![egui_touch(id, egui::TouchPhase::Start, 10.0), primary(10.0, true)];
            assert!(p.finger_taps(&mut events));
            assert_eq!(events.len(), 1);
        };
        landed(&mut p, 1);
        p.note(&touch(1, TouchPhase::Ended, 12.0), finger(1), 1.0);
        let mut events = vec![egui_touch(1, egui::TouchPhase::End, 12.0), primary(12.0, false), egui::Event::PointerGone];
        assert!(p.finger_taps(&mut events), "a tap asks for the frame its release comes in");
        assert_eq!(events, [egui_touch(1, egui::TouchPhase::End, 12.0), primary(10.0, true)], "a tap: press");
        let mut events = Vec::new();
        assert!(!p.finger_taps(&mut events));
        assert_eq!(events, [primary(12.0, false), egui::Event::PointerGone], "then, a frame later, the release (#20)");
        landed(&mut p, 2);
        p.note(&touch(2, TouchPhase::Moved, 40.0), finger(2), 1.0);
        let mut events = vec![egui::Event::PointerMoved(egui::pos2(40.0, 40.0))];
        assert!(p.finger_taps(&mut events), "a slide asks for the frame its moves come in");
        assert_eq!(events, [primary(10.0, true)], "a slide: pressed where it landed");
        let mut events = vec![primary(40.0, false), egui::Event::PointerGone];
        assert!(p.finger_taps(&mut events));
        assert_eq!(events, [egui::Event::PointerMoved(egui::pos2(40.0, 40.0))], "then moved (#23)");
        let mut events = Vec::new();
        assert!(!p.finger_taps(&mut events));
        assert_eq!(events, [primary(40.0, false), egui::Event::PointerGone], "then let go, so a flick is a drag");
        p.note(&touch(2, TouchPhase::Ended, 40.0), finger(2), 1.0);
        landed(&mut p, 3);
        if let Some(held) = p.held.as_mut() {
            held.since -= FINGER_PRESS_WAIT;
        }
        let mut events = Vec::new();
        assert!(!p.finger_taps(&mut events));
        assert_eq!(events, vec![primary(10.0, true)], "a hold: pressed once the wait is over");
        p.note(&touch(3, TouchPhase::Ended, 10.0), finger(3), 1.0);
        // Landed and lifted in one frame: the press and the release have a frame each.
        p.note(&touch(5, TouchPhase::Started, 10.0), finger(5), 1.0);
        p.note(&touch(5, TouchPhase::Ended, 10.0), finger(5), 1.0);
        let (start, end) = (egui_touch(5, egui::TouchPhase::Start, 10.0), egui_touch(5, egui::TouchPhase::End, 10.0));
        let mut events = vec![start.clone(), primary(10.0, true), end.clone(), primary(10.0, false), egui::Event::PointerGone];
        assert!(p.finger_taps(&mut events));
        assert_eq!(events, [start, end]);
        for frame in [vec![primary(10.0, true)], vec![primary(10.0, false), egui::Event::PointerGone]] {
            let mut events = Vec::new();
            p.finger_taps(&mut events);
            assert_eq!(events, frame);
        }
        // A pen.
        p.note(&touch(4, TouchPhase::Started, 10.0), Some(pen(4, true, false)), 1.0);
        let mut events = vec![egui_touch(4, egui::TouchPhase::Start, 10.0), primary(10.0, true)];
        assert!(!p.finger_taps(&mut events));
        assert_eq!(events.len(), 2);
    }

    /// Runs `events` through the wait and one egui frame of a view that drags, with a handle on it
    /// that exists only under the pointer (the Move arrows): what the finger drags, if anything.
    fn drag_frame(p: &mut AndroidPointers, ctx: &egui::Context, mut events: Vec<egui::Event>) -> Option<&'static str> {
        p.finger_taps(&mut events);
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 400.0));
        let mut dragged = None;
        let mut out = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), events, ..Default::default() }, |ui| {
            let view = ui.interact(screen, egui::Id::unique("view"), egui::Sense::click_and_drag());
            let (at, press) = ui.input(|i| (i.pointer.hover_pos(), i.pointer.primary_down().then(|| i.pointer.press_origin()).flatten()));
            let on_handle = press.or(at).is_some_and(|q| (q.x - 100.0).abs() < 9.0);
            let handle = at
                .filter(|_| on_handle)
                .map(|q| ui.interact(egui::Rect::from_center_size(q, egui::vec2(24.0, 24.0)), egui::Id::unique("handle"), egui::Sense::drag()));
            dragged = if handle.is_some_and(|h| h.dragged()) {
                Some("handle")
            } else if view.dragged() {
                Some("view")
            } else {
                None
            };
        });
        out.textures_delta.clear();
        dragged
    }

    /// A finger on a handle that egui knows only once the pointer is there (a Move arrow) drags
    /// the handle, not the view under it (#23): when it slides at once, and when a slow frame
    /// brings its landing and the end of the wait together.
    #[test]
    fn a_finger_takes_a_handle_that_shows_under_it() {
        let moved = |x: f32| egui::Event::PointerMoved(egui::pos2(x, 40.0));
        let slide = |rests: bool, slow: bool, together: bool| {
            let mut p = AndroidPointers::default();
            let ctx = egui::Context::default();
            drag_frame(&mut p, &ctx, Vec::new());
            p.note(&touch(1, TouchPhase::Started, 100.0), finger(1), 1.0);
            if let Some(held) = p.held.as_mut().filter(|_| slow) {
                held.since -= FINGER_PRESS_WAIT;
            }
            let mut events = vec![egui_touch(1, egui::TouchPhase::Start, 100.0), moved(100.0), primary(100.0, true)];
            if !together {
                drag_frame(&mut p, &ctx, std::mem::take(&mut events));
            }
            if rests {
                if let Some(held) = p.held.as_mut() {
                    held.since -= FINGER_PRESS_WAIT;
                }
                drag_frame(&mut p, &ctx, Vec::new());
            }
            let mut dragged = None;
            for x in [130.0, 160.0, 190.0, 220.0] {
                p.note(&touch(1, TouchPhase::Moved, f64::from(x)), finger(1), 1.0);
                events.extend([egui_touch(1, egui::TouchPhase::Move, x), moved(x)]);
                dragged = drag_frame(&mut p, &ctx, std::mem::take(&mut events));
            }
            dragged
        };
        let handle = Some("handle");
        assert_eq!(slide(true, false, false), handle, "it rests first");
        assert_eq!(
            [slide(false, false, false), slide(false, true, false), slide(false, false, true)],
            [handle; 3],
            "it slides at once; a slow frame; both in one frame"
        );
    }

    /// A second finger that lands once the first one's press reached egui moves egui's pointer
    /// to it, right after its touch, so the first finger's press is a drag, never a click; a pen
    /// keeps its pointer.
    #[test]
    fn a_later_second_finger_takes_the_first_fingers_click_away() {
        let mut p = AndroidPointers::default();
        p.note(&touch(1, TouchPhase::Started, 10.0), finger(1), 1.0);
        p.held = None;
        p.note(&touch(2, TouchPhase::Started, 50.0), finger(2), 1.0);
        let landed = egui_touch(2, egui::TouchPhase::Start, 50.0);
        let gone = egui::Event::PointerGone;
        let mut events = vec![landed.clone(), gone.clone()];
        p.finger_taps(&mut events);
        assert_eq!(events, vec![landed, egui::Event::PointerMoved(egui::pos2(50.0, 40.0)), gone]);
        // A finger beside a pen's stroke leaves the pen's pointer alone.
        let mut p = AndroidPointers::default();
        p.note(&touch(3, TouchPhase::Started, 10.0), Some(pen(3, true, false)), 1.0);
        p.note(&touch(4, TouchPhase::Started, 50.0), finger(4), 1.0);
        let mut events = Vec::new();
        p.finger_taps(&mut events);
        assert!(events.is_empty());
    }

    /// A finger that slides pans or pinches; one finger is a plain tap; four make nothing.
    #[test]
    fn only_a_still_tap_of_two_or_three_counts() {
        let mut p = AndroidPointers::default();
        assert!(tap_of(&mut p, &[1, 2], 20.0).is_empty(), "the fingers slid: a pan");
        assert!(tap_of(&mut p, &[3], 0.0).is_empty(), "one finger is egui's own tap");
        assert!(tap_of(&mut p, &[4, 5, 6, 7], 0.0).is_empty());
        // A cancelled finger (Android took the gesture) makes no tap.
        p.note(&touch(8, TouchPhase::Started, 10.0), finger(8), 1.0);
        p.note(&touch(9, TouchPhase::Started, 50.0), finger(9), 1.0);
        p.finger_taps(&mut Vec::new());
        p.note(&touch(8, TouchPhase::Cancelled, 10.0), finger(8), 1.0);
        p.note(&touch(9, TouchPhase::Ended, 50.0), finger(9), 1.0);
        let mut events = Vec::new();
        p.finger_taps(&mut events);
        assert!(events.is_empty());
        // A pen in the gesture: the pen's, not a finger tap.
        p.note(&touch(10, TouchPhase::Started, 10.0), finger(10), 1.0);
        p.note(&touch(11, TouchPhase::Started, 50.0), Some(pen(11, true, false)), 1.0);
        p.note(&touch(11, TouchPhase::Ended, 50.0), Some(pen(11, false, false)), 1.0);
        p.note(&touch(10, TouchPhase::Ended, 10.0), finger(10), 1.0);
        p.finger_taps(&mut events);
        assert!(events.is_empty());
    }

    /// Fingers held longer than a tap are a hold, not a tap.
    #[test]
    fn a_slow_tap_is_no_tap() {
        let mut t = TapTracker::default();
        let at = egui::pos2(10.0, 10.0);
        assert_eq!(t.note(1, Phase::Down, at, 0.0), None);
        assert_eq!(t.note(2, Phase::Down, at, 0.1), None);
        assert_eq!(t.note(1, Phase::Up, at, 0.2), None);
        assert_eq!(t.note(2, Phase::Up, at, FINGER_TAP_TIME + 0.01), None);
        assert_eq!(t.note(3, Phase::Down, at, 1.0), None);
        assert_eq!(t.note(4, Phase::Down, at, 1.1), None);
        assert_eq!(t.note(3, Phase::Up, at, 1.2), None);
        assert_eq!(t.note(4, Phase::Up, at, 1.3), Some(FingerTap::Two(at)));
    }
}
