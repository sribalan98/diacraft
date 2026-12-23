//! The list of recent drawings beyond opening a row: the number of rows it keeps (Options › Advanced ›
//! Show this number of Recent Documents). Every profile here is in a memory host: nothing reads or writes the person's settings.

use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_engine::prefs::recent::name_text;
use diacraft_engine::prefs::{Location, Os, Probe, RecentOptions, RecentStore};
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::prefs_host::{LocaleSource, MemoryHost, Profile, WindowPrefs};
use diacraft_ui_egui::recent_menu::{RowAction, Said};
use egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable;
use serde_json::json;

use crate::edit::text::editing::{key, type_text};
use crate::features::format::connector_fill::hit;
use crate::host::system_bin::FolderBin;
use crate::support::{Rest, TempDir, Window, press, run_command, window};

// ---- The row's menu: what each action does to the list ----------------------------------------------------------------------------

const BYTES: &[u8] = b"a drawing on the person's disk";

fn open_text(text: Option<&str>) -> (Arc<MemoryHost>, DiacraftApp, Vec<String>) {
    let host = Arc::new(MemoryHost::default());
    if let Some(text) = text {
        host.set_config(text);
    }
    let (profile, report) = Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None));
    (host, DiacraftApp::new(Session::new(), None).with_prefs(profile), report.notes)
}

fn count(w: &Window) -> u64 {
    w.state().window_state()["recentNumber"].as_u64().unwrap()
}

/// The number is 50 at first, takes 0 to 50 through `window.recentNumber`, refuses anything else in words, and is kept with the person's settings.
#[test]
fn the_number_of_recent_drawings_is_a_setting_from_0_to_50() {
    let (host, app, _) = open_text(None);
    let mut w = window(app, [900.0, 600.0]);
    w.step();
    assert_eq!(count(&w), 50, "50 at first");
    run_command(&mut w, "window.recentNumber", json!({"count": 3}));
    assert_eq!(count(&w), 3);
    w.step();
    let text = host.config_text().unwrap();
    assert!(text.contains("recent_count = 3"), "kept with the settings: {text}");
    for refused in [json!({"count": 51}), json!({"count": -1}), json!({"count": "3"}), json!({"count": 2.5}), json!({})] {
        let said = w.state_mut().execute("window.recentNumber", &refused).unwrap_err().to_string();
        assert!(said.contains("whole number from 0 to 50"), "{refused}: {said}");
        assert_eq!(count(&w), 3, "{refused} changed nothing");
    }
    run_command(&mut w, "window.recentNumber", json!({"count": 0}));
    assert_eq!(count(&w), 0, "0 is a number the setting takes");
}

/// A window with no settings (`DIACRAFT_NO_PREFS`, a test) keeps the number for its run.
#[test]
fn a_window_with_no_settings_keeps_the_number_for_its_run() {
    let mut w = window(DiacraftApp::new(Session::new(), None), [900.0, 600.0]);
    w.step();
    assert_eq!(count(&w), 50);
    run_command(&mut w, "window.recentNumber", json!({"count": 7}));
    assert_eq!(count(&w), 7);
}

/// A file that says more than the list keeps is read as 50, and the person is told once.
#[test]
fn a_number_past_50_in_the_file_is_50() {
    let (_, app, notes) = open_text(Some("[interface]\nrecent_count = 900\n"));
    let mut w = window(app, [900.0, 600.0]);
    w.step();
    assert_eq!(count(&w), 50);
    assert!(notes.iter().any(|n| n.contains("interface.recent_count") && n.contains("it is 50 now")), "{notes:?}");
}

