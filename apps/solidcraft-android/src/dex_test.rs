//! 0.57.0b-test: a test of moving the pointer's input by a DeX window's title bar (#9, #10).
//!
//! In a Samsung DeX window the pointer was reported off from what it pointed at, on older devices
//! (a Galaxy Tab S7+), and lined up maximized, where there is no title bar. Newer devices
//! (Android 15+) and Android 14's own desktop windows line up. So in DeX on Android 14 and
//! earlier the input moves down by the title bar's height, and a panel lets a tester move it
//! down, not at all or up, with a cross where the app thinks the pointer is.

/// Which way the pointer's input moves, by the title bar's height.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shift {
    Up,
    None,
    Down,
}

/// Android 14's API level: the last before edge-to-edge windows.
const LAST_OLD_ANDROID: i32 = 34;

impl Shift {
    /// The guess: down by the title bar in Samsung DeX on Android 14 (API 34) and earlier, with
    /// a title bar; otherwise none.
    pub fn auto(sdk: i32, dex: i32, caption_px: i32) -> Shift {
        if dex > 0 && sdk > 0 && sdk <= LAST_OLD_ANDROID && caption_px > 0 { Shift::Down } else { Shift::None }
    }

    /// How far it moves the input, in points, for a title bar `caption` points high (down is +).
    pub fn points(self, caption: f32) -> f32 {
        let caption = if caption.is_finite() { caption.max(0.0) } else { 0.0 };
        match self {
            Shift::Up => -caption,
            Shift::None => 0.0,
            Shift::Down => caption,
        }
    }
}

/// Move every pointer and touch position in `events` down by `dy` points (up when negative).
pub fn shift_events(events: &mut [egui::Event], dy: f32) {
    if dy == 0.0 || !dy.is_finite() {
        return;
    }
    let by = egui::vec2(0.0, dy);
    for e in events {
        match e {
            egui::Event::PointerMoved(pos) => *pos += by,
            egui::Event::PointerButton { pos, .. } => *pos += by,
            egui::Event::Touch { pos, .. } => *pos += by,
            _ => {}
        }
    }
}

/// The test's state: the tester's choice (none yet: the guess) and what the device reports.
#[derive(Default)]
pub struct DexTest {
    choice: Option<Shift>,
    hidden: bool,
    sdk: i32,
    /// 2: Samsung DeX by Samsung's own setting; 1: a window of its own on a Samsung device
    /// otherwise (One UI 8+ DeX leaves the setting off); 0: neither.
    dex: i32,
    caption_px: i32,
    /// The shift last written to the log, so each change is logged once.
    logged: Option<Shift>,
}

impl DexTest {
    /// What the device reports this frame: its API level, whether it is in DeX, and the title
    /// bar's height in pixels (0 without one).
    pub fn update(&mut self, sdk: i32, dex: i32, caption_px: i32) {
        (self.sdk, self.dex, self.caption_px) = (sdk, dex, caption_px);
        let shift = self.shift();
        if self.logged != Some(shift) {
            self.logged = Some(shift);
            log::info!("dex test: input {shift:?} (API {sdk}, DeX {dex}, title bar {caption_px} px, chosen {:?})", self.choice);
        }
    }

    /// The shift in use: the tester's choice, else the guess.
    pub fn shift(&self) -> Shift {
        self.choice.unwrap_or(Shift::auto(self.sdk, self.dex, self.caption_px))
    }

