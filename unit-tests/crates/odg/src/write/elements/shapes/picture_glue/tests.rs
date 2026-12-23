use std::sync::Arc;

use diacraft_doc::{Cell, CellName, ForeignData, Media, Owner, Row, Section, Shape, ShapeRef, ShapeType, Value};

use super::of;
use crate::read::Affine;
use crate::write::changes::compare::{Anchor, NewShape};
use crate::write::elements::own::PageTurn;

fn number(v: f64) -> Cell {
    Cell::constant(Value::from_number(v).unwrap())
}

/// A shape 4 by 2 with a point at each of `at`, the row numbers as given; a picture when `picture`.
fn shape(picture: bool, at: &[(u32, f64, f64)]) -> NewShape {
    let mut shape = Shape::new(1);
    if picture {
        shape.kind = ShapeType::Foreign;
        let media = Media { part: Arc::from("a.png"), content_type: Arc::from("image/png"), bytes: Arc::from(&b"x"[..]) };
        shape.foreign = Some(Arc::new(ForeignData { picture: Some(Arc::new(media)), ..ForeignData::default() }));
    }
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, v) in [("PinX", 2.0), ("PinY", 1.0), ("Width", 4.0), ("Height", 2.0), ("LocPinX", 2.0), ("LocPinY", 1.0)] {
        sheet.cells.insert(CellName::new(name), number(v));
    }
    let mut section = Section::new("Connection", None);
    for (ix, x, y) in at {
        let mut row = Row { ix: Some(*ix), ..Row::default() };
        row.cells.insert(CellName::new("X"), number(*x));
        row.cells.insert(CellName::new("Y"), number(*y));
        section.rows.push(Arc::new(row));
    }
    sheet.sections.push(Arc::new(section));
    NewShape {
        shape: Arc::new(shape),
        after: Anchor::First,
        parent: None,
        in_group: None,
        outer: Affine::IDENTITY,
        outer_turn: PageTurn::NONE,
        at: ShapeRef::top(Owner::Page(0), 0),
    }
}

/// Where the points are, as shares of the frame.
fn shares(n: &NewShape) -> Option<Vec<(f64, f64)>> {
    of(n, false).map(|(points, _)| points.iter().map(|p| (p.x, p.y)).collect())
}

#[test]
fn a_picture_says_every_row_of_its_own() {
    assert_eq!(shares(&shape(true, &[(0, 1.0, 0.5), (1, 4.0, 2.0)])), Some(vec![(0.25, 0.25), (1.0, 1.0)]));
}

#[test]
fn a_shape_that_is_no_picture_and_rows_no_element_can_say_give_none() {
    assert_eq!(shares(&shape(false, &[(0, 1.0, 0.5)])), None);
    assert_eq!(shares(&shape(true, &[(0, 1.0, 0.5), (2, 4.0, 2.0)])), None, "a row is missing");
    assert_eq!(shares(&shape(true, &[(0, f64::from(u32::MAX) * 1.0e9, 0.5)])), None, "a place past what a length may be");
}