/// Options › Advanced: the box shows the number, Less and More step it within 0 to 50, a number out of range is refused in words with the dialog kept open, and OK
/// sends the number; Cancel sends nothing.
#[test]
fn the_options_box_sets_the_number_and_refuses_what_is_out_of_range() {
    let (_, app, _) = open_text(None);
    let mut w = window(app, [1400.0, 900.0]);
    w.rest();
    run_command(&mut w, "window.options", json!({"tab": "Advanced"}));
    assert!(w.state().element("options.recentCount").is_some_and(|e| e.enabled), "the box is drawn");
    assert_eq!(w.state().options_dialog_recent_text().as_deref(), Some("50"));
    assert!(!w.state().element("options.recentCount.more").unwrap().enabled, "More stops at 50");
    let type_in = |w: &mut Window, text: &str| {
        hit(w, "options.recentCount");
        key(w, Key::A, Modifiers::COMMAND);
        type_text(w, text);
    };
    for refused in ["-3", "ten", "1.5"] {
        type_in(&mut w, refused);
        press(&mut w, "options.ok");
        assert_eq!(w.state().options_dialog_tab(), Some("Advanced"), "{refused:?}: the dialog stays open");
        assert_eq!(w.state().options_dialog_error(), Some("Type a whole number from 0 to 50."), "{refused:?}");
        assert_eq!(count(&w), 50, "{refused:?} changed nothing");
    }
    type_in(&mut w, "1");
    press(&mut w, "options.recentCount.less");
    assert_eq!(w.state().options_dialog_recent_text().as_deref(), Some("0"));
    assert!(!w.state().element("options.recentCount.less").unwrap().enabled, "Less stops at 0");
    press(&mut w, "options.recentCount.more");
    press(&mut w, "options.recentCount.more");
    assert_eq!(w.state().options_dialog_recent_text().as_deref(), Some("2"));
    press(&mut w, "options.ok");
    assert!(w.state().options_dialog_tab().is_none(), "OK closed the dialog");
    assert_eq!(count(&w), 2);
    // Cancel sends nothing.
    run_command(&mut w, "window.options", json!({"tab": "Advanced"}));
    assert_eq!(w.state().options_dialog_recent_text().as_deref(), Some("2"));
    type_in(&mut w, "9");
    press(&mut w, "options.cancel");
    assert_eq!(count(&w), 2);
    assert_eq!(w.state().ui_panics(), 0);
}

// ---- Open a copy -----------------------------------------------------------------------------------------------------------------

/// Open a copy reads the file into a new drawing that has no file, named "Copy of {name}", clean; the file is only read, and Save then asks for a name.
#[test]
fn open_a_copy_makes_a_new_drawing_named_after_the_file() {
    let dir = TempDir::new("open-copy");
    let path = crate::files::fixture::write(dir.path(), "plan.vsdx", &crate::files::fixture::labelled_vsdx());
    let bytes = std::fs::read(&path).unwrap();
    let mut w = window(DiacraftApp::new(Session::new(), None), [1000.0, 700.0]);
    w.rest();
    let ctx = w.ctx.clone();
    w.state_mut().open_copy(&ctx, &path).unwrap();
    w.rest();
    assert_eq!(w.state().window_title(), "Copy of plan.vsdx - DiaCraft");
    assert!(w.state().session().document().is_some());
    assert!(w.state().session().path().is_none(), "the copy has no file");
    assert!(!w.state().is_dirty());
    assert_eq!(std::fs::read(&path).unwrap(), bytes, "the file is only read");
    // Another drawing takes the name away.
    run_command(&mut w, "file.new", json!({}));
    assert!(w.state().window_title().starts_with("Drawing"), "{}", w.state().window_title());
}

/// A copy of the very file the window holds with changes that are not saved is refused in words, and the drawing stays as it is; with no changes, the copy replaces it.
#[test]
fn a_copy_of_the_drawing_on_view_with_unsaved_changes_is_refused() {
    let dir = TempDir::new("open-copy-own");
    let (mut w, own) = crate::edit::text::text_edit::labelled_window(&dir, |app| app);
    let ctx = w.ctx.clone();
    let page = w.state().session().document().unwrap().pages.iter().next().unwrap().id;
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": page, "x": 2.0, "y": 2.0}));
    assert!(w.state().is_dirty());
    let said = w.state_mut().open_copy(&ctx, &own).unwrap_err();
    assert!(said.starts_with("A copy of labelled.vsdx was not opened: ") && said.contains("not saved"), "{said}");
    w.rest();
    assert_eq!(w.state().session().path(), Some(own.as_path()), "the drawing stays");
    run_command(&mut w, "edit.undo", json!({}));
    assert!(!w.state().is_dirty());
    w.state_mut().open_copy(&ctx, &own).unwrap();
    w.rest();
    assert_eq!(w.state().window_title(), "Copy of labelled.vsdx - DiaCraft");
    assert!(w.state().session().path().is_none());
}

/// Files named `names` in `dir`, each with [`BYTES`], recorded in a list in memory in that order (the last the newest).
fn listed(dir: &TempDir, names: &[&str]) -> RecentStore {
    let mut store = RecentStore::in_memory();
    for name in names {
        let path = dir.file(name);
        std::fs::write(&path, BYTES).unwrap();
        store.add(&path).unwrap();
    }
    store
}

/// A list kept in `recent.toml` in `dir`, as `DIACRAFT_CONFIG_DIR` puts it; nothing of the process's environment is read.
fn on_disk(dir: &std::path::Path) -> RecentStore {
    let probe = Probe { env: Box::new(|_: &str| -> Option<std::ffi::OsString> { None }), exe_dir: None, platform_config_dir: None };
    RecentStore::open(RecentOptions::new(Location::Dir(dir.to_owned())).probe(probe).os(Os::this())).0
}

