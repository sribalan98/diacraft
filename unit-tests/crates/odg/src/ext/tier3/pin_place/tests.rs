use diacraft_doc::{Cell, CellName, Sheet};

use super::{carried_place, old_middle, place_value};
use crate::ext::names::Gone;
use crate::ext::payload::Tier2;

fn cell(value: f64, formula: Option<&str>) -> Cell {
    Cell::read(formula, Some(&value.to_string()), None, None, &mut 1_000)
}

/// What a shape carries: its height and the place of its pin along it.
fn carried(height: f64, place: Cell) -> Tier2 {
    let mut t = Tier2::default();
    t.cells.insert(CellName::new("Height"), cell(height, None));
    t.cells.insert(CellName::new("LocPinY"), place);
    t
}

/// A place that is a share of the size is worked out with the size the markup has; any other is the number it holds.
#[test]
fn a_place_is_worked_out_with_the_size_of_the_markup() {
    for (formula, want) in [(Some("Width*0.25"), 0.5), (Some("Width"), 2.0), (Some("Width * 0"), 0.0), (Some("Height*0.25"), 0.7), (None, 0.7)] {
        assert_eq!(place_value(&cell(0.7, formula), Some(2.0), "Width"), Some(want), "{formula:?}");
    }
    assert_eq!(place_value(&cell(0.7, Some("Width*0.25")), None, "Width"), Some(0.7), "a markup with no size");
    assert_eq!(place_value(&Cell::read(None, Some("left"), None, None, &mut 1_000), Some(2.0), "Width"), Some(0.0), "a value that is no number");
    assert_eq!(place_value(&Cell::new(), Some(2.0), "Width"), None, "no value");
}

/// A side the model has below 0 is as long in the markup, from its other end: a place in it is the whole length further on, by its formula or by its number.
#[test]
fn a_place_on_a_side_below_0_counts_from_its_other_end() {
    let place = |height: f64, held: Cell| carried_place(&carried(height, held), "LocPinY", Some(2.0), "Height");
    assert_eq!(place(-2.0, cell(0.0, Some("Height*0"))), Some(2.0));
    assert_eq!(place(-2.0, cell(-1.0, Some("Height*0.5"))), Some(1.0), "the middle stays the middle");
    assert_eq!(place(-2.0, cell(-1.5, None)), Some(0.5));
    assert_eq!(place(2.0, cell(0.5, None)), Some(0.5), "a side above 0");
    assert_eq!(carried_place(&Tier2::default(), "LocPinY", Some(2.0), "Height"), None);
}

/// A place that is said to be gone is 0, at the lower or the left end of a side as the drawing has it.
#[test]
fn a_place_that_nothing_states_is_0() {
    let gone = Tier2 { gone: vec![Gone::Cell("LocPinY".to_owned())], ..Tier2::default() };
    assert_eq!(carried_place(&gone, "LocPinY", Some(2.0), "Height"), Some(0.0));
    assert_eq!(carried_place(&gone, "LocPinX", Some(2.0), "Width"), None, "the other place is not said to be gone");
    let mut backward = gone;
    backward.cells.insert(CellName::new("Height"), cell(-2.0, None));
    assert_eq!(carried_place(&backward, "LocPinY", Some(2.0), "Height"), Some(2.0), "a side below 0 counts from its other end");
}

/// A number that is not the middle beside the formula of the middle stands while the size carried with it is the markup's, or is no number; a size that another program changed gives the middle of the new one.
#[test]
fn a_middle_that_holds_another_number_is_that_number_while_the_size_stands() {
    let middle = || cell(0.9, Some("Height*0.5"));
    assert_eq!(carried_place(&carried(2.0, middle()), "LocPinY", Some(2.0), "Height"), Some(0.9));
    assert_eq!(carried_place(&carried(2.0, middle()), "LocPinY", Some(3.0), "Height"), Some(1.5), "the markup has another size");
    let mut alone = Tier2::default();
    alone.cells.insert(CellName::new("LocPinY"), middle());
    assert_eq!(carried_place(&alone, "LocPinY", Some(3.0), "Height"), Some(1.5), "no size is carried: it was not the markup's");
    let mut none = carried(2.0, middle());
    none.cells.insert(CellName::new("Height"), Cell::read(None, Some("NaN"), None, None, &mut 1_000));
    assert_eq!(carried_place(&none, "LocPinY", Some(0.25), "Height"), Some(0.9), "a size that is no number");
    assert_eq!(
        carried_place(&carried(2.0, cell(0.9, Some("Height*0.25"))), "LocPinY", Some(2.0), "Height"),
        Some(0.5),
        "another share is worked out"
    );
}

#[test]
fn an_old_middle_is_one_whose_number_is_not_the_middle_of_its_side() {
    let old = |height: Option<f64>, place: Cell, extent: f64| {
        let mut sheet = Sheet::default();
        if let Some(height) = height {
            sheet.cells.insert(CellName::new("Height"), cell(height, None));
        }
        sheet.cells.insert(CellName::new("LocPinY"), place);
        old_middle(&sheet, "LocPinY", "Height", extent)
    };
    assert_eq!(old(Some(2.0), cell(0.9, Some("Height*0.5")), 2.0), Some(0.9));
    assert_eq!(old(Some(2.0), cell(1.0, Some("Height*0.5")), 1.7), None, "the middle of the model's side, which the markup draws in another box");
    assert_eq!(old(None, cell(0.9, Some("Height*0.5")), 2.0), Some(0.9), "no size: the markup's");
    assert_eq!(old(Some(2.0), cell(0.9, None), 2.0), None, "a constant is a place of its own");
    assert_eq!(old(Some(2.0), cell(0.9, Some("Height*0.25")), 2.0), None);
}
