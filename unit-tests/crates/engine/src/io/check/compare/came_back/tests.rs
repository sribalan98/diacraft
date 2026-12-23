//! A row and a section that the drawing deletes and the file has from the master again: one test for each kind, and for what is no return.

use diacraft_doc::{Document, RowKey, TextPart};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};

use super::super::super::class::Class;
use super::super::super::{Outcome, compare};

/// A page with one instance, made by `instance`, of a master with an outline of three rows, a second outline, a connection point and two rows of character formatting.
fn drawing(instance: impl FnOnce(ShapeBuilder) -> ShapeBuilder) -> Document {
    let mut shape = ShapeBuilder::new(5).cell("Width", "1");
    for (ix, kind) in [(1, "MoveTo"), (2, "LineTo"), (3, "LineTo")] {
        for section in [0, 1] {
            shape = shape.row_type("Geometry", Some(section), RowKey::Ix(ix), kind).row_cell("Geometry", Some(section), RowKey::Ix(ix), "X", "0");
        }
    }
    shape = shape.row_cell("Connection", None, RowKey::Ix(0), "X", "0.5");
    for ix in [0, 1] {
        shape = shape.row_cell("Character", None, RowKey::Ix(ix), "Size", "0.25");
    }
    let instance = instance(ShapeBuilder::new(1).master(1).master_shape(5));
    DocBuilder::new().master(1, MasterBuilder::new().name("M").shape(shape)).page(1, PageBuilder::new().name("Page-1").shape(instance)).build()
}

/// What the check says of a file that holds `after` for the drawing `before`.
fn said(before: &Document, after: &Document) -> Vec<(Class, u64)> {
    match compare(before, after, false) {
        Outcome::Checked(checked) => checked.classes.iter().map(|d| (d.class, d.count)).collect(),
        Outcome::Unchecked(why) => panic!("the check did not finish: {why}"),
    }
}

/// The instance with the row 3 of its outline deleted.
fn no_third(shape: ShapeBuilder) -> ShapeBuilder {
    shape.row_type("Geometry", Some(0), RowKey::Ix(1), "MoveTo").del_row("Geometry", Some(0), RowKey::Ix(3))
}

/// The instance [`no_third`] is without the deletion.
fn with_third(shape: ShapeBuilder) -> ShapeBuilder {
    shape.row_type("Geometry", Some(0), RowKey::Ix(1), "MoveTo")
}

#[test]
fn a_deleted_row_that_the_master_gives_again_is_told() {
    let before = drawing(no_third);
    assert_eq!(said(&before, &before.clone()), vec![], "the deletion is in the file");
    assert_eq!(said(&before, &drawing(with_third)), vec![(Class::Geometry, 1)]);
    let point = drawing(|s| s.row_cell("Connection", None, RowKey::Ix(1), "X", "0").del_row("Connection", None, RowKey::Ix(0)));
    let back = drawing(|s| s.row_cell("Connection", None, RowKey::Ix(1), "X", "0"));
    assert_eq!(said(&point, &back), vec![(Class::Connections, 1)]);
}

#[test]
fn a_deleted_section_that_the_master_gives_again_is_told() {
    let before = drawing(|s| s.del_section("Geometry", Some(1)));
    assert_eq!(said(&before, &before.clone()), vec![]);
    assert_eq!(said(&before, &drawing(|s| s)), vec![(Class::Geometry, 1)]);
}

/// A deleted row that nothing has below it, one of a shape the file made no instance of, and a row of text formatting that no run of the text names show nothing.
#[test]
fn a_deletion_with_nothing_to_delete_is_no_difference() {
    let nothing = drawing(|s| no_third(s).del_row("Geometry", Some(0), RowKey::Ix(9)));
    assert_eq!(said(&nothing, &drawing(no_third)), vec![]);
    let text = |s: ShapeBuilder, run: u32| {
        s.text_parts(vec![TextPart::Cp(run), TextPart::Chars("word".into())]).row_cell("Character", None, RowKey::Ix(0), "Size", "0.25")
    };
    let gone = |run: u32| drawing(|s| text(s, run).del_row("Character", None, RowKey::Ix(1)));
    assert_eq!(said(&gone(0), &drawing(|s| text(s, 0))), vec![], "no run names the row");
    assert_eq!(said(&gone(1), &drawing(|s| text(s, 1))), vec![(Class::TextFormatting, 1)], "the run is formatted by the master's row again");
}
