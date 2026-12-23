use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Row, Section, Sheet};

use super::super::own::{self, cell_number};
use super::{LEAST_SIDE, backward, drawn_sheet, is_backward};
use crate::read::Affine;

const LINE: [(&str, &[(&str, f64)]); 2] = [("MoveTo", &[("X", 0.0), ("Y", 0.0)]), ("LineTo", &[("X", -3.0), ("Y", -1.0)])];

fn cell(value: f64) -> Cell {
    Cell::read(None, Some(&value.to_string()), None, None, &mut 1_000)
}

/// A sheet with the cells `cells` and one `Geometry` section of the rows `rows`: the type of each and its cells.
fn sheet(cells: &[(&str, f64)], rows: &[(&str, &[(&str, f64)])]) -> Sheet {
    let mut sheet = Sheet::default();
    for (name, value) in cells {
        sheet.cells.insert(CellName::new(name), cell(*value));
    }
    let mut section = Section::new("Geometry", Some(0));
    for (kind, cells) in rows {
        let mut row = Row { row_type: Some(Arc::from(*kind)), ..Row::default() };
        for (name, value) in *cells {
            row.cells.insert(CellName::new(name), cell(*value));
        }
        section.rows.push(Arc::new(row));
    }
    sheet.sections.push(Arc::new(section));
    sheet
}

/// The number the cell `name` of the row `row` of the section `section` holds.
fn at(sheet: &Sheet, section: usize, row: usize, name: &str) -> f64 {
    sheet.sections[section].rows.get(row).unwrap().cells.get(name).unwrap().value.as_ref().unwrap().number().unwrap()
}

/// Where the point (`x`, `y`) of the frame of `sheet` is on the page.
fn on_page(sheet: &Sheet, x: f64, y: f64) -> (f64, f64) {
    own::local_to_parent(sheet).unwrap().apply(x, y)
}

