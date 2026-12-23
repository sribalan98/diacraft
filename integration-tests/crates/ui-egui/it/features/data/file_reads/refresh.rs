//! A refresh the person asks for while its files are read: the Refresh Data box says so and Stop lets go of them, what the person changes meanwhile stays, and the rows come in one undo
//! step. Configure Refresh waits for the file of a new source the same way.

use base64::Engine as _;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::{Key, Modifiers};
use serde_json::{Value, json};

use super::{
    COSTS, Held, MORE, enabled, file, frames, import, replace, rows, told_that_the_drawing_changed, undo_steps, until, until_read, window_on,
};
use crate::edit::text::editing::{key, shape_ids, type_text};
use crate::host::file_host::{Memory, Page};
use crate::support::{Rest, TempDir, Window, fast_window, press, run_command};

fn refresh_state(w: &Window) -> Value {
    w.state().window_state()["refresh"].clone()
}

/// The Progress column of the Refresh Data box.
fn progress(w: &Window) -> Vec<String> {
    let said = refresh_state(w);
    said["dialog"]["sets"].as_array().into_iter().flatten().map(|set| set["progress"].as_str().unwrap_or_default().to_owned()).collect()
}

/// A window on a drawing with the data sets `costs.csv` and `parts.csv`, each of three rows, whose files have a fourth row since, and with the Refresh Data box open.
fn refresh_data(held: &Held, dir: &TempDir) -> (Window, [u32; 2]) {
    let mut s = diacraft_testkit::fixtures::landscape_session();
    let sets = [import(&mut s, dir, "costs.csv"), import(&mut s, dir, "parts.csv")];
    let mut w = window_on(s, held);
    file(dir, "costs.csv", MORE);
    file(dir, "parts.csv", MORE);
    run_command(&mut w, "window.refreshData", json!({}));
    (w, sets)
}

#[test]
fn the_box_says_which_files_are_read_and_every_row_comes_in_one_step() {
    let held = Held::default();
    let dir = TempDir::new("reads-refresh");
    let (mut w, sets) = refresh_data(&held, &dir);
    let steps = undo_steps(&w);
    press(&mut w, "refreshdata.refresh_all");
    held.until_begun(&mut w, 1);
    assert_eq!(progress(&w), ["Reading", "Reading"]);
    assert_eq!(refresh_state(&w)["reading"], json!(sets));
    for (name, live) in [("refreshdata.refresh_all", false), ("refreshdata.stop", true), ("refreshdata.close", true)] {
        assert_eq!(enabled(&w, name), live, "{name}");
    }
    assert_eq!((rows(&w), undo_steps(&w)), (vec![3, 3], steps), "nothing changes until every file is read");
    held.allow_all();
    until_read(&mut w);
    assert_eq!(progress(&w), ["Completed", "Completed"]);
    assert_eq!((rows(&w), undo_steps(&w)), (vec![4, 4], steps + 1));
    assert_eq!(refresh_state(&w)["reading"], json!([]));
    assert!(!enabled(&w, "refreshdata.stop") && enabled(&w, "refreshdata.refresh_all"));
}

#[test]
fn stop_lets_go_of_the_files_and_the_box_says_canceled() {
    let held = Held::default();
    let dir = TempDir::new("reads-stop");
    let (mut w, _) = refresh_data(&held, &dir);
    let steps = undo_steps(&w);
    press(&mut w, "refreshdata.refresh_all");
    held.until_begun(&mut w, 1);
    press(&mut w, "refreshdata.stop");
    assert_eq!(progress(&w), ["Canceled", "Canceled"]);
    held.allow_all();
    until_read(&mut w);
    assert_eq!((rows(&w), undo_steps(&w)), (vec![3, 3], steps), "the answer came to nobody");
    press(&mut w, "refreshdata.refresh_all");
    until_read(&mut w);
    assert_eq!(rows(&w), [4, 4], "the next refresh reads them");
}

