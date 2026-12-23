//! The list of recent drawings in the window: Home's Recent tab and the File view's Open page, what puts a drawing on the
//! list and what does not, a click or Enter on a row, a drawing that has gone, the keys, what the list keeps private, and `window.recent`. Vectors (with
//! the number fixed at 50). Every list is kept in a folder of the test's own, as `DIACRAFT_CONFIG_DIR` set to it gives, and every file is made here.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use diacraft_engine::Session;
use diacraft_engine::prefs::recent::{Timestamp, WallClock};
use diacraft_engine::prefs::{Location, Os, Probe, RecentOptions, RecentStore};
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::{DiacraftApp, ExportPicker, FilePicker};
use egui::{Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::json;

use crate::edit::text::editing::key;
use crate::files::fixture;
use crate::support::{Rest, TempDir, Window, call, controlled_with, elements_named, move_to, press, send, window};

/// The list of a profile in `dir`, as `DIACRAFT_CONFIG_DIR` set to it gives, with a clock that moves a second a reading from noon of 2026-11-29 (UTC).
fn store(dir: &Path) -> RecentStore {
    let dir = dir.as_os_str().to_owned();
    let env = move |key: &str| (key == "DIACRAFT_CONFIG_DIR").then(|| dir.clone());
    let probe = Probe { env: Box::new(env), exe_dir: None, platform_config_dir: None };
    let (store, report) = RecentStore::open(RecentOptions::new(Location::Auto).probe(probe).os(Os::Linux));
    assert!(report.dir.is_some() && report.notes.is_empty(), "{report:?}");
    store.with_clock(clock()).with_zone(diacraft_engine::prefs::recent::TimeZone::UTC)
}

fn clock() -> WallClock {
    let next = Arc::new(std::sync::atomic::AtomicI64::new(1_795_003_200));
    Arc::new(move || Timestamp::from_second(next.fetch_add(1, std::sync::atomic::Ordering::SeqCst)).unwrap())
}

/// A picker that answers the paths in `queue` one at a time, then nothing.
fn picker_of(queue: Vec<PathBuf>) -> FilePicker {
    let queue = Arc::new(Mutex::new(VecDeque::from(queue)));
    Arc::new(move || queue.lock().unwrap().pop_front())
}

/// An `.odg` drawing written by the engine.
fn odg(dir: &Path, name: &str) -> PathBuf {
    let path = dir.join(name);
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    session.execute("file.save_as", &json!({"path": path.to_str().unwrap()})).unwrap();
    path
}

fn app_with(recent: RecentStore) -> DiacraftApp {
    DiacraftApp::new(Session::new(), None).with_inline_pictures(bundled_drawer()).with_recent(recent)
}

fn ctrl() -> Modifiers {
    Modifiers { ctrl: true, command: true, ..Modifiers::NONE }
}

/// The row of `name`: the node whose accessible name starts with the name and its comma (name, folder, time).
fn row<'t>(w: &'t Window, name: &'t str) -> egui_kittest::Node<'t> {
    let start = format!("{name}, ");
    w.query_all_by_label_contains(name)
        .find(move |n| n.accesskit_node().label().is_some_and(|l| l.starts_with(&start)))
        .unwrap_or_else(|| panic!("no row of {name}"))
}

/// A plain drawing of one rectangle, saved by the engine as `name` (its type by the extension).
fn plain(dir: &Path, name: &str) -> PathBuf {
    let path = dir.join(name);
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    session.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0})).unwrap();
    session.execute("file.save_as", &json!({"path": path.to_str().unwrap()})).unwrap();
    path
}

/// The paths of the list's recent rows, newest first, as the store holds them.
fn listed(w: &Window) -> Vec<String> {
    w.state().recent().recent().map(|e| e.path.clone()).collect()
}

fn text(p: &Path) -> String {
    p.to_str().unwrap().to_owned()
}

/// The rows a page drew, top to bottom: the element names `prefix0`, `prefix1`, ... and their rectangles.
fn rows(w: &Window, prefix: &str) -> Vec<(String, egui::Rect)> {
    let mut rows: Vec<_> = elements_named(w, prefix).into_iter().map(|(n, r, _)| (n, r)).collect();
    rows.sort_by(|a, b| a.1.min.y.total_cmp(&b.1.min.y));
    rows
}

