use diacraft_doc::{Cell, CellName, Sheet};

use super::is_moved;
use crate::ext::payload::Tier2;

fn cells(of: &[(&str, &str)]) -> Vec<(CellName, Cell)> {
    of.iter().map(|(name, value)| (CellName::new(name), Cell::read(None, Some(value), None, None, &mut 1_000))).collect()
}

/// The ends and the frame cells a picture 2 by 1 at (3, 5) carries.
fn carried(more: &[(&str, &str)]) -> Tier2 {
    let mut t = Tier2::default();
    for (name, cell) in cells(&[("BeginX", "2"), ("BeginY", "5"), ("EndX", "4"), ("EndY", "5")]).into_iter().chain(cells(more)) {
        t.cells.insert(name, cell);
    }
    t
}

fn markup(at: (&str, &str), width: &str) -> Sheet {
    let mut sheet = Sheet::default();
    for (name, cell) in cells(&[("PinX", at.0), ("PinY", at.1), ("Width", width), ("Height", "1"), ("LocPinY", "0.5")]) {
        sheet.cells.insert(name, cell);
    }
    let half = width.parse::<f64>().map_or_else(|_| width.to_owned(), |w| (w / 2.0).to_string());
    for (name, cell) in cells(&[("LocPinX", &half)]) {
        sheet.cells.insert(name, cell);
    }
    sheet
}

/// The frame a picture carries is judged by the middle and the size of the picture in the file, whatever pin says the place.
#[test]
fn a_picture_that_was_moved_or_resized_is_not_where_its_data_says() {
    let frame = [("PinX", "2"), ("LocPinX", "0"), ("PinY", "5"), ("LocPinY", "0.5"), ("Width", "2"), ("Height", "1")];
    let t = carried(&frame);
    assert!(!is_moved(&t, &markup(("3", "5"), "2")));
    assert!(!is_moved(&t, &markup(("3.0005", "5"), "2")), "the grid of the file");
    for (at, width) in [(("3.5", "5"), "2"), (("3", "4"), "2"), (("3", "5"), "3")] {
        assert!(is_moved(&t, &markup(at, width)), "{at:?} {width}");
    }
    // A side below 0 is as long in the markup, about the same middle.
    let left = [("PinX", "2"), ("LocPinX", "0"), ("PinY", "5"), ("LocPinY", "0.5"), ("Width", "-2"), ("Height", "1")];
    assert!(!is_moved(&carried(&left), &markup(("1", "5"), "2")));
    assert!(is_moved(&carried(&[("Width", "1e400")]), &markup(("3", "5"), "2")), "a size that is not finite");
    let mut bare = carried(&frame);
    bare.cells.insert(CellName::new("PinX"), Cell::new());
    assert!(is_moved(&bare, &markup(("3", "5"), "2")), "a pin with no value");
}
