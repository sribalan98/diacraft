use diacraft_doc::{CellName, Value};

use super::*;

const NAMES: [&str; 2] = ["PageWidth", "PageLeftMargin"];

fn inherited(value: &str) -> Cell {
    Cell { formula: diacraft_doc::FormulaSlot::Inherit, ..Cell::constant(Value::from_text(value)).with_unit("IN") }
}

fn cells(list: &[(&str, Cell)]) -> Cells {
    let mut cells = Cells::default();
    for (name, cell) in list {
        cells.insert(CellName::new(name), cell.clone());
    }
    cells
}

/// A cell of the entry stays when the layout gives its value, exactly or as a calculation left it, and goes when the layout gives another or none; a cell of no layout stays whatever it holds.
#[test]
fn an_entry_says_a_page_cell_only_where_the_layout_gives_its_value() {
    let layout = |value: &str| Sheet { cells: cells(&[("PageLeftMargin", Cell::constant(Value::from_text(value)))]), ..Sheet::default() };
    // The last digits a calculation leaves are no other length: a save takes 1E-12 of an inch and a little more for the same.
    for (entry, given, stays) in [
        ("0.25", "0.25", true),
        ("0.25", "0.2500000000001", true),
        ("0.25", "0.2500000001", false),
        ("0.25", "0.26", false),
        ("", "0.25", false),
        ("wide", "0.25", false),
    ] {
        let mut held = cells(&[("PageLeftMargin", inherited(entry)), ("PageWidth", inherited("8.5")), ("Owner", inherited(entry))]);
        keep_what_it_says(&mut held, &NAMES, &layout(given));
        assert_eq!(held.get("PageLeftMargin"), stays.then(|| inherited(entry)).as_ref(), "{entry:?} and {given:?}");
        assert!(held.get("PageWidth").is_none(), "the layout gives no width");
        assert!(held.get("Owner").is_some(), "no layout holds it");
    }
}

#[test]
fn a_layout_gives_a_value_in_its_unit_and_no_formula() {
    let mut cell = inherited("0.25");
    cell.error = Some("#REF!".into());
    assert_eq!(as_it_gives(&cell), Cell::constant(Value::from_text("0.25")).with_unit("IN"));
}
