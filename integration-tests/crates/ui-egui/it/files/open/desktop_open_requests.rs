//! Desktop document requests at the window boundary, before startup and between UI frames.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use diacraft_engine::Session;
use diacraft_engine::prefs::RecentStore;
use diacraft_testkit::mxfile::{mxfile, plain_page};
use diacraft_ui_egui::clock::Clock;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::snap_reader::SnapReader;
use diacraft_ui_egui::{DiacraftApp, DocumentOpens, start_session};
use serde_json::json;

use super::{page_names, step_until};
use crate::edit::text::editing::{frame_of, key, type_text};
use crate::files::fixture;
use crate::files::saving::ctrl;
use crate::support::{Rest, TempDir, Window, press, run_command};

/// The native integration supplies this interface in RawInput. The window should use the
/// ordinary bounded file reader, never the handle's whole-file read on the UI thread.
#[derive(Debug)]
struct DroppedPath(PathBuf);

impl egui::DroppedFile for DroppedPath {
    fn path(&self) -> &Path {
        &self.0
    }

    fn bytes(&self) -> Result<Vec<u8>, String> {
        panic!("a native drop should only hand the path to File Open")
    }
}

/// Two files with different page names verify the document that reached the engine as well as its path.
fn desktop_drawing(dir: &TempDir, name: &str, page: &str) -> PathBuf {
    let path = dir.file(name);
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    session.execute("page.rename", &json!({"id": 1, "name": page})).unwrap();
    session.execute("file.save_as", &json!({"path": path})).unwrap();
    path
}

fn desktop_window(opens: DocumentOpens, app: DiacraftApp) -> Window {
    egui_kittest::Harness::builder().with_size([900.0, 600.0]).allow_missing_glyphs().build_eframe(|cc| {
        app.with_clock(Clock::manual())
            .with_inline_pictures(bundled_drawer())
            .with_snap_reader(SnapReader::inline())
            .with_document_opens(opens, &cc.egui_ctx)
    })
}

fn drop_path(w: &mut Window, path: &Path) {
    w.input_mut().dropped_files.push(Arc::new(DroppedPath(path.to_owned())));
}

#[test]
fn window_file_drops_follow_earlier_desktop_requests_and_keep_their_order_across_errors() {
    let dir = TempDir::new("window-drops");
    let first = desktop_drawing(&dir, "100% #本.diacraft", "Dropped first");
    let last = desktop_drawing(&dir, "A+B.diacraft", "Dropped last");
    let missing = dir.file("missing.diacraft");
    let opens = DocumentOpens::default();
    let mut w = desktop_window(opens.clone(), DiacraftApp::new(Session::new(), None));

    w.input_mut().hovered_files.push(egui::HoveredFile { path: Some(last.clone()), ..Default::default() });
    w.step();
    w.input_mut().hovered_files.clear(); // A cancelled OS drag.
    w.step();
    assert!(w.state().opening_now().is_none() && w.state().session().path().is_none());

    opens.push(&missing);
    drop_path(&mut w, &first);
    drop_path(&mut w, Path::new("https://example.invalid/drawing.diacraft"));
    drop_path(&mut w, &last);
    step_until(&mut w, 10, "earlier desktop request", |w| w.state().open_error().is_some());
    assert!(w.state().open_error().unwrap().contains("missing.diacraft"));
    assert!(w.state().session().path().is_none());
    w.state_mut().dismiss_open_error();
    step_until(&mut w, 10, "invalid dropped path", |w| w.state().open_error().is_some());
    assert!(w.state().open_error().unwrap().contains("file path"));
    assert_eq!(w.state().session().path(), Some(first.as_path()));
    assert_eq!(page_names(&w), ["Dropped first"]);
    w.state_mut().dismiss_open_error();
    step_until(&mut w, 10, "last dropped drawing", |w| w.state().session().path() == Some(last.as_path()));
    assert_eq!(page_names(&w), ["Dropped last"]);
}

