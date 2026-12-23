//! The start of DiaCraft (vectors): a start shows a new,
//! empty, untitled, unsaved drawing with no File view over it, which asks nothing and leaves nothing behind while nobody has changed it.
//!
//! The start's drawing is [`diacraft_ui_egui::start_session`], which the desktop app and the browser app both start on., the requests macOS hands over, are in
//! `open/desktop_open_requests.rs`; the browser's are in `integration-tests/apps/diacraft-web/it`.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use diacraft_engine::Session;
use diacraft_engine::prefs::RecentStore;
use diacraft_ui_egui::clock::Clock;
use diacraft_ui_egui::prefs_host::{LocaleSource, MemoryHost, Profile, WindowPrefs};
use diacraft_ui_egui::{DiacraftApp, DocumentOpens, start_session};
use egui::{Key, ViewportCommand, ViewportEvent, ViewportId};
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use crate::edit::text::editing::key;
use crate::files::saving::ctrl;
use crate::support::{Rest, TempDir, Window, commands, press, run_command, window};

const WIDE: [f32; 2] = [1280.0, 900.0];

/// The window of a start: the drawing the desktop app and the browser app begin with, and a recent list that is on.
fn start_app() -> DiacraftApp {
    DiacraftApp::new(start_session(), None).with_recent(RecentStore::in_memory())
}

fn start_window() -> Window {
    let mut w = window(start_app(), WIDE);
    w.rest();
    w
}

/// Asks the window to close, as its close button does. → whether the window held the close back.
fn held_back(w: &mut Window) -> bool {
    w.input_mut().viewports.entry(ViewportId::ROOT).or_default().events.push(ViewportEvent::Close);
    w.step();
    commands(w).iter().any(|c| matches!(c, ViewportCommand::CancelClose))
}

fn page_setup(session: &mut Session) -> (Value, Value) {
    let setup = session.execute("page.setup", &json!({})).unwrap();
    (setup["page_width"].clone(), setup["page_height"].clone())
}

fn recent_names(w: &Window) -> Vec<String> {
    w.state().recent().recent().map(|e| Path::new(&e.path).file_name().unwrap().to_string_lossy().into_owned()).collect()
}

/// A drawing with one page named `page`, saved by the engine as `name` in `dir`.
fn saved(dir: &TempDir, name: &str, page: &str) -> PathBuf {
    let path = dir.file(name);
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    session.execute("page.rename", &json!({"id": 1, "name": page})).unwrap();
    session.execute("file.save_as", &json!({"path": path})).unwrap();
    path
}

fn page_names(w: &Window) -> Vec<String> {
    w.state().session().document().unwrap().pages.iter().map(|p| p.name.to_string()).collect()
}

