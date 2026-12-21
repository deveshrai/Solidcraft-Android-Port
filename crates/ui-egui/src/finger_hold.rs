//! SolidCraft (Android port), port issue #19: what a finger held still on the model opens when it
//! lifts. Upstream's Select Other is the default; Preferences › Pen & Touch can make it Search
//! Commands or the pen wheel instead, since Select Other is also in the two-finger tap's menu. A
//! mouse and a pen keep Select Other; a hold that moves on still draws a selection box.

use egui::Pos2;
use serde::{Deserialize, Serialize};

use crate::SolveApp;

/// A finger's long press, as Preferences › Pen & Touch sets it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum FingerHold {
    /// The list of everything under the finger (upstream's).
    #[default]
    #[serde(rename = "select_other")]
    SelectOther,
    /// Search Commands, as its shortcut opens it.
    #[serde(rename = "search")]
    Search,
    /// The view's menu as the pen wheel, round the finger.
    #[serde(rename = "wheel")]
    Wheel,
}

impl FingerHold {
    pub(crate) const ALL: [(&'static str, FingerHold); 3] =
        [("select_other", FingerHold::SelectOther), ("search", FingerHold::Search), ("wheel", FingerHold::Wheel)];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::SelectOther => "prefs.finger_hold_select_other",
            Self::Search => "prefs.finger_hold_search",
            Self::Wheel => "prefs.finger_hold_wheel",
        }
    }
}

/// A finger's hold lifted at `at` with nothing running: open what the preference says. False when
/// that is Select Other, which the caller opens as before.
pub(crate) fn lifted(app: &mut SolveApp, at: Pos2, held: crate::tool_modifiers::Held) -> bool {
    match app.preferences.finger_hold {
        FingerHold::SelectOther => false,
        FingerHold::Search => {
            app.start("ui.palette");
            true
        }
        FingerHold::Wheel => {
            crate::pen_wheel::open(app, at, held, false);
            true
        }
    }
}
