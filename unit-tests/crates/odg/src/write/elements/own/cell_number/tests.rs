use diacraft_doc::{Cell, CellName, Sheet};

use super::{cell_number, frame_lost_a_number, frame_number};

fn sheet(value: Option<&str>) -> Sheet {
    let mut sheet = Sheet::default();
    sheet.cells.insert(CellName::new("Angle"), Cell::read(None, value, None, None, &mut 1_000));
    sheet
}

/// A cell that is not there is 0 to both; a value that is no number is 0 to a frame alone, and a cell with no value is none to both.
#[test]
fn a_value_that_is_no_number_counts_for_0_in_a_frame() {
    assert_eq!((cell_number(&Sheet::default(), "Angle"), frame_number(&Sheet::default(), "Angle")), (Some(0.0), Some(0.0)));
    for (value, number, framed) in
        [(Some("0.5"), Some(0.5), Some(0.5)), (Some("Themed"), None, Some(0.0)), (Some(""), None, Some(0.0)), (None, None, None)]
    {
        assert_eq!((cell_number(&sheet(value), "Angle"), frame_number(&sheet(value), "Angle")), (number, framed), "{value:?}");
    }
}

/// An edit that takes the number of a frame cell away is one the markup cannot say; a cell that held none before, and one that gets a number, are not.
#[test]
fn a_frame_cell_loses_its_number_only_where_it_held_one() {
    let (number, words) = (sheet(Some("0.5")), sheet(Some("Themed")));
    assert!(frame_lost_a_number(&number, &words) && frame_lost_a_number(&Sheet::default(), &words));
    for (was, now) in [(&words, &words), (&words, &number), (&number, &number), (&number, &Sheet::default())] {
        assert!(!frame_lost_a_number(was, now));
    }
}