/// Opens the File view on `page`.
fn file_view(w: &mut Window, page: &str) {
    w.state_mut().execute("window.backstage", &json!({"page": page})).unwrap();
    w.rest();
}

/// The top of the label of the first node whose label starts with `start`.
fn top_of(w: &Window, start: &str) -> f32 {
    w.query_all_by_label_contains(start)
        .find(|n| n.accesskit_node().label().is_some_and(|l| l.starts_with(start)))
        .unwrap_or_else(|| panic!("no row labelled {start}"))
        .rect()
        .min
        .y
}

/// Every text the last frame painted, as its galley holds it: the rows' own lines and a tooltip.
fn painted_texts(w: &Window) -> Vec<String> {
    w.output()
        .shapes
        .iter()
        .filter_map(|c| match &c.shape {
            egui::Shape::Text(t) => Some(t.galley.text().to_owned()),
            _ => None,
        })
        .collect()
}

/// Keeps the pointer on the `y` line of the element `name` for longer than a tooltip waits, and gives the texts painted then.
fn hover_line(w: &mut Window, name: &str, y: f32) -> Vec<String> {
    let r = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect;
    // Away first, so that a tooltip left by the line before is not the one read.
    move_to(w, egui::pos2(2.0, 2.0));
    for _ in 0..3 {
        move_to(w, egui::pos2(r.left() + 200.0, r.top() + y));
    }
    for _ in 0..60 {
        w.step();
    }
    painted_texts(w)
}

/// Two drawings opened from the Open dialog are on Home's Recent tab after the window starts again, the newest first; Enter on the
/// older one's row opens it and brings its row to the top.
#[test]
fn v1_drawings_opened_from_the_dialog_are_listed_newest_first_after_a_restart_and_enter_opens_one() {
    let dir = TempDir::new("recent-v1");
    let profile = dir.path().join("profile");
    let a = fixture::write(dir.path(), "a.vsdx", &fixture::demo_vsdx());
    let b = odg(dir.path(), "b.odg");
    let mut w = window(app_with(store(&profile)).with_file_picker(picker_of(vec![a.clone(), b.clone()])), [1100.0, 760.0]);
    w.rest();
    for _ in 0..2 {
        // Ctrl+F12: the system's Open dialog.
        key(&mut w, Key::F12, ctrl());
    }
    assert_eq!(w.state().session().path(), Some(b.as_path()));
    assert_eq!(listed(&w), [text(&b), text(&a)]);
    w.state_mut().recent_mut().flush().unwrap();
    drop(w);
    // The window starts again on the same profile.
    let mut w = window(app_with(store(&profile)), [1100.0, 760.0]);
    file_view(&mut w, "Home");
    let shown = rows(&w, "home.recent.row.");
    assert_eq!(shown.len(), 2, "{shown:?}");
    assert!(top_of(&w, "b.odg") < top_of(&w, "a.vsdx"), "b.odg, the newest, is first");
    row(&w, "a.vsdx").focus();
    w.step();
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(w.state().session().path(), Some(a.as_path()), "Enter opened a.vsdx");
    assert!(w.state().window_state()["backstage"].is_null(), "the File view closed when the reading started");
    assert_eq!(listed(&w), [text(&a), text(&b)], "its row is first");
}

