//! SolidCraft (Android port), port issue #27: learning a pen's button. Some pens send their button
//! as a keyboard key the port doesn't know, so Preferences › Pen & Touch can listen for it: the key
//! that arrives becomes the pen's button (its right-click) while the pen is near the screen or was
//! just used, and stays an ordinary key otherwise. The platform hands over the keys; the choice of
//! what may be learned is here.

use serde::{Deserialize, Serialize};

use crate::SolveApp;

/// How long Learn waits for the pen's button, in seconds.
const WAIT: f64 = 15.0;

/// A key as Android names it: its key code, and the scan code for a key Android has no name for
/// (key code 0).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PenKey {
    pub key: u32,
    pub scan: u32,
}

/// How the last Learn ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Learned,
    /// The button already reaches the app as a pen's.
    Works,
    /// A key that keeps its own job.
    Refused,
    Nothing,
}

#[derive(Default)]
pub struct Learner {
    /// The platform can hand over keys (the Android app).
    pub supported: bool,
    /// When Learn was pressed, in egui's time.
    since: Option<f64>,
    pub outcome: Option<Outcome>,
}

impl Learner {
    pub fn learning(&self) -> bool {
        self.since.is_some()
    }

    pub(crate) fn start(&mut self, now: f64) {
        (self.since, self.outcome) = (Some(now), None);
    }

    pub(crate) fn cancel(&mut self) {
        self.since = None;
    }

    fn end(&mut self, outcome: Outcome) {
        (self.since, self.outcome) = (None, Some(outcome));
    }
}

/// Android's stylus button keys and F21, which the patched winit takes as a pen's button already.
fn known(key: PenKey) -> bool {
    matches!(key.key, 308 | 309 | 334)
}

/// Whether `key` may become the pen's button: not one a person types, moves or leaves with, nor
/// the system's (Android's `KEYCODE_*` numbers). Page Up and Page Down may: some pens send them.
fn learnable(key: PenKey) -> bool {
    match key.key {
        0 => key.scan != 0,
        // Home, Back, call, digits, arrows, volume, power, camera, letters, punctuation,
        // modifiers, Tab, Space, Enter, Delete, brackets, @, + and Menu.
        1..=82 => false,
        // Escape to Break, Home, End and Insert.
        111..=124 => false,
        // F1 to F12, Num Lock and the number pad.
        131..=163 => false,
        // Mute, app switch, brightness, sleep and wake.
        164 | 187 | 220 | 221 | 223 | 224 => false,
        _ => true,
    }
}

/// One frame of Learn: `heard` is the key the platform handed over since the last one.
pub fn tick(app: &mut SolveApp, heard: Option<PenKey>, now: f64) {
    let Some(since) = app.pen_key.since else { return };
    let button_held = app.pointers.pen_reading().is_some_and(|r| r.buttons & (2 | 4) != 0);
    match heard {
        Some(key) if known(key) => app.pen_key.end(Outcome::Works),
        Some(key) if learnable(key) => {
            app.preferences.pen_key = Some(key);
            app.pen_key.end(Outcome::Learned);
        }
        Some(_) => app.pen_key.end(Outcome::Refused),
        None if button_held => app.pen_key.end(Outcome::Works),
        None if now - since > WAIT => app.pen_key.end(Outcome::Nothing),
        None => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn key(key: u32) -> PenKey {
        PenKey { key, scan: 0 }
    }

    #[test]
    fn learn_takes_a_pens_key_and_refuses_the_ones_people_use() {
        let mut app = SolveApp::new(solidcraft_engine::Session::default(), crate::Services::default());
        // Not listening: a key is nobody's business.
        tick(&mut app, Some(key(335)), 0.0);
        assert_eq!((app.preferences.pen_key, app.pen_key.outcome), (None, None));
        // Back, volume down, A, Enter, Escape, Ctrl, F5, number pad 5, a key with neither code.
        for refused in [4, 25, 29, 66, 111, 113, 135, 149, 0] {
            app.pen_key.start(0.0);
            tick(&mut app, Some(key(refused)), 1.0);
            assert_eq!((app.preferences.pen_key, app.pen_key.outcome), (None, Some(Outcome::Refused)), "{refused}");
        }
        app.pen_key.start(0.0);
        tick(&mut app, Some(key(334)), 1.0);
        assert_eq!((app.preferences.pen_key, app.pen_key.outcome), (None, Some(Outcome::Works)), "F21 is one already");
        for learned in [key(92), key(335), PenKey { key: 0, scan: 0x2f3 }] {
            app.pen_key.start(0.0);
            tick(&mut app, Some(learned), 1.0);
            assert_eq!((app.preferences.pen_key, app.pen_key.outcome), (Some(learned), Some(Outcome::Learned)));
            assert!(!app.pen_key.learning());
        }
    }

    #[test]
    fn learn_gives_up_when_nothing_arrives_and_keeps_what_it_knew() {
        let mut app = SolveApp::new(solidcraft_engine::Session::default(), crate::Services::default());
        app.preferences.pen_key = Some(key(335));
        app.pen_key.start(10.0);
        tick(&mut app, None, 10.0 + WAIT - 1.0);
        assert!(app.pen_key.learning());
        tick(&mut app, None, 10.0 + WAIT + 1.0);
        assert_eq!((app.preferences.pen_key, app.pen_key.outcome), (Some(key(335)), Some(Outcome::Nothing)));
        assert!(!app.pen_key.learning());
    }
}