/// The window goes on while the files are read: what is drawn and linked meanwhile stays, under the refresh in the undo list.
#[test]
fn what_the_person_does_while_the_files_are_read_stays() {
    let held = Held::default();
    let dir = TempDir::new("reads-edit");
    let (mut w, _) = refresh_data(&held, &dir);
    press(&mut w, "refreshdata.close");
    let steps = undo_steps(&w);
    run_command(&mut w, "window.tab", json!({"tab": "Data"}));
    press(&mut w, "ribbon.Data.RefreshMenu");
    held.until_begun(&mut w, 1);
    w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 4.0})).unwrap();
    frames(&mut w);
    assert_eq!((shape_ids(&w).len(), rows(&w)), (1, vec![3, 3]), "the drawing is the person's while the files are read");
    held.allow_all();
    until_read(&mut w);
    assert_eq!((shape_ids(&w).len(), rows(&w), undo_steps(&w)), (1, vec![4, 4], steps + 2));
    w.state_mut().execute("edit.undo", &json!({})).unwrap();
    w.rest();
    assert_eq!((shape_ids(&w).len(), rows(&w)), (1, vec![3, 3]), "Undo takes back the refresh alone");
}

/// The rows do not come while the person types in a shape: they come when the text is done.
#[test]
fn the_rows_wait_while_a_text_is_edited() {
    let held = Held::default();
    let dir = TempDir::new("reads-text");
    let (mut w, _) = refresh_data(&held, &dir);
    press(&mut w, "refreshdata.close");
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 4.0}));
    let shape = shape_ids(&w)[0];
    run_command(&mut w, "window.tab", json!({"tab": "Data"}));
    press(&mut w, "ribbon.Data.RefreshMenu");
    held.until_begun(&mut w, 1);
    w.state_mut().execute("window.editText", &json!({"id": shape})).unwrap();
    frames(&mut w);
    assert_eq!(w.state().window_state()["editingText"], json!(true));
    held.allow_all();
    until(&mut w, "the file is read", |w| !w.state().importing_data_now());
    frames(&mut w);
    assert_eq!(rows(&w), [3, 3], "the refresh changed the drawing under the text being edited");
    key(&mut w, Key::Escape, Modifiers::NONE);
    until(&mut w, "the rows come", |w| rows(w) == [4, 4]);
}

/// A program's `window.refreshAll` answers with what it did, as ever: it reads the files itself, and the refresh the person's press is reading for gives way to it.
#[test]
fn the_command_reads_its_files_before_it_answers() {
    let held = Held::default();
    let dir = TempDir::new("reads-command");
    let (mut w, _) = refresh_data(&held, &dir);
    press(&mut w, "refreshdata.refresh_all");
    held.until_begun(&mut w, 1);
    let steps = undo_steps(&w);
    let answer = w.state_mut().execute("window.refreshAll", &json!({})).unwrap();
    assert_eq!(answer["changed"], json!(true), "{answer}");
    assert_eq!((rows(&w), undo_steps(&w)), (vec![4, 4], steps + 1));
    held.allow_all();
    until_read(&mut w);
    assert_eq!(undo_steps(&w), steps + 1, "the files of the press before were let go of");
}

/// A data set removed, and one given another file, while their files are read: the rows that were read are not theirs, and the box says why.
#[test]
fn a_data_set_that_was_removed_or_given_another_file_meanwhile_takes_no_rows() {
    let held = Held::default();
    let dir = TempDir::new("reads-changed");
    let (mut w, [costs, parts]) = refresh_data(&held, &dir);
    press(&mut w, "refreshdata.refresh_all");
    held.until_begun(&mut w, 1);
    let other = file(&dir, "other.csv", COSTS);
    w.state_mut().execute("data.set", &json!({"set": costs, "remove": true})).unwrap();
    w.state_mut().execute("data.configure_refresh", &json!({"set": parts, "source": {"kind": "csv", "path": other}})).unwrap();
    let steps = undo_steps(&w);
    held.allow_all();
    until_read(&mut w);
    assert_eq!((rows(&w), undo_steps(&w)), (vec![3], steps), "rows of the file it had before went into the data set");
    assert!(progress(&w).iter().all(|word| word != "Completed"), "{:?}", progress(&w));
}

#[test]
fn a_refresh_whose_drawing_was_replaced_changes_nothing_and_says_so() {
    let held = Held::default();
    let dir = TempDir::new("reads-refresh-replaced");
    let (mut w, _) = refresh_data(&held, &dir);
    press(&mut w, "refreshdata.refresh_all");
    held.until_begun(&mut w, 1);
    // The next drawing has a data set of the same number, whose file is another.
    let next = file(&dir, "next.csv", COSTS);
    replace(&mut w);
    assert!(told_that_the_drawing_changed(&w), "{:?}", w.state().notice());
    w.state_mut().execute("data.import", &json!({"kind": "csv", "path": next, "key": ["ID"]})).unwrap();
    let steps = undo_steps(&w);
    held.allow_all();
    until_read(&mut w);
    assert_eq!((rows(&w), undo_steps(&w)), (vec![3], steps));
}

