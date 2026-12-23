use diacraft_doc::{Cell, CellAddr, RowKey, SectionKey, Shape, ShapeType, Value};

use super::*;

#[test]
fn a_share_is_nothing_at_the_minimum_one_at_the_maximum_and_held_between_them() {
    assert_eq!(share_of(15.0, 15.0, 150.0), Some(0.0));
    assert_eq!(share_of(150.0, 15.0, 150.0), Some(1.0));
    assert_eq!(share_of(82.5, 15.0, 150.0), Some(0.5));
    assert_eq!(share_of(-4.0, 0.0, 100.0), Some(0.0));
    assert_eq!(share_of(400.0, 0.0, 100.0), Some(1.0));
    assert_eq!(share_of(-5.0, -10.0, 0.0), Some(0.5));
    // A value far outside a range with large ends is held, with no overflow shown.
    assert_eq!(share_of(f64::MAX, -1.0, 1.0), Some(1.0));
    assert_eq!(share_of(-f64::MAX, -1.0, 1.0), Some(0.0));
}

#[test]
fn a_range_that_is_no_range_gives_no_share() {
    for (value, min, max) in [
        (1.0, 5.0, 5.0),
        (1.0, 10.0, 5.0),
        (f64::NAN, 0.0, 1.0),
        (0.0, f64::NAN, 1.0),
        (0.0, 0.0, f64::INFINITY),
        (0.0, f64::NEG_INFINITY, 1.0),
        (0.0, -f64::MAX, f64::MAX),
    ] {
        assert_eq!(share_of(value, min, max), None, "{value} {min} {max}");
    }
}

#[test]
fn a_row_the_shape_marks_deleted_names_no_design_and_no_shape() {
    let mut shape = Shape::new(2);
    shape.kind = ShapeType::Group;
    let sheet = std::sync::Arc::make_mut(&mut shape.sheet);
    let cell = |row| CellAddr::in_row("User", None, RowKey::name(row), "Value");
    sheet.set_cell(&cell(MARK_ROW), Cell::constant(Value::from_text("salt-horizon"))).unwrap();
    sheet.set_cell(&cell(HOST_ROW), Cell::with_formula("Sheet.1!Width", None)).unwrap();
    assert!(is_graphic(&shape));
    assert_eq!(host_of(&shape), Some(1));
    let sheet = std::sync::Arc::make_mut(&mut shape.sheet);
    for row in [MARK_ROW, HOST_ROW] {
        sheet.row_mut(&SectionKey::new("User", None), &RowKey::name(row)).unwrap().del = true;
    }
    assert!(!is_graphic(&shape));
    assert_eq!(host_of(&shape), None);
}