fn recent_names(w: &Window) -> Vec<String> {
    w.state().recent().recent().map(|e| name_text(&e.path)).collect()
}

fn favorite_names(w: &Window) -> Vec<String> {
    w.state().recent().favorites().map(|e| name_text(&e.path)).collect()
}

/// The recent rows' names in name order: for a test that does not look at the order (a favourite's mark may move its row).
fn recent_set(w: &Window) -> Vec<String> {
    let mut names = recent_names(w);
    names.sort();
    names
}

fn listed_window(store: RecentStore, build: impl FnOnce(DiacraftApp) -> DiacraftApp) -> Window {
    let mut w = window(build(DiacraftApp::new(Session::new(), None).with_recent(store)), [1100.0, 760.0]);
    w.rest();
    w
}

fn act(w: &mut Window, path: &std::path::Path, action: RowAction) {
    let ctx = w.ctx.clone();
    w.state_mut().run_row_action(&ctx, path.to_str().unwrap(), action);
    w.rest();
}

/// Favourites added as c, a, b are listed a, b, c, on Home's Favorites tab and above the Open view's recent rows.
#[test]
fn favourites_are_listed_by_name_in_both_views() {
    let dir = TempDir::new("menu-v4-order");
    let mut w = listed_window(listed(&dir, &["a.vsdx", "b.vsdx", "c.vsdx"]), |app| app);
    for name in ["c.vsdx", "a.vsdx", "b.vsdx"] {
        act(&mut w, &dir.file(name), RowAction::AddFavorite);
    }
    assert_eq!(favorite_names(&w), ["a.vsdx", "b.vsdx", "c.vsdx"]);
    file_view(&mut w, "Home");
    press(&mut w, "home.recent.tab.Favorites");
    w.rest();
    let top =
        |w: &Window, prefix: &str| -> Vec<f32> { (0..3).map(|n| w.state().element(&format!("{prefix}.row.{n}")).unwrap().rect.top()).collect() };
    let home = top(&w, "home.favorites");
    assert!(home.windows(2).all(|p| p[0] < p[1]), "{home:?}");
    // The rows are drawn from the store's favourites, in its order: the first row is a.vsdx's (its accessible name starts with the name).
    let first = w.state().element("home.favorites.row.0").unwrap().rect;
    let named = w.query_all_by_label_contains("a.vsdx").any(|node| (node.rect().min.y - first.top()).abs() < 1.0);
    assert!(named, "a.vsdx is the first row");
    run_command(&mut w, "window.openView", json!({}));
    let open = top(&w, "open.favorites");
    assert!(open.windows(2).all(|p| p[0] < p[1]), "{open:?}");
}

/// Add to Favorites puts the drawing under Favorites and keeps it under Recent, and its menu then offers Remove from Favorites; Remove from list takes it off both,
/// and the file stays on the disk with its bytes.
#[test]
fn favorites_and_remove_from_list_change_the_list_and_never_the_file() {
    let dir = TempDir::new("menu-v4");
    let mut w = listed_window(listed(&dir, &["a.vsdx", "b.vsdx"]), |app| app);
    let a = dir.file("a.vsdx");
    act(&mut w, &a, RowAction::AddFavorite);
    assert_eq!(favorite_names(&w), ["a.vsdx"]);
    assert_eq!(recent_set(&w), ["a.vsdx", "b.vsdx"], "still under Recent");
    assert_eq!(w.state().recent_said(), Some(&Said::Done("a.vsdx was added to Favorites.".to_owned())));
    assert!(w.state().recent().list().find(a.to_str().unwrap()).unwrap().favorite, "the menu offers Remove from Favorites now");
    act(&mut w, &a, RowAction::Remove);
    assert!(favorite_names(&w).is_empty());
    assert_eq!(recent_names(&w), ["b.vsdx"]);
    assert_eq!(std::fs::read(&a).unwrap(), BYTES, "the file is on the disk, unchanged");
}