fn wait(w: &mut Window, what: &str, done: impl Fn(&Window) -> bool) {
    let started = Instant::now();
    while !done(w) {
        assert!(started.elapsed() < Duration::from_secs(30), "{what} did not happen in 30 s");
        w.step();
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// And -2: one foreground page named Page-1 with no shapes, no file, nothing to save, a journal of exactly one `file.new` with `{}`, and the page and the
/// stencils of a session that ran `file.new` itself.
#[test]
fn the_start_is_the_drawing_that_new_makes() {
    let mut started = start_session();
    let doc = started.document().expect("a start has a drawing");
    assert_eq!(doc.pages.len(), 1);
    let page = doc.pages.iter().next().unwrap();
    assert_eq!(&*page.name, "Page-1");
    assert!(!page.background && doc.page(page.id).unwrap().shapes.is_empty());
    assert!(started.path().is_none() && !started.is_dirty());
    assert_eq!(started.journal().to_vec(), [("file.new".to_owned(), json!({}))]);

    let mut new = Session::new();
    new.execute("file.new", &json!({})).unwrap();
    assert_eq!(started.stencils().open_builtins(), new.stencils().open_builtins());
    assert_eq!(page_setup(&mut started), page_setup(&mut new));
}

/// And -13: the window on the start shows the drawing as `Drawing1` with one page and no File view. A window made on a session with no drawing still says that there is none.
#[test]
fn the_start_window_shows_drawing1_and_no_file_view() {
    let w = start_window();
    assert_eq!(w.state().status_text(), "Drawing1 · 1 page");
    assert_eq!(w.state().window_title(), "Drawing1 - DiaCraft");
    assert!(w.state().window_state()["backstage"].is_null(), "no File view over the start");
    assert!(!w.state().is_modal_open(), "and no dialog");

    assert_eq!(DiacraftApp::new(Session::new(), None).status_text(), "No document open");
}

/// And -4: the untouched start closes without a question, after what is only the window's own too (zoom, pan, a tab, a stencil opened) and after an undo. An
/// edit asks, and so does a turned View setting, which is the drawing's.
#[test]
fn an_untouched_start_closes_without_a_question_and_a_touched_one_asks() {
    let mut w = start_window();
    assert!(!held_back(&mut w), "nothing was done");
    assert!(!w.state().prompt_open());

    run_command(&mut w, "view.zoom", json!({"percent": 150}));
    run_command(&mut w, "view.pan", json!({"dx": 40, "dy": -20}));
    run_command(&mut w, "window.tab", json!({"tab": "Insert"}));
    run_command(&mut w, "window.theme", json!({"theme": "dark"}));
    run_command(&mut w, "window.backstage", json!({"page": "Home"}));
    run_command(&mut w, "window.backstage", json!({"page": "close"}));
    run_command(&mut w, "stencil.open", json!({"id": "flowchart"}));
    run_command(&mut w, "stencil.close", json!({"id": "basic"}));
    w.rest();
    assert!(!held_back(&mut w), "what is the window's changes nothing in the drawing");
    assert!(!w.state().prompt_open());

    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0}));
    w.rest();
    assert!(held_back(&mut w), "a shape was dropped");
    assert!(w.state().prompt_open());
    w.rest();
    press(&mut w, "prompt.cancel");
    w.rest();

    run_command(&mut w, "edit.undo", json!({}));
    w.rest();
    assert!(!held_back(&mut w), "the undo made it clean again");
    assert!(!w.state().prompt_open());

    run_command(&mut w, "view.grid", json!({}));
    w.rest();
    assert!(held_back(&mut w), "the grid is the drawing's setting");
    assert!(w.state().prompt_open());
}

/// An untouched start is on no list of recent drawings, and closing it writes nothing there.
#[test]
fn closing_the_untouched_start_leaves_no_recent_drawing() {
    let mut w = start_window();
    assert!(!held_back(&mut w));
    w.rest();
    assert!(recent_names(&w).is_empty(), "{:?}", recent_names(&w));
}

/// A start with a file shows that file and nothing beside it: no question at any frame, the File view closed, and the file alone on the recent list.
#[test]
fn a_start_with_a_file_shows_that_file_and_asks_nothing() {
    let dir = TempDir::new("start-with-file");
    let plan = saved(&dir, "plan.diacraft", "Plan");
    let mut w = window(start_app().opening_at_start(&plan), WIDE);
    let started = Instant::now();
    while w.state().session().path() != Some(plan.as_path()) {
        assert!(started.elapsed() < Duration::from_secs(30), "the file was not opened in 30 s");
        assert!(!w.state().prompt_open(), "the untouched start is let go with no question");
        w.step();
        std::thread::sleep(Duration::from_millis(5));
    }
    w.rest();
    assert!(!w.state().prompt_open());
    assert_eq!(page_names(&w), ["Plan"]);
    assert!(w.state().window_state()["backstage"].is_null());
    assert_eq!(recent_names(&w), ["plan.diacraft"]);
}

