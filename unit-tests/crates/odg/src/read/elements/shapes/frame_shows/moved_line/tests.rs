use diacraft_doc::{Cell, CellName, Value};

use super::*;
use crate::read::elements::shapes::row;

fn number(v: f64) -> Cell {
    Cell::constant(Value::from_number(v).unwrap())
}

/// The section of the rows `points`.
fn route_of(points: &[Point]) -> Arc<Section> {
    let mut section = Section::new("Geometry", Some(0));
    for (i, (x, y)) in points.iter().enumerate() {
        let kind = if i == 0 { "MoveTo" } else { "LineTo" };
        section.rows.push(row(u32::try_from(i + 1).unwrap(), Some(kind), vec![("X", number(*x)), ("Y", number(*y))]));
    }
    Arc::new(section)
}

/// What the reader makes of a connector whose path is `path` on the page and whose ends are `ends`.
fn markup(path: &[Point], ends: (Point, Point)) -> Sheet {
    let ((bx, by), (ex, ey)) = ends;
    let (length, turn) = ((ex - bx).hypot(ey - by), (ey - by).atan2(ex - bx));
    let mut sheet = Sheet::default();
    for (name, value, formula) in [
        ("PinX", (bx + ex) / 2.0, "(BeginX+EndX)/2"),
        ("PinY", (by + ey) / 2.0, "(BeginY+EndY)/2"),
        ("Width", length, "SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"),
        ("Angle", turn, "ATAN2(EndY-BeginY,EndX-BeginX)"),
        ("LocPinX", length / 2.0, "Width*0.5"),
        ("LocPinY", 0.0, "Height*0.5"),
    ] {
        sheet.cells.insert(CellName::new(name), Cell::with_formula(formula, Value::from_number(value)));
    }
    for (name, value) in [("Height", 0.0), ("BeginX", bx), ("BeginY", by), ("EndX", ex), ("EndY", ey)] {
        sheet.cells.insert(CellName::new(name), number(value));
    }
    let (sin, cos) = turn.sin_cos();
    let along: Vec<Point> = path.iter().map(|(x, y)| (x - bx, y - by)).map(|(dx, dy)| (dx * cos + dy * sin, dy * cos - dx * sin)).collect();
    sheet.sections.push(route_of(&along));
    sheet
}

/// The data of a line from (4, 5) to (6, 8) in an upright box, by way of (4, 8).
fn upright() -> Tier2 {
    let mut tier2 =
        Tier2 { sections: vec![route_of(&[(0.0, 0.0), (0.0, 3.0), (2.0, 3.0)])], gone: vec![Gone::Cell("Angle".to_owned())], ..Tier2::default() };
    for (name, value) in [("PinX", 5.0), ("PinY", 6.5), ("Width", 2.0), ("Height", 3.0), ("LocPinX", 1.0), ("LocPinY", 1.5), ("TxtPinX", 0.25)] {
        tier2.cells.insert(CellName::new(name), number(value));
    }
    tier2
}

/// Whether the path was taken for the data `tier2`, and the sheet of the markup after it.
fn taken(tier2: &mut Tier2, path: &[Point], ends: (Point, Point)) -> (bool, Sheet) {
    let limits = crate::Limits::default();
    let mut reader = Reader::new(&limits);
    let mut native = markup(path, ends);
    (take_the_path(&mut reader, &mut native, tier2, true).unwrap(), native)
}

/// **A line that nobody moved keeps its data**, and so does one whose path the file has another way between the same ends, and one whose path does not run from its begin to its end, which tells nothing.
#[test]
fn a_line_whose_rows_end_where_the_path_does_keeps_its_frame() {
    let ends = ((4.0, 5.0), (6.0, 8.0));
    for (what, path, ends) in [
        ("as it was", vec![(4.0, 5.0), (4.0, 8.0), (6.0, 8.0)], ends),
        ("another way", vec![(4.0, 5.0), (5.0, 5.0), (5.0, 8.0), (6.0, 8.0)], ends),
        ("on the grid of the file", vec![(4.0003, 5.0), (4.0, 8.0), (6.0, 7.9997)], ends),
        ("a path that stops short", vec![(4.0, 5.0), (4.0, 8.0), (5.0, 8.0)], ((4.0, 5.0), (7.0, 8.0))),
    ] {
        let mut tier2 = upright();
        assert!(!taken(&mut tier2, &path, ends).0, "{what}");
        assert_eq!(tier2, upright(), "{what}");
    }
}

/// **A line that another program moved is its path**, in the frame of its ends: the frame and the place of the words in the data are gone, and the words are level.
#[test]
fn a_line_that_another_program_moved_takes_the_path_of_the_file() {
    for ends in [((4.0, 5.0), (7.0, 8.0)), ((3.0, 4.0), (6.0, 8.0)), ((5.0, 6.0), (7.0, 9.0))] {
        let mut tier2 = upright();
        let (begin, end) = ends;
        let (moved, native) = taken(&mut tier2, &[begin, end], ends);
        assert!(moved, "{ends:?}");
        assert!(tier2.cells.is_empty() && tier2.gone.is_empty(), "{ends:?}: {tier2:?}");
        assert_eq!(tier2.sections[0].rows, native.sections[0].rows, "{ends:?}");
        let angle = |name: &str| number_of(&native, name).unwrap();
        assert!((angle("TxtAngle") + angle("Angle")).abs() < 1e-9, "{ends:?}");
    }
}

/// The rows that its master has past those of the path are deleted, so that they do not come back; a line of no master has none to delete.
#[test]
fn the_rows_of_the_master_past_the_path_are_deleted() {
    for (master, want) in [(Some(4), vec![(Some(1), false), (Some(2), false), (Some(3), true)]), (None, vec![(Some(1), false), (Some(2), false)])] {
        let mut tier2 = Tier2 { master, ..upright() };
        assert!(taken(&mut tier2, &[(4.0, 5.0), (7.0, 8.0)], ((4.0, 5.0), (7.0, 8.0))).0);
        let rows: Vec<_> = tier2.sections[0].rows.iter().map(|row| (row.ix, row.del)).collect();
        assert_eq!(rows, want, "{master:?}");
    }
}
