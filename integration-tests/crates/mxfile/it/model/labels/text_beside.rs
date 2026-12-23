//! A label that does not wrap and stands beside its shape (S-R22).

use diacraft_calc::{CellAddress, EvalCtx, Value, evaluate};
use diacraft_doc::{Cell, CellAddr, Owner, ShapeRef, SheetRef};

use crate::model::mapping_vectors::shapes_model::{S, only, read_cells, vtx};

/// The left and the right edge of the text block of a shape of 40 by 40 px with `style` and a text 2 inches wide, in inches from the shape's left side.
fn edges(style: &str) -> (f64, f64) {
    let read = read_cells(&vtx("2", "1", style, 100.0, 100.0, 40.0, 40.0).replace("value=\"\"", "value=\"A label far wider than its icon\""));
    assert_eq!(S(&only(&read)).f("TxtWidth").as_deref(), Some("MAX(Width,TEXTWIDTH(TheText))"), "the block is as wide as its text");
    let mut doc = read.doc.clone();
    let page = doc.pages.get(0).unwrap().id;
    let at = SheetRef::Shape(ShapeRef { owner: Owner::Page(page), path: vec![0] });
    let wide = Cell::constant(diacraft_doc::Value::from_number(2.0).unwrap()).with_unit("IN");
    doc.counted_mut(&at).unwrap().set_cell(&CellAddr::direct("TxtWidth"), wide).unwrap();
    let inches = |name: &str| match evaluate(&doc, &CellAddress::new(at.clone(), CellAddr::direct(name)), &mut EvalCtx::default()) {
        Value::Number(q) => q.stored,
        other => panic!("{name}: {other:?}"),
    };
    let left = inches("TxtPinX") - inches("TxtLocPinX");
    (left, left + 2.0)
}

#[test]
fn a_label_beside_its_shape_ends_at_the_side_of_the_shape_however_wide_its_text_is() {
    let (left, _) = edges("labelPosition=right;align=left;");
    assert!((left - 0.4).abs() < 1e-9, "the label at the right begins {left} in from the shape's left side, not at its right side, 0.4 in");
    let (_, right) = edges("labelPosition=left;align=right;");
    assert!(right.abs() < 1e-9, "the label at the left ends {right} in from the shape's left side, not at it");
}