/// A drawing opened three times and saved once has one row; Save As puts the new file first and keeps the old row; a new drawing never saved and a
/// PNG export put nothing on the list.
#[test]
fn v2_one_row_for_a_drawing_save_as_puts_the_new_file_first_and_an_export_adds_nothing() {
    let dir = TempDir::new("recent-v2");
    let profile = dir.path().join("profile");
    let a = fixture::write(dir.path(), "a.vsdx", &fixture::demo_vsdx());
    let c = dir.path().join("c.diacraft");
    let png = dir.path().join("page.png");
    let save: diacraft_ui_egui::SavePicker = {
        let c = c.clone();
        Arc::new(move |_| Some(c.clone()))
    };
    let export: ExportPicker = {
        let png = png.clone();
        Arc::new(move |_| Some(png.clone()))
    };
    let app = app_with(store(&profile))
        .with_file_picker(picker_of(vec![a.clone(), a.clone(), a.clone()]))
        .with_save_picker(save)
        .with_export_picker(export);
    let mut w = window(app, [1100.0, 760.0]);
    w.rest();
    for _ in 0..3 {
        key(&mut w, Key::F12, ctrl());
    }
    key(&mut w, Key::S, ctrl());
    assert_eq!(listed(&w), [text(&a)], "one row for a.vsdx");
    // Save As (Ctrl+Shift+S) to c.diacraft.
    key(&mut w, Key::S, Modifiers { shift: true, ..ctrl() });
    assert_eq!(w.state().session().path(), Some(c.as_path()));
    assert_eq!(listed(&w), [text(&c), text(&a)], "c.diacraft first, a.vsdx second");
    // A PNG export, and a new drawing closed unsaved.
    let ctx = w.ctx.clone();
    w.state_mut().export_dialog(&ctx);
    w.rest();
    assert!(png.is_file(), "the export was written");
    w.state_mut().execute("file.new", &json!({})).unwrap();
    w.rest();
    assert_eq!(listed(&w), [text(&c), text(&a)], "no row for the export or the new drawing");
}

/// The window's part (the tests of the Options number are in `recent_menu.rs`): twelve drawings show ten rows on
/// Home and twelve on the Open page, in the same order, the favourite above them there; More drawings leads to the Open page.
#[test]
fn v3_home_shows_ten_rows_and_the_open_page_shows_them_all_in_the_same_order() {
    let dir = TempDir::new("recent-v3");
    let mut recent = store(&dir.path().join("profile"));
    for n in 0..12 {
        recent.add(&dir.path().join(format!("d{n:02}.vsdx"))).unwrap();
    }
    recent.set_favorite(&text(&dir.path().join("d03.vsdx")), true).unwrap();
    let mut w = window(app_with(recent), [1100.0, 1600.0]);
    let names = |w: &Window, prefix: &str| -> Vec<String> {
        rows(w, prefix)
            .iter()
            .map(|(name, r)| {
                let node = w
                    .query_all_by_label_contains(".vsdx, ")
                    .find(|n| (n.rect().center().y - r.center().y).abs() < 1.0)
                    .unwrap_or_else(|| panic!("{name}"));
                node.accesskit_node().label().unwrap_or_default().split(',').next().unwrap_or_default().to_owned()
            })
            .collect()
    };
    file_view(&mut w, "Home");
    let home = names(&w, "home.recent.row.");
    assert_eq!(home.len(), 10);
    assert_eq!(home.first().map(String::as_str), Some("d11.vsdx"), "newest first");
    file_view(&mut w, "Open");
    let open = names(&w, "open.recent.row.");
    assert_eq!(open.len(), 12);
    assert_eq!(open[..10], home[..], "the same order in both views");
    assert!(w.state().element("open.favorites.heading").is_some(), "the favourite above the recent rows");
    // The Options number caps the rows in both views; its tests are in `recent_menu.rs`. More drawings stays whatever it is.
    file_view(&mut w, "Home");
    w.get_by_label("More drawings").scroll_to_me();
    w.rest();
    // More drawings leads to the Open page, on Recent.
    w.get_by_label("More drawings").click();
    w.rest();
    assert_eq!(w.state().window_state()["backstage"], "Open");
    assert_eq!(w.state().window_state()["openPlace"], "Recent");
}

/// A row's tooltip is its full recorded path on one line, with no `~`, whether the pointer is on the name line or the folder line, on Home and on the Open
/// page, while the row's second line keeps its short folder.
#[test]
fn v15_a_rows_tooltip_is_its_full_path_on_both_lines_and_both_pages() {
    let dir = TempDir::new("recent-v15");
    let home = "/home/u";
    let path = format!("{home}/plans/a.vsdx");
    let mut recent = store(&dir.path().join("profile")).with_home(Some(PathBuf::from(home)));
    recent.add(Path::new(&path)).unwrap();
    let mut w = window(app_with(recent), [1100.0, 760.0]);
    for (page, prefix) in [("Home", "home.recent.row.0"), ("Open", "open.recent.row.0")] {
        file_view(&mut w, page);
        let label = row(&w, "a.vsdx").accesskit_node().label().unwrap_or_default().to_string();
        assert!(label.starts_with("a.vsdx, ~/plans, "), "{page}: the second line keeps the short folder: {label}");
        for (line, y) in [("name", 14.0), ("folder", 33.0)] {
            let texts = hover_line(&mut w, prefix, y);
            assert!(texts.iter().any(|t| t == &path), "{page}, {line} line: the tooltip holds the full path: {texts:?}");
            assert!(texts.iter().any(|t| t == "~/plans"), "{page}, {line} line: the folder line keeps its short folder: {texts:?}");
        }
    }
}

