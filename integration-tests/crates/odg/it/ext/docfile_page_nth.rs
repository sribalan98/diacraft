//! A page and a background page of one name each hold a group of one name: the groups keep their own data when the drawing is saved and opened again. DiaCraft's document file
//! numbers the pages of one name in the order the reader takes them, the background pages first (item 5), so an entry reaches the page it was written for.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Page, Shape, ShapeList, ShapeType, SharedVec};
use diacraft_odg::{Limits, WriteOptions, read, write_with};

use crate::write::plan::write_core::num_of;
use crate::write::shapes::write_new::rectangle;

fn cell(value: f64) -> Cell {
    Cell::read(None, Some(&value.to_string()), Some("IN"), None, &mut 1_000)
}

/// A group named `G` with the `ID` `id`, holding two rectangles, whose sheet has a `Cost` cell of `cost`.
fn group(id: u32, cost: f64) -> Shape {
    let members = vec![Arc::new(rectangle(1, "A1", (1.0, 1.0, 2.0, 1.0))), Arc::new(rectangle(2, "A2", (4.0, 1.0, 2.0, 1.0)))];
    let mut shape = Shape::new(id);
    shape.kind = ShapeType::Group;
    shape.name = Some(Arc::from("G"));
    shape.name_u = shape.name.clone();
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, value) in [("PinX", 3.0), ("PinY", 9.0), ("Width", 5.0), ("Height", 1.0), ("LocPinX", 2.5), ("LocPinY", 0.5)] {
        sheet.cells.insert(CellName::new(name), cell(value));
    }
    sheet.cells.insert(CellName::new("Cost"), cell(cost));
    shape.children = ShapeList::from_vec(members);
    shape
}

/// The page `name` that holds `group`, as large as the first page of `blank`, a background page when `background`.
fn page_of(blank: &Document, (id, name): (u32, &str), background: bool, group: Shape) -> Page {
    let mut page = Page::new(id, name);
    page.sheet = Arc::clone(&blank.pages.get(0).expect("a page").sheet);
    page.background = background;
    page.shapes = ShapeList::from_vec(vec![Arc::new(group)]);
    page
}

/// The cost of the group `G` of the page `name` that is a background page when `background`, and its `ID`.
fn group_of(doc: &Document, name: &str, background: bool) -> (f64, u32) {
    let page = doc.pages.iter().find(|p| &*p.name == name && p.background == background).expect("the page");
    let found = page.shapes.iter().find(|s| s.name_u.as_deref() == Some("G")).expect("the group");
    (num_of(found, "Cost"), found.id)
}

/// A drawing of the page `A`, which names the background page `A`, each holding a group `G` of its own `ID` and cost; the pages are in the order `pages_first` says.
fn drawing(pages_first: bool) -> Document {
    let mut doc = Document::new_blank();
    let blank = doc.clone();
    let mut page = page_of(&blank, (1, "A"), false, group(21, 11.0));
    page.back_page = Some(2);
    let back = page_of(&blank, (2, "A"), true, group(22, 22.0));
    let order = if pages_first { vec![Arc::new(page), Arc::new(back)] } else { vec![Arc::new(back), Arc::new(page)] };
    doc.pages = SharedVec::from_vec(order);
    doc
}

/// Saves `doc` as a new file and reads it again.
fn saved_and_opened(doc: &Document) -> Document {
    let written = write_with(doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("the writer refused: {e} ({})", e.class()));
    let (back, report) = read(&written.bytes, &Limits::default()).unwrap_or_else(|e| panic!("the file does not read: {e}"));
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    back
}

#[test]
fn a_page_and_a_background_page_of_one_name_keep_the_data_of_their_own_groups() {
    for pages_first in [true, false] {
        let doc = drawing(pages_first);
        let (page, back) = (group_of(&doc, "A", false), group_of(&doc, "A", true));
        assert_eq!((page.0, back.0), (11.0, 22.0), "the drawing as built");
        let again = saved_and_opened(&doc);
        assert_eq!(group_of(&again, "A", false).0, 11.0, "the page's group has its own cost (pages first: {pages_first})");
        assert_eq!(group_of(&again, "A", true).0, 22.0, "the background page's group has its own cost (pages first: {pages_first})");
    }
}

#[test]
fn the_cost_a_group_has_after_a_save_is_the_one_it_had_when_the_names_differ() {
    // The same drawing with the background page called `B`: no two pages share a name, and the entries find their pages by name alone.
    let mut doc = drawing(true);
    let back = Arc::make_mut(doc.pages.get_mut(1).expect("the background page"));
    back.name = Arc::from("B");
    let again = saved_and_opened(&doc);
    assert_eq!(group_of(&again, "A", false).0, 11.0);
    assert_eq!(group_of(&again, "B", true).0, 22.0);
}