#[track_caller]
fn assert_near(a: (f64, f64), b: (f64, f64), what: &str) {
    assert!((a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9, "{what}: {a:?} against {b:?}");
}

/// A shape whose sides are above 0 is written from its own sheet, whatever it holds.
#[test]
fn a_frame_with_sides_above_0_is_the_sheet_itself() {
    let own = sheet(&[("Width", 3.0), ("Height", 1.0), ("LocPinX", 1.5), ("LocPinY", 0.5)], &LINE);
    assert!(matches!(drawn_sheet(&own, LEAST_SIDE), Some(std::borrow::Cow::Borrowed(same)) if std::ptr::eq(same, &own)));
    assert!(!is_backward(&own) && backward(&own).is_none());
}

/// Every point of the outline, the connection points and the text block are where they were on the page, for a turned and flipped shape with both sides below 0; the sides are their lengths, and the middle
/// stays.
#[test]
fn a_negative_frame_is_drawn_at_its_lengths_with_every_point_where_it_was() {
    for (angle, flip_x, flip_y) in [(0.0, 0.0, 0.0), (0.7, 0.0, 0.0), (-2.0, 1.0, 0.0), (1.0, 1.0, 1.0)] {
        let mut own = sheet(
            &[
                ("PinX", 4.0),
                ("PinY", 6.0),
                ("Width", -3.0),
                ("Height", -1.0),
                ("LocPinX", -0.75),
                ("LocPinY", 0.0),
                ("Angle", angle),
                ("FlipX", flip_x),
                ("FlipY", flip_y),
                ("TxtPinX", -1.0),
                ("TxtPinY", -0.5),
                ("TxtWidth", -3.0),
                ("TxtHeight", 0.4),
                ("TxtLocPinX", -1.5),
                ("TxtLocPinY", 0.2),
            ],
            &[LINE[0], LINE[1], ("EllipticalArcTo", &[("X", -1.0), ("Y", -0.5), ("A", -2.0), ("B", 0.25), ("C", 0.3), ("D", 1.0)])],
        );
        let mut points = Section::new("Connection", None);
        let mut row = Row { ix: Some(0), ..Row::default() };
        row.cells.insert(CellName::new("X"), cell(-3.0));
        row.cells.insert(CellName::new("Y"), cell(-0.25));
        points.rows.push(Arc::new(row));
        own.sections.push(Arc::new(points));
        assert!(is_backward(&own));
        let drawn = backward(&own).unwrap();
        assert_eq!((cell_number(&drawn, "Width"), cell_number(&drawn, "Height")), (Some(3.0), Some(1.0)));
        let middle = |s: &Sheet| own::pose_2d(s, &Affine::IDENTITY).unwrap().centre;
        assert_near(middle(&own), middle(&drawn), "the middle");
        for (section, row, x, y) in [(0, 0, "X", "Y"), (0, 1, "X", "Y"), (0, 2, "X", "Y"), (0, 2, "A", "B"), (1, 0, "X", "Y")] {
            let place = |s: &Sheet| on_page(s, at(s, section, row, x), at(s, section, row, y));
            assert_near(place(&own), place(&drawn), "a point");
        }
        // An arc's own turn and the ratio of its axes are no coordinates.
        assert_eq!((at(&drawn, 0, 2, "C"), at(&drawn, 0, 2, "D")), (0.3, 1.0));
        let number = |s: &Sheet, name: &str| cell_number(s, name).unwrap();
        assert_near(on_page(&own, -1.0, -0.5), on_page(&drawn, number(&drawn, "TxtPinX"), number(&drawn, "TxtPinY")), "the text block's pin");
        assert_eq!((number(&drawn, "TxtWidth"), number(&drawn, "TxtLocPinX")), (3.0, 1.5), "a text block as wide as the frame is one still");
        assert_eq!((number(&drawn, "TxtHeight"), number(&drawn, "TxtLocPinY")), (0.4, 0.2), "a side of the block above 0 stays");
    }
}

/// The rows whose points are shares of the frame.
#[test]
fn the_shares_of_a_negative_side_count_from_its_other_end() {
    let own = sheet(
        &[("Width", -2.0), ("Height", 1.0), ("LocPinX", -1.0), ("LocPinY", 0.5)],
        &[("RelMoveTo", &[("X", 0.0), ("Y", 0.0)]), ("RelLineTo", &[("X", 0.25), ("Y", 1.0)])],
    );
    let drawn = backward(&own).unwrap();
    assert_eq!([at(&drawn, 0, 0, "X"), at(&drawn, 0, 0, "Y"), at(&drawn, 0, 1, "X"), at(&drawn, 0, 1, "Y")], [1.0, 0.0, 0.75, 1.0]);
}

/// A side of 0 is as long as the caller asks, with its points at the middle; a plain shape keeps it.
#[test]
fn a_side_of_0_has_the_least_length_asked_for() {
    let own = sheet(&[("Width", 3.0), ("Height", 0.0), ("LocPinX", 1.5), ("LocPinY", 0.0)], &[("MoveTo", &[("X", 0.0), ("Y", 0.0)])]);
    let drawn = drawn_sheet(&own, LEAST_SIDE).unwrap();
    assert_eq!((cell_number(&drawn, "Height"), cell_number(&drawn, "LocPinY")), (Some(LEAST_SIDE), Some(LEAST_SIDE / 2.0)));
    assert_eq!((at(&drawn, 0, 0, "X"), at(&drawn, 0, 0, "Y")), (0.0, LEAST_SIDE / 2.0));
    assert!(backward(&own).is_none(), "a side of 0 is none below it");
    // Beside a side below 0 it stays 0.
    let own = sheet(&[("Width", -3.0), ("Height", 0.0), ("LocPinX", -1.5), ("LocPinY", 0.0)], &LINE);
    let drawn = backward(&own).unwrap();
    assert_eq!((cell_number(&drawn, "Width"), cell_number(&drawn, "Height")), (Some(3.0), Some(0.0)));
    assert_eq!((at(&drawn, 0, 1, "X"), at(&drawn, 0, 1, "Y")), (0.0, -1.0));
}

/// An outline whose points cannot be moved is left out whole, connection points that are no numbers stay as they are, a side that is no number is one of 0, and a frame with a side of no value is none.
#[test]
fn what_cannot_be_moved_is_left_out_or_left_as_it_is() {
    let cells = [("Width", -3.0), ("Height", 1.0), ("LocPinX", -1.5), ("LocPinY", 0.5)];
    for row in [("NURBSTo", &[("X", 1.0), ("Y", 1.0)][..]), ("PolylineTo", &[("X", 1.0), ("Y", 1.0)]), ("LineTo", &[("X", 1.0)])] {
        let drawn = backward(&sheet(&cells, &[LINE[0], row])).unwrap();
        assert!(drawn.sections.is_empty(), "{row:?}");
    }
    let mut own = sheet(&cells, &LINE);
    let mut points = Section::new("Connection", None);
    points.rows.push(Arc::new(Row::default()));
    own.sections.push(Arc::new(points));
    let drawn = backward(&own).unwrap();
    assert_eq!(drawn.sections.len(), 2);
    assert!(Arc::ptr_eq(&drawn.sections[1], &own.sections[1]));
    let mut text = sheet(&cells, &LINE);
    text.cells.insert(CellName::new("Height"), Cell::read(None, Some("tall"), None, None, &mut 1_000));
    let drawn = drawn_sheet(&text, LEAST_SIDE).unwrap();
    assert_eq!((cell_number(&drawn, "Width"), cell_number(&drawn, "Height")), (Some(3.0), Some(LEAST_SIDE)));
    text.cells.insert(CellName::new("Height"), Cell::default());
    assert!(drawn_sheet(&text, LEAST_SIDE).is_none() && backward(&text).is_none());
}