/// A long path: all 300 characters are in the tooltip, uncut.
#[test]
fn v15_a_long_path_is_all_in_the_tooltip() {
    let dir = TempDir::new("recent-v15-long");
    let home = "/home/u";
    let path = format!("{home}/{}/a.vsdx", "f".repeat(300 - home.len() - "/".len() - "/a.vsdx".len()));
    assert_eq!(path.chars().count(), 300);
    let mut recent = store(&dir.path().join("profile")).with_home(Some(PathBuf::from(home)));
    recent.add(Path::new(&path)).unwrap();
    let mut w = window(app_with(recent), [1100.0, 760.0]);
    file_view(&mut w, "Home");
    let texts = hover_line(&mut w, "home.recent.row.0", 14.0);
    assert!(texts.iter().any(|t| t == &path), "all 300 characters are in the tooltip: {texts:?}");
}

/// Observed: a drawing opened again comes first in both views; the row of the drawing this window holds closes the File view and shows it
/// as it is, with no question and no reading.
#[test]
fn v14_reopening_puts_a_row_first_in_both_views_and_the_open_drawings_row_only_shows_it() {
    let dir = TempDir::new("recent-v14");
    let [a, b, c] = ["a.vsdx", "b.vsdx", "c.vsdx"].map(|name| plain(dir.path(), name));
    let mut w = window(
        app_with(store(&dir.path().join("profile"))).with_file_picker(picker_of(vec![a.clone(), b.clone(), c.clone(), a.clone()])),
        [1100.0, 900.0],
    );
    w.rest();
    for _ in 0..3 {
        key(&mut w, Key::F12, ctrl());
    }
    assert_eq!(listed(&w), [text(&c), text(&b), text(&a)]);
    key(&mut w, Key::F12, ctrl());
    assert_eq!(listed(&w), [text(&a), text(&c), text(&b)]);
    file_view(&mut w, "Home");
    assert!(top_of(&w, "a.vsdx, ") < top_of(&w, "c.vsdx, "), "a first on Home");
    file_view(&mut w, "Open");
    assert!(top_of(&w, "a.vsdx, ") < top_of(&w, "c.vsdx, "), "a first on the Open page");
    let revision = w.state().session().revision();
    w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0})).unwrap();
    row(&w, "a.vsdx").click();
    w.rest();
    assert!(w.state().window_state()["backstage"].is_null(), "the File view closed");
    assert_eq!(w.state().session().path(), Some(a.as_path()));
    assert!(
        !w.state().prompt_open() && w.state().is_dirty() && w.state().session().revision() > revision,
        "the same drawing, with its change, and no question"
    );
}