/// Clear non-favorite items asks first; Cancel, Escape and Enter (Cancel has the keyboard) keep all three rows; Clear keeps the favourite under Recent and Favorites
/// only; the three files stay.
#[test]
fn clear_asks_then_keeps_only_the_favourites() {
    let dir = TempDir::new("menu-v5");
    let mut w = listed_window(listed(&dir, &["a.vsdx", "b.vsdx", "c.vsdx"]), |app| app);
    act(&mut w, &dir.file("b.vsdx"), RowAction::AddFavorite);
    act(&mut w, &dir.file("a.vsdx"), RowAction::Clear);
    assert!(w.state().clear_question_open(), "the question");
    assert!(w.query_by_label("Clear the recent drawings that are not favourites?").is_some());
    press(&mut w, "recent.clear.cancel");
    w.rest();
    assert!(!w.state().clear_question_open());
    assert_eq!(recent_set(&w), ["a.vsdx", "b.vsdx", "c.vsdx"], "Cancel keeps all three");
    for (k, m) in [(Key::Escape, Modifiers::NONE), (Key::Enter, Modifiers::NONE)] {
        act(&mut w, &dir.file("a.vsdx"), RowAction::Clear);
        key(&mut w, k, m);
        assert!(!w.state().clear_question_open(), "{k:?}");
        assert_eq!(recent_names(&w).len(), 3, "{k:?} keeps all three");
    }
    act(&mut w, &dir.file("a.vsdx"), RowAction::Clear);
    press(&mut w, "recent.clear.clear");
    w.rest();
    assert_eq!(recent_names(&w), ["b.vsdx"]);
    assert_eq!(favorite_names(&w), ["b.vsdx"]);
    for name in ["a.vsdx", "b.vsdx", "c.vsdx"] {
        assert_eq!(std::fs::read(dir.file(name)).unwrap(), BYTES, "{name} stays on the disk");
    }
    assert_eq!(
        w.state().recent_said().map(Said::words),
        Some("2 recent drawings were cleared from the list. The files were not deleted, and the favourites stay.")
    );
}

/// With the list: Delete file on a favourite's row moves the file to the bin and takes the row off Recent and Favorites; a bin that refuses keeps the file and the row.
#[test]
fn delete_file_takes_the_row_off_both_lists_and_a_refusal_keeps_it() {
    let dir = TempDir::new("menu-v13");
    let bin = FolderBin::new(dir.file("bin"));
    let mut w = listed_window(listed(&dir, &["a.vsdx", "b.vsdx"]), |app| app.with_system_bin(bin.clone()));
    let a = dir.file("a.vsdx");
    act(&mut w, &a, RowAction::AddFavorite);
    act(&mut w, &a, RowAction::Delete);
    assert!(w.state().bin_question_open());
    assert_eq!(w.state().bin_question_file(), Some(a.as_path()));
    press(&mut w, "bin.cancel");
    w.rest();
    assert_eq!(recent_set(&w), ["a.vsdx", "b.vsdx"], "Cancel: the row is as it was");
    assert_eq!(std::fs::read(&a).unwrap(), BYTES);
    act(&mut w, &a, RowAction::Delete);
    press(&mut w, "bin.move");
    w.rest();
    assert!(!a.exists());
    assert_eq!(std::fs::read(bin.holds("a.vsdx")).unwrap(), BYTES);
    assert_eq!(recent_names(&w), ["b.vsdx"], "gone from Recent");
    assert!(favorite_names(&w).is_empty(), "and from Favorites");
    // A bin that refuses: the file and the row stay.
    let refusing = FolderBin::refusing(dir.file("bin2"), "the drive has no bin");
    let b = dir.file("b.vsdx");
    let mut w = listed_window(listed(&dir, &["b.vsdx"]), |app| app.with_system_bin(refusing.clone()));
    act(&mut w, &b, RowAction::Delete);
    press(&mut w, "bin.move");
    w.rest();
    assert_eq!(std::fs::read(&b).unwrap(), BYTES);
    assert_eq!(recent_names(&w), ["b.vsdx"], "the row is kept");
    assert_eq!(w.state().bin_outcome().map(|o| o.words().to_owned()).as_deref(), Some("b.vsdx was not deleted: the drive has no bin."));
}

/// With the list, a bin that cannot take the file: Cancel at the second question keeps the file and its rows; Delete permanently takes the file and the row off
/// Recent and Favorites.
#[test]
fn a_permanent_delete_takes_the_row_off_both_lists_and_cancel_keeps_it() {
    let dir = TempDir::new("menu-v13-permanent");
    let bin = FolderBin::without_bin(dir.file("bin"), "no Recycle Bin was found on drive E:", None);
    let mut w = listed_window(listed(&dir, &["a.vsdx", "b.vsdx"]), |app| app.with_system_bin(bin.clone()));
    let a = dir.file("a.vsdx");
    act(&mut w, &a, RowAction::AddFavorite);
    act(&mut w, &a, RowAction::Delete);
    press(&mut w, "bin.move");
    w.rest();
    assert!(w.state().bin_warning_open());
    press(&mut w, "bin.keep");
    w.rest();
    assert_eq!(recent_set(&w), ["a.vsdx", "b.vsdx"], "Cancel: the row is as it was");
    assert_eq!(std::fs::read(&a).unwrap(), BYTES);
    act(&mut w, &a, RowAction::Delete);
    press(&mut w, "bin.move");
    w.rest();
    press(&mut w, "bin.delete");
    w.rest();
    assert!(!a.exists());
    assert_eq!(recent_names(&w), ["b.vsdx"], "gone from Recent");
    assert!(favorite_names(&w).is_empty(), "and from Favorites");
}