#[cfg(unix)]
#[test]
fn a_dropped_non_text_path_gets_the_ordinary_refusal_once_even_if_eframe_replays_the_input() {
    use std::os::unix::ffi::OsStrExt;

    let dir = TempDir::new("drop-raw-path");
    desktop_drawing(&dir, "a\u{fffd}.diacraft", "Lossy name must not open");
    let path = dir.path().join(std::ffi::OsStr::from_bytes(b"a\xff.diacraft"));
    let mut w = desktop_window(DocumentOpens::default(), DiacraftApp::new(Session::new(), None));
    let ctx = w.ctx.clone();
    let mut input = egui::RawInput::default();
    input.dropped_files.push(Arc::new(DroppedPath(path)));
    eframe::App::raw_input_hook(w.state_mut(), &ctx, &mut input);
    assert!(input.dropped_files.is_empty(), "an occluded frame hands the remaining input back to eframe");
    eframe::App::raw_input_hook(w.state_mut(), &ctx, &mut input);
    step_until(&mut w, 10, "non-text name refusal", |w| w.state().open_error().is_some());
    assert!(w.state().open_error().unwrap().contains("its name is not text"));
    assert!(w.state().session().path().is_none());
    w.state_mut().dismiss_open_error();
    w.rest();
    assert!(w.state().opening_now().is_none() && w.state().open_error().is_none());
}

#[test]
fn desktop_open_retains_cold_and_warm_files_and_waits_for_a_failed_open_to_be_acknowledged() {
    let dir = TempDir::new("desktop-ordered");
    let first = desktop_drawing(&dir, "Old 100% + #1.diacraft", "The first drawing");
    let second = desktop_drawing(&dir, "Café #2.diacraft", "The second drawing");
    let missing = dir.file("missing.diacraft");
    let opens = DocumentOpens::default();
    opens.push(&first);
    opens.push(&missing);
    // The ordinary startup read gets its turn even when the desktop has already delivered several files.
    let app = DiacraftApp::new(Session::new(), None).opening_at_start(dir.file("missing at launch.diacraft"));
    let mut w = desktop_window(opens.clone(), app);
    step_until(&mut w, 10, "startup file error", |w| w.state().open_error().is_some());
    assert!(w.state().open_error().unwrap().contains("missing at launch.diacraft"));
    assert!(w.state().session().path().is_none());
    w.state_mut().dismiss_open_error();
    step_until(&mut w, 10, "missing-file error", |w| w.state().open_error().is_some());
    assert_eq!(w.state().session().path(), Some(first.as_path()));
    assert_eq!(page_names(&w), ["The first drawing"]);
    assert!(w.state().open_error().unwrap().contains("missing.diacraft"));
    opens.push(&second);
    w.rest();
    assert_eq!(w.state().session().path(), Some(first.as_path()));
    press(&mut w, "open-error.dismiss");
    step_until(&mut w, 10, "second file open", |w| w.state().session().path() == Some(second.as_path()));
    assert_eq!(page_names(&w), ["The second drawing"]);
}

/// A launch name that is not Unicode is refused in words, as a missing file is told, and no drawing of another name is opened.
#[cfg(unix)]
#[test]
fn a_launch_file_whose_name_is_not_unicode_is_refused_in_words() {
    use std::os::unix::ffi::OsStringExt;

    let dir = TempDir::new("desktop-not-text");
    let odd = dir.file("x").with_file_name(std::ffi::OsString::from_vec(b"bad\xffname.vsdx".to_vec()));
    let app = DiacraftApp::new(Session::new(), None).opening_at_start(odd);
    let mut w = desktop_window(DocumentOpens::default(), app);
    step_until(&mut w, 10, "the refusal", |w| w.state().open_error().is_some());
    let said = w.state().open_error().unwrap();
    assert!(said.contains("could not be opened: its name is not text DiaCraft can use"), "{said}");
    assert!(w.state().session().path().is_none());
}

#[test]
fn desktop_open_respects_cancel_discard_and_save_on_an_unsaved_drawing() {
    let opens = DocumentOpens::default();
    check_unsaved(opens.clone(), |_, path| opens.push(path));
}

#[test]
fn window_file_drops_respect_cancel_discard_and_save_on_an_unsaved_drawing() {
    check_unsaved(DocumentOpens::default(), drop_path);
}

