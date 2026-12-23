use diacraft_doc::{Cell, CellName, Sheet};

use super::{rides_as_frame_formula, rides_in_entry};

fn cell(formula: Option<&str>, value: Option<&str>) -> Cell {
    Cell::read(formula, value, None, None, &mut 1_000)
}

fn sheet(cells: &[(&str, Cell)]) -> Sheet {
    let mut sheet = Sheet::default();
    for (name, cell) in cells {
        sheet.cells.insert(CellName::new(name), cell.clone());
    }
    sheet
}

#[test]
fn a_formula_and_a_value_of_no_number_ride_and_a_number_and_the_middle_do_not() {
    for (name, formula, value, rides) in [
        ("PinX", Some("Sheet.1!PinX"), "3", true),
        ("LocPinX", Some("Width*0.5"), "1.5", false),
        ("LocPinY", Some("Height*0.5"), "1", false),
        ("LocPinY", Some("Width*0.5"), "1", true),
        ("LocPinX", None, "1.5", false),
        ("Angle", None, "Themed", true),
        ("LocPinX", Some("Width*0.5"), "wide", true),
    ] {
        assert_eq!(rides_as_frame_formula(name, &cell(formula, Some(value))), rides, "{name} {formula:?} {value}");
    }
}

#[test]
fn a_middle_whose_number_is_another_rides_in_the_entry() {
    let pin = cell(Some("Width*0.5"), Some("1.5"));
    for (width, rides) in [(Some("3"), false), (Some("3.0000001"), false), (Some("2"), true), (Some("-3"), true), (Some("wide"), true), (None, false)]
    {
        let mut cells = vec![("LocPinX", pin.clone())];
        cells.extend(width.map(|width| ("Width", cell(None, Some(width)))));
        assert_eq!(rides_in_entry(&sheet(&cells), "LocPinX", &pin), rides, "{width:?}");
    }
    // A pin with no value says no number to keep.
    let none = cell(Some("Width*0.5"), None);
    assert!(!rides_in_entry(&sheet(&[("LocPinX", none.clone()), ("Width", cell(None, Some("3")))]), "LocPinX", &none));
}