/// A file that left its folder and is not shown by the bin is off Recent and Favorites too: it is not where its row says.
#[test]
fn a_file_the_bin_does_not_show_leaves_both_lists() {
    let dir = TempDir::new("menu-v19");
    let bin = FolderBin::losing(dir.file("bin"), dir.file("copies"), None);
    let mut w = listed_window(listed(&dir, &["a.vsdx", "b.vsdx"]), |app| app.with_system_bin(bin.clone()));
    let a = dir.file("a.vsdx");
    act(&mut w, &a, RowAction::AddFavorite);
    act(&mut w, &a, RowAction::Delete);
    press(&mut w, "bin.move");
    w.rest();
    assert!(w.state().bin_copy_question_open());
    assert_eq!(recent_names(&w), ["b.vsdx"]);
    assert!(favorite_names(&w).is_empty());
}

/// Twelve drawings and the number at 50 show ten rows on Home and twelve on the Open view, in the same order; 3 shows three in each; 0
/// shows none in either, keeps Home's More drawings link and the favourites, and leaves `recent.toml` as it was; 50 again shows the same rows in the same order. 999 typed in
/// the box gives 9, and 51 gives 5.
#[test]
fn the_number_sets_the_rows_shown_and_never_the_list() {
    let dir = TempDir::new("menu-v3");
    let state = dir.file("state");
    std::fs::create_dir_all(&state).unwrap();
    let mut store = on_disk(&state);
    let names: Vec<String> = (1..=12).map(|n| format!("d{n:02}.vsdx")).collect();
    for name in &names {
        let path = dir.file(name);
        std::fs::write(&path, BYTES).unwrap();
        store.add(&path).unwrap();
    }
    let mut w = listed_window(store, |app| app);
    act(&mut w, &dir.file("d01.vsdx"), RowAction::AddFavorite);
    w.state_mut().recent_mut().flush().unwrap();
    let file = || std::fs::read(state.join("recent.toml")).unwrap();
    let before = file();
    let at_fifty = recent_names(&w);
    assert_eq!(home_rows(&mut w), 10, "Home shows ten");
    run_command(&mut w, "window.openView", json!({}));
    assert_eq!(crate::support::elements_named(&w, "open.recent.row.").len(), 12, "the Open view shows all twelve");
    run_command(&mut w, "window.recentNumber", json!({"count": 3}));
    assert_eq!(home_rows(&mut w), 3);
    run_command(&mut w, "window.openView", json!({}));
    assert_eq!(crate::support::elements_named(&w, "open.recent.row.").len(), 3);
    run_command(&mut w, "window.recentNumber", json!({"count": 0}));
    assert_eq!(home_rows(&mut w), 0, "no row on Home");
    assert!(w.state().element("home.recent.more").is_some(), "More drawings stays");
    assert!(w.query_by_label("The list of recent drawings is turned off in Options.").is_some(), "Home says why");
    run_command(&mut w, "window.openView", json!({}));
    assert!(crate::support::elements_named(&w, "open.recent.row.").is_empty(), "no row on the Open view");
    assert_eq!(favorite_names(&w), ["d01.vsdx"], "the favourite stays");
    assert!(w.state().element("open.favorites.row.0").is_some(), "and shows under Favorites");
    w.state_mut().recent_mut().flush().unwrap();
    assert_eq!(file(), before, "recent.toml is as it was");
    run_command(&mut w, "window.recentNumber", json!({"count": 50}));
    assert_eq!(recent_names(&w), at_fifty, "the same rows in the same order");
    assert_eq!(home_rows(&mut w), 10);
    run_command(&mut w, "window.openView", json!({}));
    assert_eq!(crate::support::elements_named(&w, "open.recent.row.").len(), 12);
    // The box's digit rule.
    for (typed, kept) in [("999", 9), ("51", 5)] {
        run_command(&mut w, "window.options", json!({"tab": "Advanced"}));
        hit(&mut w, "options.recentCount");
        key(&mut w, Key::A, Modifiers::COMMAND);
        type_text(&mut w, typed);
        press(&mut w, "options.ok");
        assert_eq!(count(&w), kept, "{typed}");
    }
    run_command(&mut w, "window.openView", json!({}));
    assert_eq!(crate::support::elements_named(&w, "open.recent.row.").len(), 5);
}

