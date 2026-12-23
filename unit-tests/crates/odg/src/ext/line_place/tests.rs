use diacraft_doc::{Cell, CellName, Sheet};

use super::LinePlace;

fn cell(value: f64, formula: Option<&str>) -> Cell {
    Cell::read(formula, Some(&value.to_string()), None, None, &mut 1_000)
}

/// A line from (1, 2) to (4, 6) with the pin and the turn given.
fn line(pin: (f64, f64), angle: Option<f64>) -> Sheet {
    let mut sheet = Sheet::default();
    for (name, value) in [("BeginX", 1.0), ("BeginY", 2.0), ("EndX", 4.0), ("EndY", 6.0), ("PinX", pin.0), ("PinY", pin.1)] {
        sheet.cells.insert(CellName::new(name), cell(value, None));
    }
    if let Some(angle) = angle {
        sheet.cells.insert(CellName::new("Angle"), cell(angle, Some("ATAN2(EndY-BeginY,EndX-BeginX)")));
    }
    sheet
}

fn number(sheet: &Sheet, name: &str) -> f64 {
    sheet.cell(name).unwrap().value.as_ref().unwrap().number().unwrap()
}

/// A line whose ends say its pin and its turn has no record; one pin, the other or the turn off it has one. A number a rounding away is the same number.
#[test]
fn a_record_is_made_only_where_the_ends_do_not_say_the_pin_and_the_turn() {
    let said = 4.0_f64.atan2(3.0);
    assert_eq!(LinePlace::of(&line((2.5, 4.0), Some(said))), None);
    assert_eq!(LinePlace::of(&line((2.5, 4.0), None)), None, "no turn of its own is the turn the ends say");
    assert_eq!(LinePlace::of(&line((2.5 + 1e-10, 4.0), Some(said - 1e-10))), None);
    for off in [line((2.6, 4.0), Some(said)), line((2.5, 0.0), Some(said)), line((2.5, 4.0), Some(0.0)), line((2.6, 4.0), None)] {
        assert!(LinePlace::of(&off).is_some());
    }
    // What has no ends, and what is no number, has none.
    let mut frame = line((2.6, 4.0), None);
    frame.cells.remove(&CellName::new("EndY"));
    assert_eq!(LinePlace::of(&frame), None);
    let mut text = line((2.6, 4.0), None);
    text.cells.insert(CellName::new("Angle"), Cell::read(None, Some("none"), None, None, &mut 1_000));
    assert_eq!(LinePlace::of(&text), None);
}

/// The record reads back as it was, whatever its numbers; another version, a number too few or too many, one that is not finite and a longer text are no record.
#[test]
fn a_record_reads_back_and_no_other_text_does() {
    for pin in [(2.6, 0.0), (-1e-300, 1e300), (f64::MIN_POSITIVE, -0.1 - 0.2)] {
        let place = LinePlace::of(&line(pin, Some(0.023))).unwrap();
        assert_eq!(LinePlace::parse(&place.text()), Some(place), "{}", place.text());
        assert!(place.text().len() <= super::MOST_BYTES);
    }
    let long = format!("1 0 0 0 0 0 0 0{}", " ".repeat(300));
    for text in ["", "1", "2 0 0 0 0 0 0 0", "1 0 0 0 0 0 0", "1 0 0 0 0 0 0 0 0", "1 0 0 0 0 0 0 inf", "1 0 0 0 0 0 0 NaN", "1 0 0 0 0 0 x 0", &long]
    {
        assert_eq!(LinePlace::parse(text), None, "{text:?}");
    }
    assert!(LinePlace::parse("1 0 0 0 0 0 0 0").is_some());
}

/// The pin and the turn come back on the cells the line has, their formulas as they are, while its ends are where they were to the precision of a file; a line whose end moved keeps what its ends say.
#[test]
fn a_line_whose_ends_moved_keeps_what_they_say() {
    let place = LinePlace::of(&line((3.0, 1.0), Some(0.5))).unwrap();
    let mut read = line((2.5, 4.0), Some(0.9));
    read.cells.insert(CellName::new("EndX"), cell(4.0003, None));
    assert!(place.restore(&mut read));
    assert_eq!([number(&read, "PinX"), number(&read, "PinY"), number(&read, "Angle")], [3.0, 1.0, 0.5]);
    assert_eq!(read.cell("Angle").unwrap().formula.text(), Some("ATAN2(EndY-BeginY,EndX-BeginX)"));
    assert_eq!(number(&read, "EndX"), 4.0003, "the ends are the markup's");
    let mut bare = line((2.5, 4.0), None);
    assert!(place.restore(&mut bare) && bare.cell("Angle").is_none(), "a cell the line does not have is not made");
    for (name, value) in [("BeginX", 1.1), ("BeginY", 1.9), ("EndX", 4.002), ("EndY", 7.0)] {
        let mut moved = line((2.5, 4.0), Some(0.9));
        moved.cells.insert(CellName::new(name), cell(value, None));
        assert!(!place.restore(&mut moved), "{name}");
        assert_eq!([number(&moved, "PinX"), number(&moved, "PinY"), number(&moved, "Angle")], [2.5, 4.0, 0.9], "{name}");
    }
    let mut none = line((2.5, 4.0), None);
    none.cells.remove(&CellName::new("BeginX"));
    assert!(!place.restore(&mut none));
}

/// Two records are one but for a rounding, and a record is not the want of one.
#[test]
fn a_record_changes_with_any_of_its_numbers() {
    let place = LinePlace::of(&line((3.0, 1.0), Some(0.5)));
    assert!(LinePlace::unchanged(None, None) && LinePlace::unchanged(place, place));
    assert!(LinePlace::unchanged(place, LinePlace::of(&line((3.0 + 1e-10, 1.0), Some(0.5)))));
    assert!(!LinePlace::unchanged(place, None) && !LinePlace::unchanged(None, place));
    assert!(!LinePlace::unchanged(place, LinePlace::of(&line((3.0, 1.0), Some(0.6)))));
}