/// A row whose file was renamed still shows, since showing the list looks at no file; Enter on it says the file is
/// gone, names it and its folder, leaves the drawing on view as it was and keeps the row; Remove from list takes the row away and makes no file.
#[test]
fn v6_a_gone_files_row_shows_as_before_says_so_when_opened_and_remove_from_list_takes_it_away() {
    let dir = TempDir::new("recent-v6");
    let folder = dir.path().join("plans");
    std::fs::create_dir_all(&folder).unwrap();
    let a = fixture::write(&folder, "a.vsdx", &fixture::demo_vsdx());
    let shown_before = {
        let mut w = window(app_with(store(&dir.path().join("profile"))).with_file_picker(picker_of(vec![a.clone()])), [1100.0, 760.0]);
        w.rest();
        key(&mut w, Key::F12, ctrl());
        w.state_mut().recent_mut().flush().unwrap();
        file_view(&mut w, "Home");
        label_of(&w, "a.vsdx")
    };
    std::fs::rename(&a, folder.join("z.vsdx")).unwrap();
    let mut w = window(app_with(store(&dir.path().join("profile"))), [1100.0, 760.0]);
    w.state_mut().execute("file.new", &json!({})).unwrap();
    w.rest();
    file_view(&mut w, "Home");
    assert_eq!(label_of(&w, "a.vsdx"), shown_before, "the row is as it was");
    row(&w, "a.vsdx").focus();
    w.step();
    key(&mut w, Key::Enter, Modifiers::NONE);
    let banner = w.state().open_error().unwrap().to_owned();
    assert!(banner.starts_with("a.vsdx could not be opened: it is no longer in "), "{banner}");
    assert!(banner.contains("plans") && banner.contains("It may have been moved, renamed or deleted."), "{banner}");
    assert!(w.state().session().path().is_none() && w.state().session().document().is_some(), "the drawing on view is unchanged");
    assert_eq!(listed(&w), [text(&a)], "the row stays");
    assert!(w.state().element("open-error.removeFromList").is_some_and(|e| e.enabled));
    press(&mut w, "open-error.removeFromList");
    w.rest();
    assert!(listed(&w).is_empty(), "the row is gone");
    assert!(!a.exists(), "no file was made");
    assert!(w.state().open_error().is_none(), "the message went with it");
}

/// Ctrl+O opens the File view on Open with Recent chosen and the first row focused; Ctrl+F12 shows the system's Open dialog; Down and Enter open the
/// second row's file, after the question about unsaved changes when the drawing has them.
#[test]
fn v7_ctrl_o_goes_to_the_open_page_ctrl_f12_to_the_dialog_and_down_enter_opens_the_second_row() {
    let dir = TempDir::new("recent-v7");
    let a = fixture::write(dir.path(), "a.vsdx", &fixture::demo_vsdx());
    let b = fixture::write(dir.path(), "b.vsdx", &fixture::demo_vsdx());
    let mut recent = store(&dir.path().join("profile"));
    recent.add(&a).unwrap();
    recent.add(&b).unwrap();
    let asked = Arc::new(Mutex::new(0_u32));
    let picker: FilePicker = {
        let asked = Arc::clone(&asked);
        Arc::new(move || {
            *asked.lock().unwrap() += 1;
            None
        })
    };
    let mut w = window(app_with(recent).with_file_picker(picker), [1100.0, 760.0]);
    w.state_mut().execute("file.new", &json!({})).unwrap();
    w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0})).unwrap();
    w.rest();
    assert!(w.state().is_dirty());
    key(&mut w, Key::O, ctrl());
    assert_eq!(w.state().window_state()["backstage"], "Open");
    assert_eq!(w.state().window_state()["openPlace"], "Recent");
    let first = row(&w, "b.vsdx");
    assert!(first.is_focused(), "the first row has the focus");
    // Ctrl+F12 shows the dialog, from the File view too.
    key(&mut w, Key::F12, ctrl());
    assert_eq!(*asked.lock().unwrap(), 1, "the dialog was shown");
    key(&mut w, Key::O, ctrl());
    key(&mut w, Key::ArrowDown, Modifiers::NONE);
    assert!(row(&w, "a.vsdx").is_focused(), "Down moved to the second row");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(w.state().prompt_open(), "the question about unsaved changes comes first");
    w.get_by_label("Don't Save").click();
    w.rest();
    assert_eq!(w.state().session().path(), Some(a.as_path()), "the second row's file opened");
}

/// DiaCraft until RQ8 answers: the row of the drawing on view closes the File view and keeps the drawing as it is, with no question and no reading.
#[test]
fn the_row_of_the_drawing_on_view_closes_the_file_view_and_reads_nothing() {
    let dir = TempDir::new("recent-same");
    let a = fixture::write(dir.path(), "a.vsdx", &fixture::demo_vsdx());
    let mut w = window(app_with(store(&dir.path().join("profile"))).with_file_picker(picker_of(vec![a.clone()])), [1100.0, 760.0]);
    w.rest();
    key(&mut w, Key::F12, ctrl());
    w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0})).unwrap();
    w.rest();
    file_view(&mut w, "Home");
    row(&w, "a.vsdx").click();
    w.rest();
    assert!(w.state().window_state()["backstage"].is_null());
    assert!(!w.state().prompt_open() && w.state().is_dirty(), "no question, and the changes are still there");
}