#[test]
fn desktop_open_asks_to_save_a_focused_size_field_on_a_clean_drawing() {
    let opens = DocumentOpens::default();
    check_focused_width(opens.clone(), |_, path| opens.push(path));
}

#[test]
fn keyboard_open_asks_to_save_a_focused_size_field_on_a_clean_drawing() {
    // The system's Open dialog from the keyboard is Ctrl+F12: Ctrl+O opens the File view's Open page.
    check_focused_width(DocumentOpens::default(), |w, _| key(w, egui::Key::F12, ctrl()));
}

fn check_focused_width(opens: DocumentOpens, choose: impl Fn(&mut Window, &Path)) {
    let dir = TempDir::new("desktop-pane-edit");
    let first = fixture::write(dir.path(), "first.vsdx", &fixture::filled_vsdx(3.0, 4.0, 1.0, 1.0, "#FF0000", 0));
    let next = desktop_drawing(&dir, "next.diacraft", "Next drawing");
    let chosen = next.clone();
    let app = DiacraftApp::new(Session::new(), None).opening_at_start(&first).with_file_picker(Arc::new(move || Some(chosen.clone())));
    let mut w = desktop_window(opens, app);
    step_until(&mut w, 10, "first drawing", |w| w.state().session().path() == Some(first.as_path()));
    run_command(&mut w, "edit.select", json!({"ids": [1]}));
    run_command(&mut w, "window.pane", json!({"pane": "size_position", "shown": true}));
    press(&mut w, "pane.size.width");
    key(&mut w, egui::Key::A, ctrl());
    type_text(&mut w, "3");
    assert_eq!(w.state().pane_field_text("pane.size.width"), Some("3"));
    assert_eq!(w.state().pane_edits_open(), 1);
    assert!(!w.state().is_dirty());
    assert_eq!(frame_of(&w, 1).2, 1.0);

    choose(&mut w, &next);
    w.rest();
    assert!(w.state().prompt_open(), "Open must count the typed width before replacing the drawing");
    assert!(w.state().opening_now().is_none());
    press(&mut w, "prompt.cancel");
    assert_eq!(w.state().session().path(), Some(first.as_path()));
    assert_eq!(frame_of(&w, 1).2, 3.0);
    assert!(w.state().is_dirty());

    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(frame_of(&w, 1).2, 1.0);
    assert!(!w.state().is_dirty(), "one undo takes back the width");
    press(&mut w, "pane.size.width");
    assert_eq!(w.state().pane_edits_open(), 1);
    drop_path(&mut w, &next);
    w.rest();
    assert_eq!(w.state().session().path(), Some(next.as_path()), "an untouched field allows Open");
}

fn check_unsaved(opens: DocumentOpens, deliver: impl Fn(&mut Window, &Path)) {
    let dir = TempDir::new("desktop-unsaved");
    let first = desktop_drawing(&dir, "from-cli.diacraft", "On disk");
    let next = desktop_drawing(&dir, "from-desktop.diacraft", "Chosen in Finder");
    let mut w = desktop_window(opens, DiacraftApp::new(Session::new(), None).opening_at_start(&first));
    step_until(&mut w, 10, "command-line drawing", |w| w.state().session().path() == Some(first.as_path()));
    run_command(&mut w, "page.rename", json!({"id": 1, "name": "Keep this edit"}));
    deliver(&mut w, &next);
    step_until(&mut w, 10, "unsaved prompt", |w| w.state().prompt_open());
    assert_eq!(page_names(&w), ["Keep this edit"]);
    w.rest();
    press(&mut w, "prompt.cancel");
    w.rest();
    assert!(w.state().is_dirty());
    assert!(!w.state().prompt_open(), "Cancel finishes this delivery");
    assert_eq!(w.state().session().path(), Some(first.as_path()));
    deliver(&mut w, &next);
    step_until(&mut w, 10, "second unsaved prompt", |w| w.state().prompt_open());
    w.rest();
    press(&mut w, "prompt.dont_save");
    step_until(&mut w, 10, "chosen drawing", |w| w.state().session().path() == Some(next.as_path()));
    assert_eq!(page_names(&w), ["Chosen in Finder"]);
    assert!(!w.state().is_dirty());

    // Save must finish on the old drawing before the new one is installed.
    run_command(&mut w, "page.rename", json!({"id": 1, "name": "Saved before leaving"}));
    deliver(&mut w, &first);
    step_until(&mut w, 10, "save prompt", |w| w.state().prompt_open());
    w.rest();
    press(&mut w, "prompt.save");
    step_until(&mut w, 10, "first file reopened", |w| w.state().session().path() == Some(first.as_path()));
    assert_eq!(page_names(&w), ["On disk"]);
    deliver(&mut w, &next);
    step_until(&mut w, 10, "saved file reopened", |w| w.state().session().path() == Some(next.as_path()));
    assert_eq!(page_names(&w), ["Saved before leaving"]);
}

