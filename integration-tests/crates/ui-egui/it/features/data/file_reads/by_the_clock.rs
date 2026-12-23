//! The refresh by the clock while its files are read: one file after another, one undo step for each data set, and never over the person's own work.

use std::sync::Arc;
use std::time::Duration;

use serde_json::json;

use super::{COSTS, Held, MORE, file, frames, import, replace, rows, told_that_the_drawing_changed, undo_steps, until, until_read};
use crate::support::{Rest, TempDir, Window, press};

/// A window on a drawing with the data sets `costs.csv` and `parts.csv` of three rows, both to be read again each minute and last read long ago, whose files have a fourth row since. The
/// clock begins with them in the first frames.
fn due(held: &Held, dir: &TempDir) -> (Window, [u32; 2]) {
    let mut s = diacraft_testkit::fixtures::landscape_session();
    let sets = [import(&mut s, dir, "costs.csv"), import(&mut s, dir, "parts.csv")];
    for set in sets {
        s.execute("data.configure_refresh", &json!({"set": set, "interval": 1})).unwrap();
        s.edit("test: a data set last read long ago", |doc| {
            Arc::make_mut(&mut doc.data_sets).get_mut(set).unwrap().settings_mut().time_refreshed = Some(Arc::from("2020-01-01T00:00:00"));
            Ok(())
        })
        .unwrap();
    }
    file(dir, "costs.csv", MORE);
    file(dir, "parts.csv", MORE);
    let reader = held.clone();
    let app = diacraft_ui_egui::DiacraftApp::new(s, None)
        .with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer())
        .with_data_reader(move |work| reader.read(work));
    (crate::support::fast_window(app, [1280.0, 900.0]), sets)
}

/// The data set whose file the read `n`, counted from 1, is for.
fn set_of(held: &Held, n: usize) -> serde_json::Value {
    held.params(n)["sets"].clone()
}

#[test]
fn the_files_are_read_one_after_another_each_in_an_undo_step_of_its_own() {
    let held = Held::default();
    let dir = TempDir::new("reads-clock");
    let (mut w, sets) = due(&held, &dir);
    held.until_begun(&mut w, 1);
    let steps = undo_steps(&w);
    assert_eq!((rows(&w), set_of(&held, 1)), (vec![3, 3], json!([sets[0]])), "the second file waits for the first");
    assert_eq!(w.state().window_state()["refresh"]["reading"], json!([sets[0]]));
    held.allow(1);
    held.until_begun(&mut w, 2);
    assert_eq!((rows(&w), undo_steps(&w), set_of(&held, 2)), (vec![4, 3], steps + 1, json!([sets[1]])));
    held.allow_all();
    until(&mut w, "the second set is refreshed", |w| rows(w) == [4, 4]);
    frames(&mut w);
    assert_eq!((undo_steps(&w), held.begun().len(), held.most_at_once()), (steps + 2, 2, 1));
}

/// A dialog that opens while a file is read may name a row the refresh changes: the rows wait, and so does the next file.
#[test]
fn nothing_is_read_or_changed_while_a_dialog_is_open() {
    let held = Held::default();
    let dir = TempDir::new("reads-clock-dialog");
    let (mut w, _) = due(&held, &dir);
    held.until_begun(&mut w, 1);
    w.state_mut().execute("window.dataSelector", &json!({})).unwrap();
    held.allow_all();
    until(&mut w, "the file is read", |w| !w.state().importing_data_now());
    frames(&mut w);
    assert_eq!((rows(&w), held.begun().len()), (vec![3, 3], 1), "the clock changed the drawing under a dialog");
    press(&mut w, "data.selector.cancel");
    until(&mut w, "the rows come", |w| rows(w) == [4, 4]);
    assert_eq!(held.begun().len(), 2, "what was read for the first data set is used");
}

/// The clock is nobody's press: a file it was reading for a drawing that is gone is let go of without a word.
#[test]
fn a_new_drawing_ends_the_clocks_reads_without_a_word() {
    let held = Held::default();
    let dir = TempDir::new("reads-clock-replaced");
    let (mut w, _) = due(&held, &dir);
    held.until_begun(&mut w, 1);
    replace(&mut w);
    let next = file(&dir, "next.csv", COSTS);
    w.state_mut().execute("data.import", &json!({"kind": "csv", "path": next, "key": ["ID"]})).unwrap();
    held.allow_all();
    until_read(&mut w);
    assert_eq!((rows(&w), held.begun().len()), (vec![3], 1));
    assert!(!told_that_the_drawing_changed(&w), "{:?}", w.state().notice());
}

/// Refresh All while the clock reads: the person's refresh comes first, and what the clock was reading is not put in after it.
#[test]
fn the_persons_refresh_takes_the_place_of_the_clocks() {
    let held = Held::default();
    let dir = TempDir::new("reads-clock-person");
    let (mut w, sets) = due(&held, &dir);
    held.until_begun(&mut w, 1);
    let steps = undo_steps(&w);
    w.state_mut().execute("window.refreshData", &json!({})).unwrap();
    frames(&mut w);
    press(&mut w, "refreshdata.refresh_all");
    frames(&mut w);
    assert_eq!(held.begun().len(), 1, "a file that is being read is not read a second time at once");
    held.allow_all();
    until_read(&mut w);
    assert_eq!((rows(&w), undo_steps(&w), set_of(&held, 2)), (vec![4, 4], steps + 1, json!(sets)));
    press(&mut w, "refreshdata.close");
    w.advance(Duration::from_secs(20));
    until_read(&mut w);
    assert_eq!((undo_steps(&w), held.begun().len()), (steps + 1, 2), "neither data set is due any more");
}

/// A data set removed while the clock reads its file takes nothing, and the one after it is still refreshed.
#[test]
fn the_clock_goes_on_after_a_data_set_that_was_removed() {
    let held = Held::default();
    let dir = TempDir::new("reads-clock-removed");
    let (mut w, sets) = due(&held, &dir);
    held.until_begun(&mut w, 1);
    w.state_mut().execute("data.set", &json!({"set": sets[0], "remove": true})).unwrap();
    held.allow_all();
    until(&mut w, "the other data set is refreshed", |w| rows(w) == [4]);
    assert_eq!((held.begun().len(), set_of(&held, 2)), (2, json!([sets[1]])));
}