/// A drawing saved as each format and exported as SVG and PDF holds no path of the list, and no log line names the folder of a drawing of the list.
#[test]
fn v9_nothing_written_and_no_log_line_holds_a_path_of_the_list() {
    let logs = capture_logs();
    let dir = TempDir::new("recent-v9");
    let secret = dir.path().join("secret-client");
    std::fs::create_dir_all(&secret).unwrap();
    let a = plain(dir.path(), "a.vsdx");
    let b = plain(&secret, "b.vsdx");
    let mut w = window(app_with(store(&dir.path().join("profile"))).with_file_picker(picker_of(vec![b.clone(), a.clone()])), [1100.0, 760.0]);
    w.rest();
    key(&mut w, Key::F12, ctrl());
    key(&mut w, Key::F12, ctrl());
    assert_eq!(listed(&w), [text(&a), text(&b)]);
    let out = dir.path().join("out");
    std::fs::create_dir_all(&out).unwrap();
    for name in ["a.diacraft", "a.vsdx", "a.odg"] {
        w.state_mut().execute("file.save_as", &json!({"path": out.join(name).to_str().unwrap()})).unwrap();
    }
    for name in ["a.svg", "a.pdf"] {
        w.state_mut().execute("file.export", &json!({"path": out.join(name).to_str().unwrap()})).unwrap();
    }
    for entry in std::fs::read_dir(&out).unwrap() {
        let path = entry.unwrap().path();
        let bytes = std::fs::read(&path).unwrap();
        assert!(!contains(&bytes, b"secret-client"), "{path:?} holds a path of the list");
        // A package's parts are compressed: each is looked at inflated.
        for part in parts_of(&bytes) {
            assert!(!contains(&part, b"secret-client"), "{path:?} holds a path of the list in a part");
        }
    }
    let lines = logs.lock().unwrap().clone();
    assert!(!lines.is_empty(), "the log was captured");
    for line in &lines {
        assert!(!line.contains("secret-client") && !line.contains(&text(dir.path())), "a log line names a folder of the list: {line}");
    }
}

/// An open through the control channel puts nothing on the list; `window.recent list` answers only the drawings inside the automation read
/// roots; `window.state` carries the number of entries and no path.
#[test]
fn v11_a_programs_open_is_not_recorded_and_the_list_it_reads_is_kept_to_its_roots() {
    let dir = TempDir::new("recent-v11");
    let inside = dir.path().join("granted");
    let outside = dir.path().join("private");
    std::fs::create_dir_all(&inside).unwrap();
    std::fs::create_dir_all(&outside).unwrap();
    let a = fixture::write(&inside, "a.vsdx", &fixture::demo_vsdx());
    let b = fixture::write(&outside, "b.vsdx", &fixture::demo_vsdx());
    let mut recent = store(&dir.path().join("profile"));
    recent.add(&b).unwrap();
    let roots = diacraft_engine::file_access::AutomationRoots::new(&[inside.as_path()], &[]).unwrap();
    let (mut w, tx) = controlled_with(|app| app.with_recent(recent).with_automation_roots(roots));
    let answer = send(&tx, "engine.execute", json!({"command": "file.open", "params": {"path": text(&a)}}));
    w.rest();
    answer.try_recv().unwrap().unwrap();
    assert_eq!(w.state().session().path(), Some(a.as_path()));
    assert_eq!(listed(&w), [text(&b)], "the program's open is not recorded");
    // The person opens a.vsdx too: both are on the list, and the program reads only the one inside its roots.
    w.state_mut().recent_mut().add(&a).unwrap();
    let answer = call(&mut w, &tx, "engine.execute", json!({"command": "window.recent", "params": {"action": "list"}})).unwrap();
    let paths: Vec<&str> = answer["drawings"].as_array().unwrap().iter().map(|d| d["path"].as_str().unwrap()).collect();
    assert_eq!(paths, [text(&a).as_str()]);
    // Nor can it take off, open or count an entry outside its roots: the answer says nothing of b.vsdx, and the list keeps it.
    let refused =
        call(&mut w, &tx, "engine.execute", json!({"command": "window.recent", "params": {"action": "remove", "path": text(&b)}})).unwrap_err();
    assert!(refused.contains("outside"), "{refused}");
    let refused =
        call(&mut w, &tx, "engine.execute", json!({"command": "window.recent", "params": {"action": "open", "path": text(&b)}})).unwrap_err();
    assert!(refused.contains("automation"), "{refused}");
    assert_eq!(w.state().recent().count(), 2, "b.vsdx is still on the list");
    let removed = call(&mut w, &tx, "engine.execute", json!({"command": "window.recent", "params": {"action": "remove", "path": text(&a)}})).unwrap();
    assert_eq!((removed["removed"].as_bool(), removed["count"].as_u64()), (Some(true), Some(0)), "the count is of what lies inside the roots");
    let state = call(&mut w, &tx, "ui.inspect", json!({})).unwrap();
    let state_text = state.to_string();
    assert!(!state_text.contains("private"), "no path of the list in the window's state");
    assert_eq!(w.state().window_state()["recentCount"], 1);
}

