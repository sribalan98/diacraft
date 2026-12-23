//! Where an edit can leave more rows in a section than any file holds, and what is left alone.

use std::sync::Arc;

use diacraft_doc::{Document, MAX_ROWS_PER_SECTION, Master, Page, Row, Section, Shape, ShapeList, ShapeType, Sheet, Style};
use serde_json::json;

use super::section_rows_refusal;
use crate::Session;

/// A name for a place of a drawing, and what puts a sheet there.
type Place = (&'static str, fn(&mut Document, Arc<Sheet>));

/// A sheet with one `User` section of `rows` rows, all the one row, which costs a pointer each.
fn sheet_of(rows: usize) -> Arc<Sheet> {
    let mut section = Section::new("User", None);
    let row = Arc::new(Row::default());
    section.rows = vec![row; rows].into();
    let mut sheet = Sheet::default();
    sheet.sections.push(Arc::new(section));
    Arc::new(sheet)
}

fn shape_of(id: u32, rows: usize) -> Arc<Shape> {
    let mut shape = Shape::new(id);
    shape.sheet = sheet_of(rows);
    Arc::new(shape)
}

/// A drawing of one page with `shapes`, one master and one style.
fn drawing(shapes: Vec<Arc<Shape>>) -> Document {
    let mut doc = Document::empty();
    let mut page = Page::new(1, "P");
    page.shapes = ShapeList::from_vec(shapes);
    doc.pages.push(Arc::new(page));
    doc.masters.push(Arc::new(Master { id: 1, ..Master::default() }));
    doc.styles.push(Arc::new(Style { id: 0, ..Style::default() }));
    doc
}

/// `doc` with one more section of `rows` rows where `put` says.
fn with(doc: &Document, put: impl FnOnce(&mut Document, Arc<Sheet>), rows: usize) -> Document {
    let mut next = doc.clone();
    put(&mut next, sheet_of(rows));
    next
}

fn places() -> [Place; 6] {
    [
        ("the document sheet", |doc, sheet| doc.sheet = sheet),
        ("a style sheet", |doc, sheet| Arc::make_mut(doc.styles.get_mut(0).expect("a style")).sheet = sheet),
        ("a page sheet", |doc, sheet| Arc::make_mut(doc.pages.get_mut(0).expect("a page")).sheet = sheet),
        ("a master's page sheet", |doc, sheet| Arc::make_mut(doc.masters.get_mut(0).expect("a master")).sheet = sheet),
        ("a shape of a master", |doc, sheet| {
            let mut shape = Shape::new(7);
            shape.sheet = sheet;
            Arc::make_mut(doc.masters.get_mut(0).expect("a master")).shapes = ShapeList::from_vec(vec![Arc::new(shape)]);
        }),
        ("a member of a group in a group", |doc, sheet| {
            let mut member = Shape::new(9);
            member.sheet = sheet;
            let group = |id, child| {
                let mut group = Shape::new(id);
                group.kind = ShapeType::Group;
                group.children = ShapeList::from_vec(vec![Arc::new(child)]);
                group
            };
            let outer = group(5, group(6, member));
            Arc::make_mut(doc.pages.get_mut(0).expect("a page")).shapes.push(Arc::new(outer));
        }),
    ]
}

#[test]
fn a_section_past_the_most_rows_is_refused_wherever_the_edit_puts_it() {
    let before = drawing(vec![shape_of(1, 3)]);
    for (place, put) in places() {
        let next = with(&before, put, MAX_ROWS_PER_SECTION + 1);
        let words = section_rows_refusal(&before, &next).unwrap_or_else(|| panic!("{place}: allowed"));
        assert!(words.contains("rows in a section") && words.contains("320000") && words.contains("Nothing was changed"), "{place}: {words}");
        assert_eq!(section_rows_refusal(&before, &with(&before, put, MAX_ROWS_PER_SECTION)), None, "{place}: the most a section holds");
    }
}

/// A drawing that already has a section past the most (a reader refuses such a file, so only a drawing made in memory has one) can be edited while the rows past it do not
/// grow: its shapes moved, rows taken out and shapes put before it, which moves it along the list.
#[test]
fn a_drawing_that_already_has_a_section_past_the_most_rows_is_edited_while_it_grows_no_further() {
    let before = drawing(vec![shape_of(1, MAX_ROWS_PER_SECTION + 5), shape_of(2, 3)]);
    let edited = |edit: &dyn Fn(&mut ShapeList)| {
        let mut next = before.clone();
        edit(&mut Arc::make_mut(next.pages.get_mut(0).expect("a page")).shapes);
        next
    };
    let first = |shapes: &mut ShapeList, rows: usize| {
        let shape = Arc::make_mut(shapes.get_mut(0).expect("a shape"));
        shape.sheet = sheet_of(rows);
    };
    assert_eq!(section_rows_refusal(&before, &edited(&|shapes| first(shapes, MAX_ROWS_PER_SECTION + 5))), None, "the same rows in a new sheet");
    assert_eq!(section_rows_refusal(&before, &edited(&|shapes| first(shapes, MAX_ROWS_PER_SECTION + 1))), None, "rows taken out");
    let ahead = edited(&|shapes| shapes.insert(0, shape_of(3, 3)).expect("a place"));
    assert_eq!(section_rows_refusal(&before, &ahead), None, "a shape put before it");
    assert!(section_rows_refusal(&before, &edited(&|shapes| first(shapes, MAX_ROWS_PER_SECTION + 6))).is_some(), "a row more");
    let copy = edited(&|shapes| {
        let again = Arc::clone(shapes.get(0).expect("a shape"));
        shapes.push(again);
    });
    assert!(section_rows_refusal(&before, &copy).is_some(), "a second copy of it");
}

#[test]
fn a_paste_of_a_shape_whose_section_holds_more_rows_than_any_file_holds_is_refused_and_changes_nothing() {
    let mut s = Session::new();
    s.replace_document("test", drawing(vec![shape_of(1, MAX_ROWS_PER_SECTION + 1)])).expect("a drawing made in memory");
    s.execute("edit.copy", &json!({ "ids": [1] })).expect("copied");
    let before = s.document().cloned().expect("a document");
    let (steps, revision) = (s.history().map_or(0, |h| h.undo_len()), s.revision());
    let words = s.execute("edit.paste", &json!({})).expect_err("the paste is refused").to_string();
    assert!(words.contains("rows in a section") && words.contains("320000") && words.contains("Nothing was changed"), "{words}");
    assert!(s.document() == Some(&before), "the drawing is as it was");
    assert_eq!((s.history().map_or(0, |h| h.undo_len()), s.revision()), (steps, revision), "no undo step");
}
