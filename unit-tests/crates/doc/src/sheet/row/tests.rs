use super::*;

#[test]
fn a_row_by_index_holds_its_type_and_its_cells() {
    let row = Row::indexed(3, Some("LineTo"), vec![("X", Cell::number(1.0)), ("Y", Cell::number(2.0))]);
    assert_eq!((row.ix, row.row_type.as_deref(), row.name.as_deref()), (Some(3), Some("LineTo"), None));
    assert_eq!(row.cells.len(), 2);
    assert_eq!(row.cells.get("X"), Some(&Cell::number(1.0)));
    assert_eq!(row.cells.get("Y"), Some(&Cell::number(2.0)));
}

#[test]
fn a_row_with_no_type_keeps_the_last_cell_of_a_name() {
    let row = Row::indexed(1, None, vec![("A", Cell::number(1.0)), ("A", Cell::number(2.0))]);
    assert_eq!((row.ix, row.row_type.as_deref()), (Some(1), None));
    assert_eq!(row.cells.len(), 1);
    assert_eq!(row.cells.get("A"), Some(&Cell::number(2.0)));
}