/// A file that fails at the start says so over the start's drawing, which stays, clean, and takes a shape once the message is dismissed. The file is not put on
/// the recent list.
#[test]
fn a_file_that_fails_at_the_start_leaves_the_untouched_blank_and_says_so() {
    let dir = TempDir::new("start-missing");
    let missing = dir.file("missing.diacraft");
    let mut w = window(start_app().opening_at_start(&missing), WIDE);
    wait(&mut w, "the message of the failed open", |w| w.state().open_error().is_some());
    let message = w.state().open_error().unwrap().to_owned();
    assert!(message.contains("missing.diacraft"), "{message}");
    w.rest();
    assert!(w.state().element("open-error.dismiss").is_some(), "the message is on the screen");
    w.get_by_label_contains("missing.diacraft");
    assert!(w.state().window_state()["backstage"].is_null());
    assert!(w.state().session().path().is_none() && !w.state().session().is_dirty());
    assert_eq!(page_names(&w), ["Page-1"]);
    assert!(recent_names(&w).is_empty());

    press(&mut w, "open-error.dismiss");
    w.rest();
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0}));
    assert_eq!(w.state().session().document().unwrap().page(1).unwrap().shapes.len(), 1);
}

/// An untouched start is let go with no question by every way a person replaces a drawing: Ctrl+N, a template's Create, Open (the system's dialog), a recent row and
/// a dropped file. Each is the person's, so it would ask of a drawing with changes. (a change made while a file is read, is `file_host/pending_open.rs`.)
#[test]
fn every_way_to_replace_the_untouched_start_asks_nothing() {
    let dir = TempDir::new("start-replaced");
    let plan = saved(&dir, "plan.diacraft", "Plan");
    let with_picker = |path: PathBuf| move |app: DiacraftApp| app.with_file_picker(Arc::new(move || Some(path.clone())));

    // Ctrl+N.
    let mut w = start_window();
    key(&mut w, Key::N, ctrl());
    assert!(!w.state().prompt_open());
    assert_eq!(w.state().status_text(), "Drawing2 · 1 page", "the next New is Drawing2");

    // A template's Create.
    let mut w = start_window();
    run_command(&mut w, "window.backstage", json!({"page": "New"}));
    press(&mut w, "backstage.tile.template.basic_flowchart");
    w.rest();
    press(&mut w, "backstage.detail.create");
    w.rest();
    assert!(!w.state().prompt_open());
    assert_eq!(w.state().session().stencils().open_builtins(), ["flowchart", "cross-functional"]);

    // The system's Open dialog (Ctrl+F12).
    let mut w = window(with_picker(plan.clone())(start_app()), WIDE);
    w.rest();
    key(&mut w, Key::F12, ctrl());
    assert!(!w.state().prompt_open());
    assert_eq!(page_names(&w), ["Plan"]);

    // A row of the recent list, from the File view's Home.
    let mut store = RecentStore::in_memory();
    store.add(&plan).unwrap();
    let mut w = window(DiacraftApp::new(start_session(), None).with_recent(store), WIDE);
    w.rest();
    run_command(&mut w, "window.backstage", json!({"page": "Home"}));
    w.rest();
    press(&mut w, "home.recent.row.0");
    w.rest();
    assert!(!w.state().prompt_open());
    assert_eq!(page_names(&w), ["Plan"]);

    // A file dropped on the window.
    let opens = DocumentOpens::default();
    let mut w = egui_kittest::Harness::builder()
        .with_size(WIDE)
        .build_eframe(|cc| start_app().with_clock(Clock::manual()).with_document_opens(opens.clone(), &cc.egui_ctx));
    w.rest();
    opens.push(&plan);
    wait(&mut w, "the dropped file", |w| w.state().session().path() == Some(plan.as_path()));
    assert!(!w.state().prompt_open());
}

// ------------------------------------------------------------------------------------------- Show New screen on launch (to -8)

/// The app of a start with the person's settings in `host`.
fn profile_app(host: &Arc<MemoryHost>) -> DiacraftApp {
    let (profile, _) = Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None));
    start_app().with_prefs(profile)
}

/// A host whose settings turn the option on or off.
fn settings(on: bool) -> Arc<MemoryHost> {
    let host = Arc::new(MemoryHost::default());
    host.set_config(&format!("[interface]\nnew_screen_on_launch = {on}\n"));
    host
}

fn new_screen(w: &Window) -> bool {
    w.state().window_state()["newScreenOnLaunch"].as_bool().expect("the state says it")
}

fn backstage(w: &Window) -> Value {
    w.state().window_state()["backstage"].clone()
}