/// `window.recent remove` takes a row off and leaves the file; `open` opens a drawing as `file.open` does, with no question, and a program's open is not recorded.
#[test]
fn window_recent_removes_and_opens_and_refuses_what_it_does_not_know() {
    let dir = TempDir::new("recent-command");
    let a = fixture::write(dir.path(), "a.vsdx", &fixture::demo_vsdx());
    let mut recent = store(&dir.path().join("profile"));
    recent.add(&a).unwrap();
    let mut w = window(app_with(recent), [1100.0, 760.0]);
    let refused = w.state_mut().execute("window.recent", &json!({"action": "shuffle"})).unwrap_err().to_string();
    assert!(refused.contains("list, open or remove"), "{refused}");
    let refused = w.state_mut().execute("window.recent", &json!({"action": "remove"})).unwrap_err().to_string();
    assert!(refused.contains("path"), "{refused}");
    w.state_mut().execute("window.recent", &json!({"action": "open", "path": text(&a)})).unwrap();
    w.rest();
    assert_eq!(w.state().session().path(), Some(a.as_path()));
    w.state_mut().execute("window.recent", &json!({"action": "remove", "path": text(&a)})).unwrap();
    assert!(listed(&w).is_empty());
    assert!(a.is_file());
}

/// The `DIACRAFT_NO_PREFS` in the window: no list at all, and Home's Recent tab shows its empty words right after an open.
#[test]
fn with_no_list_home_says_there_are_no_recent_drawings_after_an_open() {
    let dir = TempDir::new("recent-off");
    let a = fixture::write(dir.path(), "a.vsdx", &fixture::demo_vsdx());
    let mut w = window(app_with(RecentStore::off()).with_file_picker(picker_of(vec![a.clone()])), [1100.0, 760.0]);
    w.rest();
    key(&mut w, Key::F12, ctrl());
    assert_eq!(w.state().session().path(), Some(a.as_path()));
    file_view(&mut w, "Home");
    w.get_by_label("No recent drawings yet.");
    assert!(rows(&w, "home.recent.row.").is_empty());
}

/// The Open page's places: Recent, This PC and Browse; Browse shows the system's Open dialog; Esc leaves the File view.
#[test]
fn the_open_page_has_recent_this_pc_and_browse() {
    let dir = TempDir::new("recent-places");
    let asked = Arc::new(Mutex::new(0_u32));
    let picker: FilePicker = {
        let asked = Arc::clone(&asked);
        Arc::new(move || {
            *asked.lock().unwrap() += 1;
            None
        })
    };
    let mut w = window(app_with(store(&dir.path().join("profile"))).with_file_picker(picker), [1100.0, 760.0]);
    file_view(&mut w, "Open");
    for place in ["open.place.Recent", "open.place.ThisPC", "open.place.Browse", "open.tab.Drawings"] {
        assert!(w.state().element(place).is_some_and(|e| e.enabled), "{place}");
    }
    w.get_by_label("No recent drawings yet.");
    press(&mut w, "open.place.ThisPC");
    w.rest();
    assert_eq!(w.state().window_state()["openPlace"], "This PC");
    press(&mut w, "open.place.Browse");
    w.rest();
    assert_eq!(*asked.lock().unwrap(), 1, "Browse shows the dialog");
    // The rail's Open entry is the page.
    file_view(&mut w, "Home");
    press(&mut w, "backstage.Open");
    w.rest();
    assert_eq!(w.state().window_state()["backstage"], "Open");
}

