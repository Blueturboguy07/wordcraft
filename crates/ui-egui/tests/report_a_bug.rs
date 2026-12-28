//! The page "Report a Bug". A test binary of its own: the page is one switch for the whole process.

use egui_kittest::kittest::Queryable;
use serde_json::json;
use wordcraft_ui_egui::{Services, WordApp};

#[test]
fn report_a_bug_is_at_the_top_right_and_quit_still_asks() {
    let mut app = WordApp::new(wordcraft_engine::Session::new(wordcraft_doc::Document::from_text("one")), Services::default());
    app.ui.language = "en".into();
    app.integrated_titlebar = true;
    // The smallest window, with the frame of the desktop app: the page is drawn in place of `ui`.
    // The app gets 760 x 480: the harness keeps a margin of 8 points on each side.
    let mut h = egui_kittest::Harness::builder().with_size(egui::vec2(776.0, 496.0)).build_ui_state(
        |ui, app: &mut WordApp| {
            let ctx = ui.ctx().clone();
            craft_publik::report::behind(&ctx, || app.logic(&ctx));
            if !craft_publik::report::is_open() {
                app.ui(ui);
            }
        },
        app,
    );
    h.run_steps(6);
    let (button, account) = (h.get_by_label("Report a Bug").rect(), h.get_by_label("Account").rect());
    assert!(button.right() <= 768.0 && button.bottom() <= 36.0 && account.right() <= button.left(), "{button:?} {account:?}");
    // The File page has it above its content, which starts 30 points down.
    h.state_mut().run("ui.backstage", json!({"value": true})).unwrap();
    h.run_steps(3);
    let button = h.get_by_label("Report a Bug").rect();
    assert!(button.right() <= 768.0 && button.bottom() <= 38.0, "{button:?}");

    // The button of the Help tab runs this command. ⌘Q comes through, closes the page and asks.
    h.state_mut().run("ui.reportBug", json!({})).unwrap();
    assert!(craft_publik::report::is_open());
    h.state_mut().run("text.insert", json!({"text": "two"})).unwrap();
    h.key_press_modifiers(egui::Modifiers::MAC_CMD | egui::Modifiers::COMMAND, egui::Key::Q);
    h.run_steps(3);
    assert!(!craft_publik::report::is_open() && h.state().dialog.is_some() && !h.state().quit_requested);
}