/// With no such key it is off. Turned on and saved, the text holds `new_screen_on_launch = true` under `[interface]`, and the next window reads it. A window with no
/// settings keeps it for itself.
#[test]
fn show_new_screen_on_launch_is_off_at_first_and_kept_with_the_settings() {
    let host = Arc::new(MemoryHost::default());
    host.set_config("[interface]\nrecent_count = 7\n");
    let mut w = window(profile_app(&host), WIDE);
    w.rest();
    assert!(!new_screen(&w));
    run_command(&mut w, "window.newScreenOnLaunch", json!({"on": true}));
    assert!(new_screen(&w));
    w.state_mut().prefs_mut().unwrap().flush().unwrap();
    let text = host.config_text().unwrap();
    let interface = text.split("[interface]").nth(1).expect("an [interface] table");
    assert!(interface.contains("new_screen_on_launch = true"), "{text}");
    let mut again = window(profile_app(&host), WIDE);
    again.rest();
    assert!(new_screen(&again));

    let mut none = start_window();
    assert!(!new_screen(&none));
    run_command(&mut none, "window.newScreenOnLaunch", json!({}));
    assert!(new_screen(&none));
}

/// An `on` that is not true or false is refused in words and changes nothing; with none the setting turns over. The command is no edit and shows no File view.
#[test]
fn the_new_screen_command_turns_the_setting_and_changes_nothing_else() {
    let host = Arc::new(MemoryHost::default());
    let mut w = window(profile_app(&host), WIDE);
    w.rest();
    let untouched = |w: &Window| {
        let session = w.state().session();
        (session.revision(), session.history().unwrap().undo_len(), w.state().is_dirty(), backstage(w))
    };
    let before = untouched(&w);
    let refused = w.state_mut().execute("window.newScreenOnLaunch", &json!({"on": 5})).unwrap_err().to_string();
    assert!(refused.contains("on"), "{refused}");
    assert!(!new_screen(&w));
    for (params, expect) in
        [(json!({}), true), (json!({}), false), (json!({"on": true}), true), (json!({"on": true}), true), (json!({"on": false}), false)]
    {
        run_command(&mut w, "window.newScreenOnLaunch", params.clone());
        assert_eq!(new_screen(&w), expect, "{params}");
        assert_eq!(untouched(&w), before, "{params}");
    }
}

/// Turns the wheel over the dialog until the box is above its buttons.
fn scroll_to_the_box(w: &mut Window) {
    for _ in 0..40 {
        let (the_box, ok) = (w.state().element("options.newScreen").unwrap().rect, w.state().element("options.ok").unwrap().rect);
        if the_box.bottom() <= ok.top() - 8.0 {
            return;
        }
        crate::support::move_to(w, egui::pos2(the_box.center().x, ok.top() - 60.0));
        w.input_mut().events.push(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -40.0),
            phase: egui::TouchPhase::Move,
            modifiers: egui::Modifiers::NONE,
            source: egui::MouseWheelSource::Unknown,
        });
        for _ in 0..12 {
            w.step();
        }
        w.rest();
    }
    panic!("the box was not scrolled into the dialog");
}

fn advanced(w: &mut Window) {
    run_command(w, "window.options", json!({"tab": "Advanced"}));
    scroll_to_the_box(w);
}