    /// The panel, in a window with a title bar, and a cross where the app thinks the pointer is.
    pub fn ui(&mut self, ctx: &egui::Context) {
        if self.caption_px <= 0 {
            return;
        }
        egui::Area::new(egui::Id::unique("dex_input_test"))
            .order(egui::Order::Foreground)
            .anchor(egui::Align2::LEFT_BOTTOM, egui::vec2(12.0, -56.0))
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    if self.hidden {
                        if ui.button("DeX input test").clicked() {
                            self.hidden = false;
                        }
                        return;
                    }
                    ui.strong("DeX input test (0.57.0b-test)");
                    let dex = match self.dex {
                        2 => "yes",
                        1 => "a Samsung window (not by Samsung's DeX setting)",
                        _ => "no",
                    };
                    ui.label(format!("Android API {}, Samsung DeX: {dex}, title bar {} px", self.sdk, self.caption_px));
                    ui.horizontal(|ui| {
                        ui.label("Move the input by the title bar:");
                        for (s, label) in [(Shift::Down, "Down"), (Shift::None, "Not"), (Shift::Up, "Up")] {
                            if ui.selectable_label(self.shift() == s, label).clicked() {
                                self.choice = Some(s);
                            }
                        }
                        if ui.small_button("Hide").clicked() {
                            self.hidden = true;
                        }
                    });
                    let guess = match Shift::auto(self.sdk, self.dex, self.caption_px) {
                        Shift::Down => "Down",
                        Shift::None => "Not",
                        Shift::Up => "Up",
                    };
                    ui.label(format!("This device's guess: {guess}. Pick the one where the red cross sits on the pointer's tip."));
                });
            });
        if !self.hidden
            && let Some(p) = ctx.pointer_latest_pos()
        {
            let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::unique("dex_input_cross")));
            let stroke = egui::Stroke::new(1.5, ctx.global_style().visuals.error_fg_color);
            for (a, b) in [((-9.0, 0.0), (-3.0, 0.0)), ((3.0, 0.0), (9.0, 0.0)), ((0.0, -9.0), (0.0, -3.0)), ((0.0, 3.0), (0.0, 9.0))] {
                painter.line_segment([p + egui::vec2(a.0, a.1), p + egui::vec2(b.0, b.1)], stroke);
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    /// Only Samsung DeX on Android 14 and earlier, in a window with a title bar, moves the input
    /// by itself: Android 15+, Android 14's own desktop windows and a maximized window don't.
    #[test]
    fn the_input_moves_by_itself_only_in_dex_on_android_14_and_earlier() {
        assert_eq!(Shift::auto(34, 2, 96), Shift::Down);
        assert_eq!(Shift::auto(30, 2, 96), Shift::Down);
        assert_eq!(Shift::auto(34, 1, 96), Shift::Down, "a Samsung window, DeX not by Samsung's setting");
        assert_eq!(Shift::auto(35, 2, 96), Shift::None);
        assert_eq!(Shift::auto(37, 1, 96), Shift::None);
        assert_eq!(Shift::auto(34, 0, 96), Shift::None);
        assert_eq!(Shift::auto(34, 2, 0), Shift::None);
        assert_eq!(Shift::auto(0, 2, 96), Shift::None);
    }

    #[test]
    fn pointer_and_touch_positions_move_by_the_title_bar() {
        let mut events = vec![
            egui::Event::PointerMoved(egui::pos2(10.0, 20.0)),
            egui::Event::PointerButton {
                pos: egui::pos2(10.0, 20.0),
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::Touch {
                device_id: egui::TouchDeviceId(1),
                id: egui::TouchId(1),
                phase: egui::TouchPhase::Start,
                pos: egui::pos2(5.0, 5.0),
                force: None,
            },
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Line,
                delta: egui::vec2(0.0, 1.0),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
                modifiers: egui::Modifiers::NONE,
            },
        ];
        let wheel = events[3].clone();
        shift_events(&mut events, Shift::Down.points(48.0));
        assert_eq!(events[0], egui::Event::PointerMoved(egui::pos2(10.0, 68.0)));
        assert!(matches!(events[1], egui::Event::PointerButton { pos, .. } if pos == egui::pos2(10.0, 68.0)));
        assert!(matches!(events[2], egui::Event::Touch { pos, .. } if pos == egui::pos2(5.0, 53.0)));
        assert_eq!(events[3], wheel, "a wheel has no position");
        shift_events(&mut events, Shift::Up.points(48.0));
        assert_eq!(events[0], egui::Event::PointerMoved(egui::pos2(10.0, 20.0)));
        for bad in [f32::NAN, f32::INFINITY, -5.0] {
            assert_eq!(Shift::Down.points(bad), 0.0);
        }
    }
}