/// How many recent rows Home shows.
fn home_rows(w: &mut Window) -> usize {
    file_view(w, "Home");
    crate::support::elements_named(w, "home.recent.row.").len()
}

/// The number the settings hold shows from the window's first frame, and the list keeps what it does not show.
#[test]
fn the_number_in_the_settings_shows_and_the_list_keeps_the_rest() {
    let dir = TempDir::new("menu-follow");
    let (_, app, _) = open_text(Some("[interface]\nrecent_count = 2\n"));
    let mut w = window(app.with_recent(listed(&dir, &["a.vsdx", "b.vsdx", "c.vsdx"])), [1100.0, 760.0]);
    w.rest();
    run_command(&mut w, "window.openView", json!({}));
    assert_eq!(crate::support::elements_named(&w, "open.recent.row.").len(), 2);
    assert_eq!(recent_names(&w).len(), 3, "the list keeps all three");
}

/// Copy path to clipboard hands the path to the clipboard as text, and says so.
#[test]
fn copy_path_puts_the_path_on_the_clipboard() {
    let dir = TempDir::new("menu-copy");
    let mut w = listed_window(listed(&dir, &["a.vsdx"]), |app| app);
    let a = dir.file("a.vsdx");
    let ctx = w.ctx.clone();
    w.state_mut().run_row_action(&ctx, a.to_str().unwrap(), RowAction::CopyPath);
    w.step();
    let copied = w.output().platform_output.commands.iter().any(|c| matches!(c, egui::OutputCommand::CopyText(t) if t == a.to_str().unwrap()));
    assert!(copied, "{:?}", w.output().platform_output.commands);
    assert_eq!(w.state().recent_said().map(Said::words), Some("The path of a.vsdx is on the clipboard."));
}

/// A window that keeps no list (the browser, `DIACRAFT_NO_PREFS`) refuses the list's actions in words.
#[test]
fn a_window_that_keeps_no_list_refuses_its_actions() {
    let mut w = window(DiacraftApp::new(Session::new(), None), [900.0, 600.0]);
    w.rest();
    let ctx = w.ctx.clone();
    w.state_mut().run_row_action(&ctx, "/d/a.vsdx", RowAction::AddFavorite);
    assert!(matches!(w.state().recent_said(), Some(Said::Refused(_))));
    assert!(w.state().recent_search_rows("").is_empty());
}

/// The window's side: the search's rows are the list's, newest first.
#[test]
fn the_search_rows_come_from_the_windows_list() {
    let dir = TempDir::new("menu-search");
    let w = listed_window(listed(&dir, &["plan.vsdx", "notes.odg", "plan b.vsdx"]), |app| app);
    let rows: Vec<String> = w.state().recent_search_rows("plan").iter().map(|p| name_text(p)).collect();
    assert_eq!(rows, ["plan b.vsdx", "plan.vsdx"]);
}

/// The control channel's `file.open` takes `as_copy`: the copy is read on the thread and answered when it ends, and anything but true or false is refused.
#[test]
fn the_control_channels_open_takes_as_copy() {
    let dir = TempDir::new("open-copy-control");
    let path = crate::files::fixture::write(dir.path(), "plan.vsdx", &crate::files::fixture::labelled_vsdx());
    let (mut w, tx) = crate::support::controlled();
    let answer =
        crate::support::send(&tx, "engine.execute", json!({"command": "file.open", "params": {"path": path.to_str().unwrap(), "as_copy": true}}));
    let start = std::time::Instant::now();
    let reply = loop {
        w.step();
        if let Ok(reply) = answer.try_recv() {
            break reply;
        }
        assert!(start.elapsed() < std::time::Duration::from_secs(30), "not answered");
        std::thread::sleep(std::time::Duration::from_millis(2));
    };
    assert_eq!(reply.unwrap()["file"]["as_copy"], true);
    w.rest();
    assert_eq!(w.state().window_title(), "Copy of plan.vsdx - DiaCraft");
    assert!(w.state().session().path().is_none());
    let refused = crate::support::call(
        &mut w,
        &tx,
        "engine.execute",
        json!({"command": "file.open", "params": {"path": path.to_str().unwrap(), "as_copy": "yes"}}),
    );
    assert!(refused.unwrap_err().contains("`as_copy` must be true or false"));
}

// ---- The menu on the rows (the list draws them) ----------------------------------------------------------------------