#[test]
fn desktop_open_can_load_behind_the_timed_startup_splash() {
    let dir = TempDir::new("desktop-splash");
    let file = desktop_drawing(&dir, "cold.diacraft", "Cold file");
    let opens = DocumentOpens::default();
    opens.push(&file);
    let app = DiacraftApp::new(Session::new(), None).with_start_splash();
    let mut w = desktop_window(opens, app);
    step_until(&mut w, 10, "file behind the splash", |w| w.state().session().path() == Some(file.as_path()));
    assert_eq!(w.state().splash_kind(), Some(diacraft_ui_egui::splash::SplashKind::Start));
    assert_eq!(page_names(&w), ["Cold file"]);
}

/// A request that is refused before it is read closes the File view, so that its message is seen and does not hold back the requests after it. Both refusals:
/// one that is not a local file, and more files waiting than the queue takes.
#[test]
fn a_refused_request_closes_the_file_view_so_its_message_is_seen() {
    let opens = DocumentOpens::default();
    let mut w = desktop_window(opens.clone(), DiacraftApp::new(start_session(), None));
    run_command(&mut w, "window.backstage", json!({"page": "Home"}));
    assert_eq!(w.state().window_state()["backstage"], "Home");
    opens.push(Path::new("https://example.org/a.diacraft"));
    step_until(&mut w, 10, "the refusal", |w| w.state().open_error().is_some());
    assert!(w.state().window_state()["backstage"].is_null(), "in the frame that takes the request");
    assert!(w.state().open_error().unwrap().contains("cannot open"), "{:?}", w.state().open_error());

    // The overflow notice: 65 refusals fill the queue's 64 places and its one slot for the notice.
    w.state_mut().dismiss_open_error();
    w.rest();
    for _ in 0..65 {
        opens.push(Path::new("relative.diacraft"));
    }
    for _ in 0..64 {
        step_until(&mut w, 10, "a queued refusal", |w| w.state().open_error().is_some());
        w.state_mut().dismiss_open_error();
    }
    run_command(&mut w, "window.backstage", json!({"page": "Home"}));
    step_until(&mut w, 10, "the overflow notice", |w| w.state().open_error().is_some_and(|e| e.starts_with("Too many files")));
    assert!(w.state().window_state()["backstage"].is_null());
}

/// Two files handed to a start are opened in the one window, the second replacing the first with no question, and both are on the recent list, the second first.
#[test]
fn two_files_handed_to_a_start_leave_the_second_on_view_and_both_recent() {
    let dir = TempDir::new("two-files");
    let a = desktop_drawing(&dir, "a.diacraft", "First");
    let b = desktop_drawing(&dir, "b.diacraft", "Second");
    let opens = DocumentOpens::default();
    opens.push(&a);
    opens.push(&b);
    let app = DiacraftApp::new(start_session(), None).with_recent(RecentStore::in_memory());
    let mut w = desktop_window(opens, app);
    let started = Instant::now();
    while w.state().session().path() != Some(b.as_path()) || w.state().opening_now().is_some() {
        assert!(started.elapsed() < Duration::from_secs(30), "the two files were not opened in 30 s");
        assert!(!w.state().prompt_open(), "no question");
        w.step();
        std::thread::sleep(Duration::from_millis(5));
    }
    w.rest();
    assert!(!w.state().prompt_open());
    assert_eq!(page_names(&w), ["Second"]);
    let recent: Vec<String> = w.state().recent().recent().map(|e| Path::new(&e.path).file_name().unwrap().to_string_lossy().into_owned()).collect();
    assert_eq!(recent, ["b.diacraft", "a.diacraft"]);
}

