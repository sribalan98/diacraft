//! The import of an organization chart: each page of the wizard waits for its file, and so does the last one, whose chart comes into the drawing in one step.

use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui_kittest::kittest::Queryable;
use serde_json::json;

use super::{Held, enabled, file, frames, replace, told_that_the_drawing_changed, undo_steps, until_read};
use crate::support::{Rest, TempDir, Window, fast_window, press};

const PEOPLE: &str = "Identifier,Reports To,Name,Title\nA,,Mina,Director\nB,A,Jae,Manager\n";

/// Import of the Org Chart tab, open with `staff.csv` chosen.
fn wizard(held: &Held, dir: &TempDir) -> Window {
    let path = std::path::PathBuf::from(file(dir, "staff.csv", PEOPLE));
    let mut session = Session::new();
    session.execute("file.new", &json!({"template": "organization_chart_wizard"})).unwrap();
    let reader = held.clone();
    let app = DiacraftApp::new(session, None)
        .with_inline_pictures(bundled_drawer())
        .with_employee_picker(Arc::new(move || Some(path.clone())))
        .with_data_reader(move |work| reader.read(work));
    let mut w = fast_window(app, [1440.0, 900.0]);
    w.rest();
    press(&mut w, "tab.Org Chart");
    w.rest();
    press(&mut w, "ribbon.Org Chart.OrgChartDataImport");
    w.rest();
    w.get_by_label("Browse…").click();
    w.rest();
    w
}

/// Next, or Finish, whose read is let go at once.
fn next(w: &mut Window) {
    press(w, "wizard.finish");
    until_read(w);
}

fn positions(w: &Window) -> usize {
    w.state().session().document().unwrap().page(1).unwrap().shapes.len()
}

#[test]
fn each_page_of_the_import_says_that_it_reads_and_waits() {
    let held = Held::default();
    let dir = TempDir::new("reads-org");
    let mut w = wizard(&held, &dir);
    let steps = undo_steps(&w);
    for (read, then) in [(1, "First row contains column headings"), (2, "Include in Shape Data")] {
        press(&mut w, "wizard.finish");
        held.until_begun(&mut w, read);
        w.get_by_label("Reading the file…");
        assert!(w.query_by_label(then).is_none(), "the page shows before its file is read");
        for (name, live) in [("wizard.finish", false), ("wizard.back", false), ("wizard.cancel", true)] {
            assert_eq!(enabled(&w, name), live, "{name}");
        }
        held.allow(read);
        until_read(&mut w);
        w.get_by_label(then);
    }
    // The page of the numbers reads nothing; its Finish does.
    next(&mut w);
    w.get_by_label("2 employees across 1 page.");
    press(&mut w, "wizard.finish");
    held.until_begun(&mut w, 3);
    assert_eq!((positions(&w), held.begun()[2].as_str()), (0, "orgchart.import"));
    held.allow_all();
    until_read(&mut w);
    assert!(!w.state().is_modal_open(), "the import is done");
    assert_eq!((positions(&w) > 0, undo_steps(&w), held.begun().len()), (true, steps + 1, 3));
}

#[test]
fn cancel_while_the_file_is_read_imports_nothing() {
    for pages in [0, 3] {
        let held = Held::free();
        let dir = TempDir::new("reads-org-cancel");
        let mut w = wizard(&held, &dir);
        (0..pages).for_each(|_| next(&mut w));
        let begun = held.hold();
        press(&mut w, "wizard.finish");
        held.until_begun(&mut w, begun + 1);
        press(&mut w, "wizard.cancel");
        assert!(!w.state().is_modal_open(), "Cancel closes the wizard at once");
        held.allow_all();
        until_read(&mut w);
        assert_eq!((positions(&w), w.state().is_modal_open()), (0, false), "after {pages} pages");
    }
}

/// The chart is for the drawing the import was opened in: one that was edited or replaced while the file was read takes nothing.
#[test]
fn a_drawing_that_changed_while_the_file_was_read_takes_no_chart() {
    for replaced in [false, true] {
        let held = Held::free();
        let dir = TempDir::new("reads-org-changed");
        let mut w = wizard(&held, &dir);
        (0..3).for_each(|_| next(&mut w));
        let begun = held.hold();
        press(&mut w, "wizard.finish");
        held.until_begun(&mut w, begun + 1);
        if replaced {
            replace(&mut w);
            frames(&mut w);
            assert!(told_that_the_drawing_changed(&w), "{:?}", w.state().notice());
        } else {
            w.state_mut().execute("page.add", &json!({"name": "Mine"})).unwrap();
        }
        held.allow_all();
        until_read(&mut w);
        assert_eq!(positions(&w), 0, "replaced: {replaced}");
        assert_eq!(w.query_by_label("The drawing changed. Reopen Import to use the current drawing.").is_some(), !replaced);
    }
}
