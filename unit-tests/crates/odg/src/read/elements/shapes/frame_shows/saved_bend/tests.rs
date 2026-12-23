use super::*;
use crate::read::elements::shapes::{put, row};
use crate::read::values::cells;
use diacraft_doc::CellName;

/// The section of a bend whose rows are `points`.
fn bend(points: &[(&str, &str)]) -> Arc<Section> {
    let mut section = Section::new("Geometry", Some(0));
    for (i, (x, y)) in points.iter().enumerate() {
        let kind = if i == 0 { "MoveTo" } else { "LineTo" };
        section.rows.push(row(u32::try_from(i + 1).unwrap(), Some(kind), vec![("X", cells::text(x)), ("Y", cells::text(y))]));
    }
    Arc::new(section)
}

/// What the reader makes of a standard connector from (0, 0) to (3, 4), with its path.
fn made(reader: &mut Reader) -> Sheet {
    let mut native = Sheet::default();
    for (name, value) in [("ShapeRouteStyle", "1"), ("ConLineRouteExt", "1"), ("PinX", "1.5"), ("PinY", "2"), ("LocPinY", "0"), ("Height", "0")] {
        put(reader, &mut native, name, cells::text(value)).unwrap();
    }
    for (name, value, formula) in [
        ("Width", "5", "SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"),
        ("Angle", "0.9273", "ATAN2(EndY-BeginY,EndX-BeginX)"),
        ("LocPinX", "2.5", "Width*0.5"),
    ] {
        put(reader, &mut native, name, with_formula(value, formula)).unwrap();
    }
    native.sections.push(bend(&[("0", "0"), ("1", "1"), ("5", "0")]));
    native
}

fn with_formula(value: &str, formula: &str) -> Cell {
    Cell::read(Some(formula), Some(value), None, None, &mut 64)
}

/// Whether the rows DiaCraft's data carries for the connector of [`made`] stay, for a frame of the cells `frame` and with the cells `gone` taken away.
fn stays(frame: &[(&str, Cell)], gone: &[&str]) -> bool {
    let limits = crate::Limits::default();
    let mut reader = Reader::new(&limits);
    let mut native = made(&mut reader);
    // The rows of a box 3 wide and 4 high that the line leaves at its foot: the last one is on the box's own x axis.
    let saved = bend(&[("0", "4"), ("0", "2"), ("3", "2"), ("3", "0")]);
    let mut tier2 =
        Tier2 { sections: vec![Arc::clone(&saved)], gone: gone.iter().map(|name| Gone::Cell((*name).to_owned())).collect(), ..Tier2::default() };
    for (name, cell) in frame {
        tier2.cells.insert(CellName::new(name), cell.clone());
    }
    reconcile_route(&mut reader, (true, false, false), &mut native, &mut tier2).unwrap();
    tier2.sections[0].rows == saved.rows
}

/// **The rows of a line in a box of its own are kept wherever the last one is**: the box is upright, or negative, or its line of ends is not its x axis. The rows are not along the way from begin to end.
#[test]
fn the_rows_of_a_line_in_a_frame_of_its_own_are_never_taken_for_an_old_bend() {
    let upright = [
        ("Width", cells::text("3")),
        ("Height", cells::text("4")),
        ("LocPinX", cells::text("1.5")),
        ("LocPinY", cells::text("2")),
        ("Angle", cells::text("0")),
    ];
    assert!(stays(&upright, &[]), "an upright box");
    for (what, name, cell) in [
        ("a height", "Height", cells::text("4")),
        ("a turn", "Angle", cells::text("0")),
        ("a width below nothing", "Width", cells::text("-5")),
        ("a pin that is not on the line", "LocPinY", cells::text("-1.5")),
        ("a mirror", "FlipY", cells::text("1")),
        ("a formula of its own", "Width", with_formula("3", "GUARD(EndX-BeginX)")),
    ] {
        assert!(stays(&[(name, cell)], &[]), "{what}");
    }
    assert!(stays(&[], &["Angle"]), "a line with no turn is upright");
}

/// **A bend along the ends is still judged by where it ends**: no cell of the frame is carried, or one that says what the reader's says, by its value or by its formula, or the line has no pin at all.
#[test]
fn a_bend_along_the_ends_that_no_longer_reaches_the_end_is_replaced() {
    assert!(!stays(&[], &[]), "the reader's frame");
    assert!(!stays(&[("Width", with_formula("5", "GUARD(5)"))], &[]), "the same width by another formula");
    assert!(
        !stays(&[("LocPinX", with_formula("1.5", "Width*0.5"))], &[]),
        "the reader's formula, with the value the line had before its end was moved"
    );
    assert!(!stays(&[], &["FlipX"]), "a mirror that neither has");
    assert!(!stays(&[], &FRAME_CELLS), "a line with no pin");
}
