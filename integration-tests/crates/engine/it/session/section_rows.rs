//! No file holds a section of more than 320,000 rows, so an edit that would make one is refused when it is made, whatever the drawing was read from.

use std::sync::Arc;

use diacraft_doc::{MAX_ROWS_PER_SECTION, Shape, ShapeList};
use diacraft_engine::Session;
use serde_json::json;

use crate::draw::shapeops::shapeops::Build;
use crate::io::disk::model_guard::foreign_session;
use crate::support::odg_build::Dir;
use crate::{blank_session, snapshot};

/// A shape whose one `Geometry` section has `rows` rows: a line that goes up and down along its width.
fn line_of(id: u32, rows: usize) -> Shape {
    let points: Vec<(f64, f64)> = (0..u32::try_from(rows).unwrap()).map(|i| (f64::from(i) / 1_000.0, f64::from(i % 2))).collect();
    let width = f64::from(u32::try_from(rows).unwrap()) / 1_000.0;
    Build::new(id, width, 1.0).pin(width / 2.0, 0.5).section(&points, false, true).build()
}

/// A drawing whose Save writes the type of `name`'s ending, saved blank into it.
fn saved_blank(name: &str) -> (Session, Dir) {
    let dir = Dir::new();
    let mut s = blank_session();
    s.execute("file.save_as", &json!({ "path": dir.path(name) })).expect("a blank drawing saved");
    (s, dir)
}

/// What an edit that puts `shape` at the end of page 1 says: nothing when it is made.
fn put(s: &mut Session, shape: Shape) -> Option<String> {
    let result = s.edit("Draw line", |doc| {
        let page = Arc::make_mut(doc.pages.get_mut(0).expect("a page"));
        page.shapes.push(Arc::new(shape));
        Ok(())
    });
    result.err().map(|error| error.to_string())
}

/// The edit is refused in the words of the model's limit, and the drawing, its undo and redo steps, its revision and its journal stay as they were.
fn assert_refused_unchanged(mut s: Session, what: &str) {
    s.edit("set up a small shape", |doc| {
        Arc::make_mut(doc.pages.get_mut(0).expect("a page")).shapes = ShapeList::from_vec(vec![Arc::new(line_of(1, 4))]);
        Ok(())
    })
    .unwrap();
    let before = snapshot(&s);
    let words = put(&mut s, line_of(2, MAX_ROWS_PER_SECTION + 1)).unwrap_or_else(|| panic!("{what}: the edit was made"));
    assert!(words.contains("the edit was not made") && words.contains("Nothing was changed"), "{what}: {words}");
    assert!(words.contains("rows in a section") && words.contains("320000"), "{what}: {words}");
    assert_eq!(snapshot(&s), before, "{what}: the drawing");
}

#[test]
fn an_edit_of_a_new_drawing_that_puts_a_section_past_the_most_rows_any_file_holds_is_refused_and_changes_nothing() {
    assert_refused_unchanged(blank_session(), "a new drawing");
}

#[test]
fn an_edit_of_a_vsdx_drawing_that_puts_a_section_past_the_most_rows_any_file_holds_is_refused_and_changes_nothing() {
    assert_refused_unchanged(foreign_session("section-rows"), "a .vsdx drawing");
}

#[test]
fn an_edit_of_an_opendocument_drawing_that_puts_a_section_past_the_most_rows_any_file_holds_is_refused_and_changes_nothing() {
    let (s, _dir) = saved_blank("blank.odg");
    assert_refused_unchanged(s, "an .odg drawing");
}

#[test]
fn a_section_of_the_most_rows_a_file_holds_is_put_in_a_vsdx_drawing_and_saved() {
    let mut s = foreign_session("section-rows-most");
    assert_eq!(put(&mut s, line_of(1, MAX_ROWS_PER_SECTION)), None);
    let dir = Dir::new();
    let path = dir.path("out.vsdx");
    s.execute("file.save_as", &json!({ "path": path })).expect("a file takes the section");
    let mut reopened = blank_session();
    reopened.execute("file.open", &json!({ "path": path })).expect("the file opens");
    let doc = reopened.document().expect("a document");
    let sections = doc.pages.iter().flat_map(|page| page.shapes.iter()).flat_map(|shape| shape.sheet.sections.iter());
    assert_eq!(sections.map(|section| section.rows.len()).max(), Some(MAX_ROWS_PER_SECTION));
}