/// A click with the secondary button at the middle of the element `name`.
fn right_click(w: &mut Window, name: &str) {
    let pos = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    for _ in 0..3 {
        crate::support::move_to(w, pos);
    }
    for pressed in [true, false] {
        crate::support::input(w, egui::Event::PointerButton { pos, button: egui::PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
    }
    w.step();
    w.step();
}

/// The menu's rows on the screen, top to bottom.
fn menu_rows(w: &Window) -> Vec<String> {
    let mut rows: Vec<(String, f32)> = crate::support::elements_named(w, "recent.menu.")
        .into_iter()
        .map(|(name, rect, _)| (name.trim_start_matches("recent.menu.").to_owned(), rect.top()))
        .collect();
    rows.sort_by(|a, b| a.1.total_cmp(&b.1));
    rows.into_iter().map(|(name, _)| name).collect()
}

fn file_view(w: &mut Window, page: &str) {
    w.state_mut().execute("window.backstage", &json!({"page": page})).unwrap();
    w.rest();
}

/// On Home's rows: a right click opens the menu with the rows in the ruling's order; Add to Favorites puts the drawing under Home's Favorites tab, whose row's menu
/// then has Remove from Favorites, which empties the tab again.
#[test]
fn a_right_click_on_a_homes_row_opens_the_menu_and_favorites_show_on_their_tab() {
    let dir = TempDir::new("menu-rows");
    let bin = FolderBin::new(dir.file("bin"));
    let mut w = listed_window(listed(&dir, &["a.vsdx", "b.vsdx"]), |app| app.with_system_bin(bin.clone()));
    file_view(&mut w, "Home");
    right_click(&mut w, "home.recent.row.1");
    assert_eq!(menu_rows(&w), ["open", "openCopy", "copyPath", "addFavorite", "remove", "clear", "delete"]);
    assert!(w.query_by_label("Copy path to clipboard").is_some());
    press(&mut w, "recent.menu.addFavorite");
    w.rest();
    assert!(menu_rows(&w).is_empty(), "a choice closes the menu");
    assert_eq!(favorite_names(&w), ["a.vsdx"]);
    assert!(w.query_by_label("a.vsdx was added to Favorites.").is_some(), "the File view says what was done");
    press(&mut w, "home.recent.tab.Favorites");
    w.rest();
    assert!(w.state().element("home.favorites.row.0").is_some());
    assert!(w.state().element("home.favorites.row.1").is_none());
    right_click(&mut w, "home.favorites.row.0");
    let rows = menu_rows(&w);
    assert!(rows.contains(&"removeFavorite".to_owned()) && !rows.contains(&"addFavorite".to_owned()), "{rows:?}");
    press(&mut w, "recent.menu.removeFavorite");
    w.rest();
    assert!(favorite_names(&w).is_empty());
    assert!(w.state().element("home.favorites.empty").is_some(), "the tab says it is empty");
    assert_eq!(recent_set(&w), ["a.vsdx", "b.vsdx"], "both stay recent");
    assert_eq!(w.state().ui_panics(), 0);
}

/// DiaCraft until RQ4 answers: Shift+F10 on the row that has the keyboard opens its menu under it, on the Open page's Drawings tab; Escape closes it.
#[test]
fn shift_f10_opens_the_menu_of_the_row_that_has_the_keyboard() {
    let dir = TempDir::new("menu-keys");
    let mut w = listed_window(listed(&dir, &["a.vsdx", "b.vsdx"]), |app| app);
    run_command(&mut w, "window.openView", json!({}));
    assert!(menu_rows(&w).is_empty());
    key(&mut w, Key::F10, Modifiers::SHIFT);
    let rows = menu_rows(&w);
    assert_eq!(rows.first().map(String::as_str), Some("open"), "{rows:?}");
    let row = w.state().element("open.recent.row.0").unwrap().rect;
    let first = w.state().element("recent.menu.open").unwrap().rect;
    assert!(first.top() >= row.bottom() - 1.0, "under the row: {first:?} {row:?}");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(menu_rows(&w).is_empty(), "Escape closes it");
    assert_eq!(w.state().options_dialog_tab(), None);
}

/// Through the rows: Clear non-favorite items on a row's menu asks, and Clear keeps the favourite on the Open page's Favorites tab.
#[test]
fn clear_from_a_rows_menu_keeps_the_favourites_on_their_tab() {
    let dir = TempDir::new("menu-clear-rows");
    let mut w = listed_window(listed(&dir, &["a.vsdx", "b.vsdx", "c.vsdx"]), |app| app);
    act(&mut w, &dir.file("b.vsdx"), RowAction::AddFavorite);
    run_command(&mut w, "window.openView", json!({}));
    right_click(&mut w, "open.recent.row.0");
    press(&mut w, "recent.menu.clear");
    w.rest();
    assert!(w.state().clear_question_open());
    press(&mut w, "recent.clear.clear");
    w.rest();
    assert_eq!(recent_names(&w), ["b.vsdx"]);
    assert!(w.state().element("open.recent.row.1").is_none());
    assert!(w.state().element("open.favorites.row.0").is_some(), "the favourite under its heading");
    // With every row a favourite, Clear is quiet.
    right_click(&mut w, "open.favorites.row.0");
    assert!(!w.state().element("recent.menu.clear").unwrap().enabled, "nothing to clear");
}

/// Through the rows: Delete file on a row's menu asks, moves the file to the bin and takes the row away; in a window with no bin the row is quiet.
#[test]
fn delete_file_from_a_rows_menu() {
    let dir = TempDir::new("menu-delete-rows");
    let bin = FolderBin::new(dir.file("bin"));
    let mut w = listed_window(listed(&dir, &["a.vsdx", "b.vsdx"]), |app| app.with_system_bin(bin.clone()));
    file_view(&mut w, "Home");
    right_click(&mut w, "home.recent.row.1");
    press(&mut w, "recent.menu.delete");
    w.rest();
    assert_eq!(w.state().bin_question_file(), Some(dir.file("a.vsdx").as_path()));
    press(&mut w, "bin.move");
    w.rest();
    assert!(!dir.file("a.vsdx").exists());
    assert_eq!(recent_names(&w), ["b.vsdx"]);
    assert!(w.query_by_label("a.vsdx was moved to the Test Bin.").is_some());
    let mut w = listed_window(listed(&dir, &["b.vsdx"]), |app| app);
    file_view(&mut w, "Home");
    right_click(&mut w, "home.recent.row.0");
    assert!(!w.state().element("recent.menu.delete").unwrap().enabled, "no bin: quiet");
}

/// The window on `labelled.vsdx` with a rectangle dropped that is not saved, and the rectangle's master open in front of the drawing.
fn behind_a_master(dir: &TempDir, build: impl FnOnce(DiacraftApp) -> DiacraftApp) -> (Window, std::path::PathBuf) {
    let (mut w, own) = crate::edit::text::text_edit::labelled_window(dir, build);
    let page = w.state().session().document().unwrap().pages.iter().next().unwrap().id;
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": page, "x": 2.0, "y": 2.0}));
    let master = w.state().session().document().and_then(|doc| doc.masters.iter().next_back().map(|m| m.id)).expect("a master");
    run_command(&mut w, "master.edit", json!({"master": master}));
    assert!(w.state().session().drawing_is_dirty() && w.state().session().drawing_path() == Some(own.as_path()));
    (w, own)
}

/// The drawing the window holds is not deleted under it, and with one of its masters open in front of it the window holds it still.
#[test]
fn delete_file_refuses_the_drawing_behind_a_master_window() {
    let dir = TempDir::new("menu-delete-master");
    let bin = FolderBin::new(dir.file("bin"));
    let (mut w, own) = behind_a_master(&dir, |app| app.with_system_bin(bin.clone()));
    act(&mut w, &own, RowAction::Delete);
    if w.state().bin_question_open() {
        press(&mut w, "bin.move");
        w.rest();
    }
    assert!(own.exists(), "the file of the drawing that is being edited went to the bin");
}

/// With a master open in front of it the drawing is still the file the window holds, and a copy of it is refused while it has changes that are not saved.
#[test]
fn a_copy_of_the_changed_drawing_behind_a_master_window_is_refused() {
    let dir = TempDir::new("open-copy-master");
    let (mut w, own) = behind_a_master(&dir, |app| app);
    let ctx = w.ctx.clone();
    let said = w.state_mut().open_copy(&ctx, &own);
    assert!(said.is_err_and(|words| words.contains("not saved")), "a copy of the changed drawing was not refused");
}

/// The row of the drawing this window holds closes the File view and shows the drawing as it is, with one of its masters open in front of it too: no question and no reading.
#[test]
fn the_row_of_the_drawing_behind_a_master_window_only_closes_the_file_view() {
    let dir = TempDir::new("menu-open-master");
    let (mut w, own) = behind_a_master(&dir, |app| app);
    run_command(&mut w, "window.openView", json!({}));
    w.rest();
    act(&mut w, &own, RowAction::Open);
    assert!(!w.state().prompt_open(), "the drawing on view was asked about");
    assert!(w.state().window_state()["backstage"].is_null(), "the File view stays open");
}
