//! The work of a Replace All of many shape names, held to counts: one look at the drawing for the links, and one for the cells that read a name.

use diacraft_doc::{CellAddr, Document, Lookup, Owner, RowKey};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::counts::{LINK_READS, NAME_READS};
use crate::draw::find::{Pattern, Scope, Within, replace};

/// The shapes of the first page that are renamed.
const SHAPES: u32 = 200;

/// The sheets of [`drawing`]: two page sheets, the renamed shapes and one shape of the second page.
const SHEETS: usize = SHAPES as usize + 3;

/// Page 1: [`SHAPES`] shapes `Item <n>`, each with a link to the next one by its name, every tenth with a cell that reads its name. Page 2: one shape.
fn drawing() -> Document {
    let mut page = PageBuilder::new();
    for id in 1..=SHAPES {
        let name = format!("Item {id}");
        let next = format!("Page-1/Item {}", id % SHAPES + 1);
        let mut shape = ShapeBuilder::new(id).named(&name, &name).row_cell("Hyperlink", None, RowKey::name("Row_1"), "SubAddress", &next);
        if id % 10 == 0 {
            shape = shape.row_formula("User", None, RowKey::name("n"), "Value", "NAME()", &name);
        }
        page = page.shape(shape);
    }
    DocBuilder::new().page(1, page).page(2, PageBuilder::new().shape(ShapeBuilder::new(1))).build()
}

/// The value of a cell of a row of shape `id` of page 1.
fn value(doc: &Document, id: u32, section: &str, row: &str, cell: &str) -> String {
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    match doc.shape(&at).unwrap().sheet.lookup(&CellAddr::in_row(section, None, RowKey::name(row), cell)) {
        Lookup::Found(cell) => cell.value.as_ref().map(|v| v.text().to_owned()).unwrap_or_default(),
        other => panic!("{section} {row} {cell}: {other:?}"),
    }
}

/// The unit of the value of the user cell `row` of shape `id` of page 1.
fn unit(doc: &Document, id: u32, row: &str) -> Option<String> {
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    match doc.shape(&at).unwrap().sheet.lookup(&CellAddr::in_row("User", None, RowKey::name(row), "Value")) {
        Lookup::Found(cell) => cell.unit.as_deref().map(str::to_owned),
        other => panic!("User {row}: {other:?}"),
    }
}

#[test]
fn a_replace_all_of_many_shape_names_reads_the_drawing_once_for_the_links_and_once_for_the_names_read() {
    let mut doc = drawing();
    let within = Within { name: true, text: false, data: false, user: false };
    let pattern = Pattern::parse("Item", true, false).unwrap();
    LINK_READS.set(0);
    NAME_READS.set(0);
    let done = replace(&mut doc, &Scope::All, &pattern, "Part", within, None).unwrap();
    assert_eq!(done.replaced, SHAPES as usize);
    assert_eq!(value(&doc, 1, "Hyperlink", "Row_1", "SubAddress"), "Page-1/Sheet.2", "the link to the next shape reads it by ID");
    assert_eq!(value(&doc, 200, "Hyperlink", "Row_1", "SubAddress"), "Page-1/Sheet.1");
    assert_eq!(value(&doc, 10, "User", "n", "Value"), "Part 10", "the name read is worked out again");
    // Each count has a floor, so that a count of nothing does not pass; a walk for each renamed shape is a hundred times the bound.
    let links = LINK_READS.get();
    assert!((SHEETS..=4 * SHEETS).contains(&links), "{links} sheets and shapes read for the links of {SHAPES} renames in {SHEETS} sheets");
    let names = NAME_READS.get();
    assert!((SHEETS..=2 * SHEETS).contains(&names), "{names} sheets read for the names read by {SHAPES} renames in {SHEETS} sheets");
}

/// Recalculation writes a cell only when its result differs from the saved value, and a Replace All works the names read out once, with every new name in place: a cell whose saved
/// value is already the result of that keeps the unit the file gave it, here none. A cell whose saved value differs is written, with the unit of its result.
#[test]
fn a_name_read_whose_saved_value_is_already_the_result_of_the_new_names_is_not_written() {
    let shape = ShapeBuilder::new(2)
        .named("Box 2", "Box 2")
        .row_formula("User", None, RowKey::name("new"), "Value", "NAME()", "Crate 2")
        .row_formula("User", None, RowKey::name("old"), "Value", "NAME()", "Box 2");
    let mut doc = DocBuilder::new().page(1, PageBuilder::new().shape(ShapeBuilder::new(1).named("Box", "Box")).shape(shape)).build();
    let within = Within { name: true, text: false, data: false, user: false };
    let done = replace(&mut doc, &Scope::All, &Pattern::parse("Box", true, false).unwrap(), "Crate", within, None).unwrap();
    assert_eq!(done.replaced, 2);
    assert_eq!(
        (value(&doc, 2, "User", "new", "Value").as_str(), unit(&doc, 2, "new")),
        ("Crate 2", None),
        "saved as the result: left as the file had it"
    );
    assert_eq!((value(&doc, 2, "User", "old", "Value").as_str(), unit(&doc, 2, "old")), ("Crate 2", Some("STR".to_owned())), "written");
}