/// A diagram inside a picture, dropped on the window while a drawing is open, opens as that new drawing.
#[test]
fn a_dropped_picture_that_holds_a_diagram_opens_as_that_new_drawing() {
    let dir = TempDir::new("drop-diagram-picture");
    let before = desktop_drawing(&dir, "before.diacraft", "Open before");
    let source = fixture::write(dir.path(), "source.drawio", mxfile(&[plain_page("Inside", "")]).as_bytes());
    for name in ["flow.drawio.png", "flow.drawio.svg"] {
        let picture = dir.file(name);
        let mut session = Session::new();
        session.execute("file.open", &json!({"path": source})).unwrap();
        session.execute("file.save_as", &json!({"path": picture})).unwrap();
        let mut w = desktop_window(DocumentOpens::default(), DiacraftApp::new(Session::new(), None));
        drop_path(&mut w, &before);
        step_until(&mut w, 10, "the drawing that is open", |w| w.state().session().path() == Some(before.as_path()));
        drop_path(&mut w, &picture);
        step_until(&mut w, 10, "the diagram inside the picture", |w| page_names(w) == ["Inside"]);
        assert!(w.state().open_error().is_none(), "{name}: {:?}", w.state().open_error());
        assert!(w.state().session().path().is_none(), "{name}: a new drawing, with no file of its own");
    }
}

/// A new drawing with a shape, and so a master, and a master window of it with no changes of its own in front: what `master.edit` on the control channel leaves.
fn changed_drawing_behind_a_master_window(w: &mut Window) {
    run_command(w, "file.new", json!({}));
    run_command(w, "shape.drop", json!({"page": 1, "master": "rectangle", "x": 2.0, "y": 2.0}));
    let master = w.state().session().document().and_then(|doc| doc.masters.iter().next().map(|master| master.id)).expect("a master");
    run_command(w, "master.edit", json!({"master": master}));
    assert!(!w.state().session().is_dirty() && w.state().session().drawing_is_dirty(), "the window in front is clean and the drawing is not");
}

/// A file dropped while a master window is in front asks about the drawing behind it first: the open would take the whole session, the drawing and the window. Catches a drawing
/// replaced without a word.
#[test]
fn a_dropped_file_with_a_master_window_in_front_asks_first() {
    let dir = TempDir::new("drop-master");
    let other = desktop_drawing(&dir, "other.diacraft", "Dropped");
    let mut w = desktop_window(DocumentOpens::default(), DiacraftApp::new(Session::new(), None));
    changed_drawing_behind_a_master_window(&mut w);
    drop_path(&mut w, &other);
    step_until(&mut w, 10, "the question", |w| w.state().prompt_open());
    assert!(w.state().session().drawing_is_dirty() && w.state().session().path().is_none(), "nothing was opened");
}

/// The same for the file chosen with the Open dialog, which the File view's Browse button shows whatever window is in front.
#[test]
fn the_open_dialog_s_file_with_a_master_window_in_front_asks_first() {
    let dir = TempDir::new("open-master");
    let other = desktop_drawing(&dir, "other.diacraft", "Chosen");
    let chosen = other.clone();
    let app = DiacraftApp::new(Session::new(), None).with_file_picker(Arc::new(move || Some(chosen.clone())));
    let mut w = desktop_window(DocumentOpens::default(), app);
    changed_drawing_behind_a_master_window(&mut w);
    let ctx = w.ctx.clone();
    w.state_mut().pick_and_open(&ctx);
    step_until(&mut w, 10, "the question", |w| w.state().prompt_open());
    assert!(w.state().session().drawing_is_dirty() && w.state().session().path().is_none(), "nothing was opened");
}
