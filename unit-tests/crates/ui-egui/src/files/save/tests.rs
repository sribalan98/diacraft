use super::*;

#[test]
fn a_refusal_is_told_as_a_sentence_that_says_nothing_was_changed() {
    let link = EngineError::Failed {
        cmd: "file.save_as".into(),
        msg: "the drawing could not be saved: a link stands where the file should be, and it does not lead to this drawing's own file; name the file itself"
            .into(),
    };
    let text = save_failure_text("plan.vsdx", &link);
    assert!(text.starts_with("plan.vsdx was not saved. The drawing could not be saved: a link stands"), "{text}");
    assert!(text.contains("name the file itself.") && text.contains("not changed"), "{text}");
    assert!(!text.contains("file.save_as") && !text.contains('`'), "no command id: {text}");
}

/// The engine's words, as the card and the status bar show them: a capital letter first, a full stop at the end and not twice, the ends trimmed.
#[test]
fn the_engines_words_become_a_sentence() {
    assert_eq!(sentence("the drawing could not be saved: no room"), "The drawing could not be saved: no room.");
    assert_eq!(sentence("  already said.  "), "Already said.");
    assert_eq!(sentence("a part (/x/y.bin)"), "A part (/x/y.bin).");
    assert_eq!(sentence("éclair"), "Éclair.");
}

#[test]
fn a_bug_is_told_without_its_details() {
    let text = save_failure_text("a.vsdx", &EngineError::Internal { cmd: "file.save".into(), msg: "index out of bounds: secret".into() });
    assert!(text.contains("internal problem") && !text.contains("secret"), "{text}");
}

/// A card is not raised over another: the one on the screen keeps its place (and the roots it was raised under), and what was asked is said not to have been done.
#[test]
fn a_question_is_not_raised_over_another() {
    let ctx = Context::default();
    let mut app = DiacraftApp::new(diacraft_engine::Session::new(), None);
    app.execute("file.new", &json!({})).expect("a drawing");
    app.execute("page.add", &json!({})).expect("an edit, so that the drawing has unsaved changes");
    assert!(app.is_dirty());
    // With no card up, it asks.
    app.ask_then(&ctx, Then::New);
    assert_eq!(app.saving.asking, Some(Then::New));
    app.saving.asking = None;
    // With a card of any of the four up, it asks nothing and says so.
    for raise in [
        |s: &mut Saving| s.changed = Some(SaveAgain::InPlace),
        |s: &mut Saving| s.replacing = Some(Replacing::Save("a.vsdx".to_owned())),
        |s: &mut Saving| s.asking = Some(Then::Close),
    ] {
        let mut app = DiacraftApp::new(diacraft_engine::Session::new(), None);
        app.execute("file.new", &json!({})).expect("a drawing");
        app.execute("page.add", &json!({})).expect("an edit");
        raise(&mut app.saving);
        let before = (app.saving.asking.clone(), app.saving.replacing.clone(), app.saving.changed.clone());
        app.ask_then(&ctx, Then::New);
        assert_eq!(
            (app.saving.asking.clone(), app.saving.replacing.clone(), app.saving.changed.clone()),
            before,
            "the card that was up is as it was"
        );
        assert!(app.notice().is_some_and(|n| n.contains("waiting for its answer")), "{:?}", app.notice());
    }
}

/// The window runs `watch_close` for a close the desktop asked for, in a frame of its own.
fn close_asked(app: &mut DiacraftApp, ctx: &Context) {
    let mut input = egui::RawInput::default();
    input.viewports.entry(egui::ViewportId::ROOT).or_default().events.push(egui::ViewportEvent::Close);
    let mut output = ctx.run_ui(input, |ui| app.watch_close(ui.ctx()));
    // (The pass's texture changes are not applied by anything here: dropping them unhandled is a panic of epaint's.)
    output.textures_delta.clear();
}