#[test]
fn a_reader_that_panics_is_said_in_words_and_the_next_refresh_reads() {
    let held = Held::free();
    held.with(|gate| gate.breaks = true);
    let dir = TempDir::new("reads-refresh-panic");
    let (mut w, _) = refresh_data(&held, &dir);
    press(&mut w, "refreshdata.refresh_all");
    until_read(&mut w);
    assert_eq!(progress(&w), ["Unable to connect", "Unable to connect"]);
    assert!(w.state().notice().is_some_and(|words| words.contains("the reader broke")), "{:?}", w.state().notice());
    held.with(|gate| gate.breaks = false);
    press(&mut w, "refreshdata.refresh_all");
    until_read(&mut w);
    assert_eq!((progress(&w), rows(&w)), (vec!["Completed".to_owned(), "Completed".to_owned()], vec![4, 4]));
    assert_eq!(w.state().ui_panics(), 0);
}

/// Configure Refresh with another file: OK waits for it, Cancel lets go of it, and the source changes once it is read.
#[test]
fn ok_of_configure_refresh_waits_for_the_file_of_the_new_source() {
    let held = Held::default();
    let dir = TempDir::new("reads-configure");
    let (mut w, [costs, _]) = refresh_data(&held, &dir);
    let other = file(&dir, "other.csv", COSTS);
    let configure = |w: &Window| refresh_state(w)["configure"].clone();
    let path = |w: &Window| w.state().session().document().unwrap().data_sets.get(costs).unwrap().source().unwrap().path.to_string();
    for cancel in [true, false] {
        held.allow_all();
        run_command(&mut w, "window.configureRefresh", json!({"set": costs}));
        press(&mut w, "configure.change_source");
        press(&mut w, "change_source.ok");
        press(&mut w, "data.selector.file");
        type_text(&mut w, &other);
        press(&mut w, "data.selector.finish");
        until_read(&mut w);
        assert_eq!(configure(&w)["location"], json!(other), "{}", configure(&w));
        let before = held.hold();
        press(&mut w, "configure.ok");
        held.until_begun(&mut w, before + 1);
        assert_eq!(configure(&w)["reading"], json!(true), "{}", configure(&w));
        for (name, live) in [("configure.ok", false), ("configure.every", false), ("configure.cancel", true)] {
            assert_eq!(enabled(&w, name), live, "{name}");
        }
        if cancel {
            press(&mut w, "configure.cancel");
        }
        assert_eq!(configure(&w).is_null(), cancel);
        held.allow_all();
        until_read(&mut w);
        assert!(configure(&w).is_null(), "{}", configure(&w));
        assert_eq!(path(&w) == other, !cancel, "the data set reads {}", path(&w));
    }
}

/// The browser gives a page no thread: the read is made a frame later on the page's own, and the box says that it reads before it does.
#[test]
fn in_the_browser_the_box_says_that_it_reads_and_then_reads() {
    let _memory = Memory::on();
    let page = Page::new();
    let held = Held::free();
    let mut s = diacraft_testkit::fixtures::landscape_session();
    let bytes = base64::engine::general_purpose::STANDARD.encode(COSTS);
    let answer = s.execute("data.import", &json!({"kind": "csv", "path": "costs.csv", "bytes": bytes, "key": ["ID"]})).unwrap();
    let reader = held.clone();
    let app = DiacraftApp::new(s, None).with_inline_pictures(bundled_drawer()).with_file_host(page.clone());
    let mut w = fast_window(app.with_data_reader(move |work| reader.read(work)), [1280.0, 900.0]);
    w.rest();
    run_command(&mut w, "window.refreshData", json!({}));
    press(&mut w, &format!("refreshdata.row.{}", answer["set"]));
    page.will_pick("costs.csv", MORE.as_bytes().to_vec());
    press(&mut w, "refreshdata.refresh");
    let mut said = progress(&w);
    for _ in 0..200 {
        w.step();
        let now = progress(&w);
        if said.last() != now.last() {
            said.extend(now);
        }
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    said.retain(|word| !word.is_empty());
    assert_eq!(said, ["Reading", "Completed"]);
    assert_eq!((rows(&w), held.most_at_once()), (vec![4], 1));
}
