//! SolidCraft (Android port): the name box for a save where Android's file picker is missing or
//! turned off (port issue #25, asked for by OrangeP1rate). The picker asks for a name itself;
//! without it the host saves to a folder of its own choice, so the app asks first.

use crate::SolveApp;
use crate::ui_kit;

/// What the box was answered.
#[derive(Clone, Debug, PartialEq)]
pub enum Answer {
    /// The file name to save under, its extension included.
    Save(String),
    Cancel,
}

pub struct SaveName {
    /// The name the app offers.
    asked: String,
    /// The folder the file goes to, as the person knows it.
    folder: String,
    /// The name being typed, without the extension.
    typed: String,
    /// The file name for a typed name and the offered one (the host's rules for extensions).
    file_name: fn(&str, &str) -> String,
}

impl SaveName {
    pub fn new(asked: &str, folder: &str, file_name: fn(&str, &str) -> String) -> Self {
        let typed = asked.rsplit_once('.').map(|(stem, _)| stem).filter(|stem| !stem.is_empty()).unwrap_or(asked);
        Self { asked: asked.into(), folder: folder.into(), typed: typed.into(), file_name }
    }

    /// Draw the box after the app's own UI, whose input a pending picker holds back.
    pub fn show(&mut self, app: &SolveApp, ctx: &egui::Context) -> Option<Answer> {
        let _language = solidcraft_ui_text::scope(&app.preferences.language);
        self.draw(ctx)
    }

    fn draw(&mut self, ctx: &egui::Context) -> Option<Answer> {
        let named = |typed: &str| (!typed.trim().is_empty()).then(|| (self.file_name)(typed, &self.asked));
        let before = named(&self.typed);
        // The focused field would keep Enter to itself.
        let enter = ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter));
        // At the top, where the on-screen keyboard doesn't cover the buttons; the app behind takes
        // no input until the picker is answered, so the box needs no modal.
        let (closed, action) = ui_kit::Window::new(egui::Id::unique("sc_save_name"), "save", tr!("ui.save_as"))
            .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, solidcraft_theme::Tokens::get().space_8))
            .fields()
            .actions(tr!("ui.save"), tr!("ui.cancel"), None)
            .show(ctx, before.is_some(), |ui| {
                ui_kit::row(ui, tr!("save_name.name"), |ui| ui_kit::focused_text_field(ui, &mut self.typed, ""));
                let place = match named(&self.typed) {
                    Some(name) => tr!("save_name.goes_to", path = &format!("{}/{name}", self.folder)),
                    None => tr!("save_name.empty").to_string(),
                };
                ui_kit::text(ui, &place, ui_kit::Text::Report("save_name_place", false));
            });
        if closed || action == ui_kit::Action::Cancel {
            return Some(Answer::Cancel);
        }
        // Text typed in the frame of the answer counts.
        (enter || action == ui_kit::Action::Ok).then(|| named(&self.typed)).flatten().map(Answer::Save)
    }
}

/// Say where a save without a picker went: an ordinary message, as nothing failed.
pub fn saved(app: &mut SolveApp, path: &str) {
    let text = tr!(app, "save_name.saved", path = path);
    app.set_localized_status(text, false);
}

/// Say that there is no picker to choose a file with.
pub fn no_picker(app: &mut SolveApp) {
    let text = tr!(app, "save_name.no_picker").to_string();
    app.set_localized_status(text, true);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Services;
    use egui::{Event, Key, Modifiers};
    use solidcraft_engine::Session;

    fn with_extension(typed: &str, asked: &str) -> String {
        let extension = asked.rsplit_once('.').map(|(_, e)| e).unwrap_or_default();
        format!("{}.{extension}", typed.trim())
    }

    fn key(key: Key) -> Event {
        Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }
    }

    /// One frame with the box; the first frames only place it.
    fn frame(ctx: &egui::Context, name: &mut SaveName, events: Vec<Event>) -> Option<Answer> {
        let input =
            egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0))), events, ..Default::default() };
        let mut answer = None;
        let mut output = ctx.run_ui(input, |ui| answer = name.draw(ui.ctx()));
        output.textures_delta.clear();
        answer
    }

    fn opened(asked: &str) -> (egui::Context, SaveName) {
        let ctx = egui::Context::default();
        let mut name = SaveName::new(asked, "Download/SolidCraft", with_extension);
        for _ in 0..3 {
            assert_eq!(frame(&ctx, &mut name, vec![]), None, "the box waits for an answer");
        }
        (ctx, name)
    }

    #[test]
    fn enter_saves_under_the_offered_name() {
        let (ctx, mut name) = opened("Gear.v2.solidcraft");
        assert_eq!(name.typed, "Gear.v2", "the extension is not there to be deleted");
        assert_eq!(frame(&ctx, &mut name, vec![key(Key::Enter)]), Some(Answer::Save("Gear.v2.solidcraft".into())));
    }

    #[test]
    fn a_typed_name_is_the_files_name() {
        let (ctx, mut name) = opened("Gear.solidcraft");
        assert_eq!(frame(&ctx, &mut name, vec![Event::Text(" b".into())]), None);
        assert_eq!(frame(&ctx, &mut name, vec![key(Key::Enter)]), Some(Answer::Save("Gear b.solidcraft".into())));
    }

    #[test]
    fn an_empty_name_saves_nothing_and_escape_cancels() {
        let (ctx, mut name) = opened("Gear.solidcraft");
        name.typed = "  ".into();
        assert_eq!(frame(&ctx, &mut name, vec![key(Key::Enter)]), None);
        // The first Escape may only leave the field.
        let answers = [frame(&ctx, &mut name, vec![key(Key::Escape)]), frame(&ctx, &mut name, vec![key(Key::Escape)])];
        assert!(answers.contains(&Some(Answer::Cancel)), "{answers:?}");
    }

    /// The on-screen keyboard takes the lower half or more, on a phone held sideways too.
    #[test]
    fn the_box_stays_above_the_on_screen_keyboard() {
        let (ctx, _) = opened("Gear.solidcraft");
        let area = egui::containers::AreaState::load(&ctx, egui::Id::unique("sc_save_name")).unwrap();
        assert!(area.rect().bottom() < 200.0, "{:?}", area.rect());
    }

    #[test]
    fn where_the_file_went_is_a_translated_message_not_an_error() {
        let mut app = SolveApp::new(Session::default(), Services::default());
        app.preferences.language = "ru".into();
        saved(&mut app, "Download/SolidCraft/Yc.sc");
        let (text, _, error) = app.status.clone().unwrap();
        assert_eq!((text.as_str(), error), ("Сохранено: Download/SolidCraft/Yc.sc", false));
    }
}