/// A close the desktop asks for is held back while any card of the saving flow is on the screen, the one about unsaved changes too (as `ask_then` holds back what it is asked): the
/// card that was raised first keeps its place, what it was raised for and **the roots it was raised under** (a request's New, answered under the request's roots), and is not
/// replaced by a close card that takes the roots of the frame the person closed in.
#[test]
fn a_close_is_not_raised_over_the_question_about_unsaved_changes_and_keeps_the_roots_it_was_raised_under() {
    use diacraft_engine::file_access::{AutomationRoots, confine_automation, current};
    let dir = std::env::temp_dir().join(format!("diacraft-save-close-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a folder for the root");
    let roots = AutomationRoots::new(&[], &[dir.as_path()]).expect("a root").expect("roots");
    let ctx = Context::default();
    let mut app = DiacraftApp::new(diacraft_engine::Session::new(), None);
    app.execute("file.new", &json!({})).expect("a drawing");
    app.execute("page.add", &json!({})).expect("an edit, so that the drawing has unsaved changes");
    // A request asks (File > New, by a key it sent), under its roots.
    confine_automation(Some(&roots), || app.ask_then(&ctx, Then::New));
    let under_roots = |app: &DiacraftApp| app.saving.asking_scope.clone().run(|| current().is_some());
    assert_eq!(app.saving.asking, Some(Then::New));
    assert!(under_roots(&app), "the question was raised under the request's roots");
    // The person closes the window, in a frame that has no roots.
    close_asked(&mut app, &ctx);
    assert_eq!(app.saving.asking, Some(Then::New), "the question on the screen is answered first, and not replaced by the close");
    assert!(under_roots(&app), "and it keeps the roots it was raised under");
    assert!(!app.saving.may_close, "and nothing closed");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The cards that already held a close back still do, and a close with no card up asks, with the roots of the frame it came in.
#[test]
fn a_close_with_no_card_up_asks_and_one_with_a_card_up_does_not() {
    let ctx = Context::default();
    let dirty = || {
        let mut app = DiacraftApp::new(diacraft_engine::Session::new(), None);
        app.execute("file.new", &json!({})).expect("a drawing");
        app.execute("page.add", &json!({})).expect("an edit");
        app
    };
    let mut app = dirty();
    close_asked(&mut app, &ctx);
    assert_eq!(app.saving.asking, Some(Then::Close), "no card was up: the close asks");
    for raise in [|s: &mut Saving| s.changed = Some(SaveAgain::InPlace), |s: &mut Saving| s.replacing = Some(Replacing::Save("a.vsdx".to_owned()))] {
        let mut app = dirty();
        raise(&mut app.saving);
        close_asked(&mut app, &ctx);
        assert_eq!(app.saving.asking, None, "a card was up: the close is held back");
    }
    let mut clean = DiacraftApp::new(diacraft_engine::Session::new(), None);
    clean.execute("file.new", &json!({})).expect("a drawing");
    close_asked(&mut clean, &ctx);
    assert_eq!(clean.saving.asking, None, "nothing to save: nothing is asked");
}

/// A window with a drawing that has unsaved changes and a master window of it, with no changes of its own, in front: what `master.edit` on the control channel leaves.
fn dirty_drawing_behind_a_clean_master_window() -> DiacraftApp {
    let mut app = DiacraftApp::new(diacraft_engine::Session::new(), None);
    app.execute("file.new", &json!({})).expect("a drawing");
    app.execute("shape.drop", &json!({"page": 1, "master": "rectangle", "x": 2.0, "y": 2.0})).expect("an edit, and a master in the drawing");
    let master = app.session().document().and_then(|doc| doc.masters.iter().next().map(|master| master.id)).expect("the drawing holds a master");
    app.execute("master.edit", &json!({"master": master})).expect("a master window");
    assert!(!app.session().is_dirty() && app.session().drawing_is_dirty(), "the window in front is clean and the drawing is not");
    app
}

/// The close asks for the drawing, whichever window is in front. Catches a close that asks nothing because the window in front has no changes.
#[test]
fn a_close_with_a_clean_master_window_in_front_asks_for_the_drawing() {
    let ctx = Context::default();
    let mut app = dirty_drawing_behind_a_clean_master_window();
    close_asked(&mut app, &ctx);
    assert_eq!(app.saving.asking, Some(Then::Close));
    assert!(!app.saving.may_close, "and nothing closed");
}

/// The same for what replaces the drawing (a file opened from the desktop, a dropped file, the Open dialog): none of them asks the engine whether a master window is open, and each
/// takes the whole session. Catches a drawing replaced without a word while a master window with no changes is in front.
#[test]
fn an_open_with_a_clean_master_window_in_front_asks_first() {
    let ctx = Context::default();
    let mut app = dirty_drawing_behind_a_clean_master_window();
    app.ask_then(&ctx, Then::Open(PathBuf::from("other.vsdx")));
    assert_eq!(app.saving.asking, Some(Then::Open(PathBuf::from("other.vsdx"))));
}

#[test]
fn a_save_chooser_that_fails_is_said_and_still_clears_what_waited_on_the_save() {
    use std::sync::Arc;

    let failing: SavePicker = Arc::new(|_| panic!("the dialog could not be started"));
    let ctx = Context::default();
    let mut app = DiacraftApp::new(diacraft_engine::Session::new(), None).with_save_picker(failing);
    app.execute("file.new", &json!({})).expect("a drawing");
    app.saving.after = Some(Then::Close);
    app.save_as(&ctx);
    assert!(app.save_dialog_open(), "the chooser is running");
    for _ in 0..200 {
        app.advance_save(&ctx);
        if !app.save_dialog_open() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert_eq!(app.notice(), Some("The file chooser closed."));
    assert!(!app.save_dialog_open(), "no dialog is left waiting");
    assert_eq!(app.saving.after, None, "a close that waited on the save stays called off");
    assert!(!app.saving.may_close, "and nothing closed");
}

#[test]
fn a_refusal_past_the_steps_is_said_as_any_other_refusal_is() {
    let words = "the page is too large to recalculate".to_owned();
    let past = EngineError::PastSteps { cmd: "shapedata.set".to_owned(), msg: words.clone() };
    let failed = EngineError::Failed { cmd: "shapedata.set".to_owned(), msg: words };
    assert_eq!(save_failure_text("Plan.vsdx", &past), save_failure_text("Plan.vsdx", &failed));
    let exported = |e: &EngineError| crate::files::export::export_failure_text("Plan.pdf", e);
    assert_eq!(exported(&past), exported(&failed));
    assert_eq!(crate::features::data::file::words(&past), crate::features::data::file::words(&failed));
    assert_eq!(crate::dialogs::shape_data::words(&past), crate::dialogs::shape_data::words(&failed));
}