/// -5 and -7: File > Options > Advanced has the box below the number of recent drawings, unticked at first, in a window of 900 by 600 too. A press and OK turn it on
/// and open no File view. A press and Cancel, and an OK with nothing changed, change nothing.
#[test]
fn the_options_box_sets_show_new_screen_on_launch() {
    let host = Arc::new(MemoryHost::default());
    let mut w = window(profile_app(&host), [900.0, 600.0]);
    w.rest();
    run_command(&mut w, "window.options", json!({"tab": "Advanced"}));
    let the_box = w.state().element("options.newScreen").expect("the box is drawn").rect;
    assert!(the_box.top() >= w.state().element("options.recentCount").unwrap().rect.bottom(), "below the number of recent drawings");
    assert_eq!(w.state().options_dialog_shows_new_screen(), Some(false));
    w.get_by_label_contains("With Show New screen on launch on, DiaCraft starts on the File view's Home page, and Back shows the new drawing.");
    scroll_to_the_box(&mut w);
    press(&mut w, "options.newScreen");
    assert_eq!(w.state().options_dialog_shows_new_screen(), Some(true));
    assert!(!new_screen(&w), "nothing is set until OK");
    press(&mut w, "options.ok");
    w.rest();
    assert!(w.state().options_dialog_tab().is_none() && new_screen(&w));
    assert!(backstage(&w).is_null(), "OK opens no File view");

    advanced(&mut w);
    assert_eq!(w.state().options_dialog_shows_new_screen(), Some(true));
    press(&mut w, "options.newScreen");
    press(&mut w, "options.cancel");
    w.rest();
    assert!(new_screen(&w), "Cancel sends nothing");
    advanced(&mut w);
    press(&mut w, "options.ok");
    w.rest();
    assert!(new_screen(&w), "an OK with nothing changed sends nothing");
    assert_eq!(w.state().ui_panics(), 0);
}

/// On, the start shows the File view on Home from its first frame, with the untouched drawing behind it: Save As works and Back or Escape shows the page. Off, no
/// File view.
#[test]
fn on_the_start_shows_home_with_the_blank_drawing_behind_it() {
    for back in ["backstage.back", "Escape"] {
        let app = profile_app(&settings(true)).with_save_picker(Arc::new(|_| None)).with_launch_page();
        assert_eq!(app.window_state()["backstage"], "Home", "before the first frame");
        let mut w = window(app, WIDE);
        assert_eq!(backstage(&w), "Home");
        w.rest();
        assert!(w.state().element("backstage.Save As").expect("the rail").enabled, "there is a drawing");
        assert!(!w.state().is_dirty());
        if back == "Escape" {
            key(&mut w, Key::Escape, egui::Modifiers::NONE);
        } else {
            press(&mut w, back);
        }
        w.rest();
        assert!(backstage(&w).is_null());
        assert_eq!(page_names(&w), ["Page-1"]);
        assert!(!held_back(&mut w), "closing the untouched drawing asks nothing");
    }
    let app = profile_app(&settings(false)).with_launch_page();
    assert!(app.window_state()["backstage"].is_null());
}

/// A start that names a file never shows Home, whether the file opens or fails.
#[test]
fn a_start_with_a_file_never_shows_home() {
    let dir = TempDir::new("home-with-file");
    let plan = saved(&dir, "plan.diacraft", "Plan");
    let missing = dir.file("missing.diacraft");
    for path in [&plan, &missing] {
        let app = profile_app(&settings(true)).opening_at_start(path).with_launch_page();
        assert!(app.window_state()["backstage"].is_null());
        let mut w = window(app, WIDE);
        let started = Instant::now();
        while w.state().session().path() != Some(plan.as_path()) && w.state().open_error().is_none() {
            assert!(started.elapsed() < Duration::from_secs(30), "the file was not read in 30 s");
            assert!(backstage(&w).is_null(), "no Home page in any frame");
            w.step();
            std::thread::sleep(Duration::from_millis(5));
        }
        w.rest();
        assert!(backstage(&w).is_null());
        if path == &plan {
            assert_eq!(page_names(&w), ["Plan"]);
        } else {
            assert!(w.state().element("open-error.dismiss").is_some(), "the message is on the screen");
        }
    }
}

/// On macOS: a file the desktop handed over before the first frame is a start with a file too.
#[test]
fn a_start_with_a_request_waiting_never_shows_home() {
    let dir = TempDir::new("home-with-request");
    let plan = saved(&dir, "plan.diacraft", "Plan");
    let opens = DocumentOpens::default();
    opens.push(&plan);
    let host = settings(true);
    let mut w = egui_kittest::Harness::builder().with_size(WIDE).build_eframe(|cc| {
        let app = profile_app(&host).with_clock(Clock::manual()).with_document_opens(opens.clone(), &cc.egui_ctx).with_launch_page();
        assert!(app.window_state()["backstage"].is_null());
        app
    });
    wait(&mut w, "the file handed over", |w| w.state().session().path() == Some(plan.as_path()));
    assert!(backstage(&w).is_null());
}