/// The accessible name of the first node whose name holds `part`.
fn label_of(w: &Window, part: &str) -> String {
    row(w, part).accesskit_node().label().unwrap_or_default().to_string()
}

/// The inflated parts of a zip package, or none for a file that is not one.
fn parts_of(bytes: &[u8]) -> Vec<Vec<u8>> {
    let Ok(mut archive) = diacraft_container::zip::Archive::read(bytes, &diacraft_container::Limits::default()) else { return Vec::new() };
    (0..archive.entries().len()).filter_map(|k| archive.inflate(k, &mut diacraft_container::Work::default()).ok()).collect()
}

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}

/// A logger that keeps every line, for this test process (nextest runs each test in a process of its own).
fn capture_logs() -> Arc<Mutex<Vec<String>>> {
    static LINES: std::sync::OnceLock<Arc<Mutex<Vec<String>>>> = std::sync::OnceLock::new();
    struct Capture(Arc<Mutex<Vec<String>>>);
    impl log::Log for Capture {
        fn enabled(&self, _: &log::Metadata<'_>) -> bool {
            true
        }
        fn log(&self, record: &log::Record<'_>) {
            self.0.lock().unwrap().push(record.args().to_string());
        }
        fn flush(&self) {}
    }
    let lines = LINES.get_or_init(|| Arc::new(Mutex::new(Vec::new())));
    if log::set_boxed_logger(Box::new(Capture(Arc::clone(lines)))).is_ok() {
        log::set_max_level(log::LevelFilter::Trace);
    }
    Arc::clone(lines)
}

/// Pictures of Home's Open section, the Open page and a gone file's message as the window draws them, written to the folder `RECENT_LOOK_DUMP` names, for a person to look at: wide
/// and narrow, light and dark. Not a test of anything.
#[test]
#[ignore = "writes pictures of the recent list to RECENT_LOOK_DUMP, for a person to look at"]
fn a_look_at_the_recent_list() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let out = PathBuf::from(std::env::var_os("RECENT_LOOK_DUMP").expect("RECENT_LOOK_DUMP names the folder to write to"));
    std::fs::create_dir_all(&out).unwrap();
    let dir = TempDir::new("recent-look");
    let plans = dir.path().join("Client plans");
    std::fs::create_dir_all(&plans).unwrap();
    for (size, wide) in [([1280.0_f32, 900.0_f32], "wide"), ([640.0, 520.0], "narrow")] {
        for theme in ["light", "dark"] {
            let mut recent = store(&dir.path().join(format!("profile-{wide}-{theme}")));
            for name in [
                "Office floor plan.vsdx",
                "Network rack, second floor.odg",
                "Release process.diacraft",
                "A drawing with a long name that does not fit in a narrow window.vsdx",
            ] {
                recent.add(&plans.join(name)).unwrap();
            }
            recent.set_favorite(&text(&plans.join("Release process.diacraft")), true).unwrap();
            let textures = Textures::default();
            let app = app_with(recent);
            let mut w = egui_kittest::Harness::builder()
                .with_size(size)
                .with_step_dt(1.0 / 60.0)
                .renderer(textures.clone())
                .build_eframe(|_| app.with_clock(diacraft_ui_egui::clock::Clock::manual()));
            w.rest();
            w.state_mut().execute("window.theme", &json!({ "theme": theme })).unwrap();
            file_view(&mut w, "Home");
            row(&w, "Office floor plan.vsdx").scroll_to_me();
            w.rest();
            save_png(&out.join(format!("{wide}-{theme}-home.png")), paint(&w, &textures));
            key(&mut w, Key::O, ctrl());
            save_png(&out.join(format!("{wide}-{theme}-open-page.png")), paint(&w, &textures));
            row(&w, "Office floor plan.vsdx").focus();
            w.step();
            key(&mut w, Key::Enter, Modifiers::NONE);
            save_png(&out.join(format!("{wide}-{theme}-gone.png")), paint(&w, &textures));
        }
    }
}
