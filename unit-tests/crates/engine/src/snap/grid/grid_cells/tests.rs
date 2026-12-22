use super::*;

/// The ruler's unit is the `U` of the page's `DrawingScale`, which a cell holds whether or not its value is saved beside its formula.
#[test]
fn a_drawing_scale_that_is_a_formula_and_no_saved_value_counts_the_ruler_in_the_unit_of_its_cell() {
    let read = |value: Option<&str>| {
        let cell = diacraft_doc::Cell::with_formula("1 mm", value.map(diacraft_doc::Value::from_text)).with_unit("MM");
        let page = diacraft_testkit::build::PageBuilder::new().set(CellAddr::direct("DrawingScale"), cell);
        let doc = diacraft_testkit::build::DocBuilder::new().page(1, page).build();
        GridCells::read(&Reader::new(&doc), 1).ruler_unit
    };
    let saved = read(Some("0.0393700787401575"));
    assert_ne!(saved, Unit::Inch, "the control counts in millimetres");
    assert_eq!(read(None), saved);
}
