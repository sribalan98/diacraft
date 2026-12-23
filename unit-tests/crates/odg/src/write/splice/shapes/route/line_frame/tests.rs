use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Row, Section, Sheet, Value};

use super::{LineFrame, drawn_section, rows_read_back};
use crate::read::Affine;

/// The cells of a connector from (4, 5) to (4, 8) in the frame the reader gives it, straight up the page.
const READ: [(&str, f64, &str); 11] = [
    ("PinX", 4.0, "(BeginX+EndX)/2"),
    ("PinY", 6.5, "(BeginY+EndY)/2"),
    ("Width", 3.0, "SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"),
    ("Height", 0.0, ""),
    ("LocPinX", 1.5, "Width*0.5"),
    ("LocPinY", 0.0, "Height*0.5"),
    ("Angle", std::f64::consts::FRAC_PI_2, "ATAN2(EndY-BeginY,EndX-BeginX)"),
    ("BeginX", 4.0, ""),
    ("BeginY", 5.0, ""),
    ("EndX", 4.0, ""),
    ("EndY", 8.0, ""),
];

/// The same connector in the frame a VSDX file gives it: upright, with no width.
const UPRIGHT: [(&str, f64, &str); 11] = [
    ("PinX", 4.0, "GUARD((BeginX+EndX)/2)"),
    ("PinY", 6.5, "GUARD((BeginY+EndY)/2)"),
    ("Width", 0.0, "GUARD(EndX-BeginX)"),
    ("Height", 3.0, "GUARD(EndY-BeginY)"),
    ("LocPinX", 0.0, "GUARD(Width*0.5)"),
    ("LocPinY", 1.5, "GUARD(Height*0.5)"),
    ("Angle", 0.0, "GUARD(0DA)"),
    ("BeginX", 4.0, ""),
    ("BeginY", 5.0, ""),
    ("EndX", 4.0, ""),
    ("EndY", 8.0, ""),
];

/// A connector's sheet with the cells `cells`: a name, a value and a formula, which is none when it is empty.
fn sheet(cells: &[(&str, f64, &str)]) -> Sheet {
    let mut sheet = Sheet::default();
    for (name, value, formula) in cells {
        let formula = Some(*formula).filter(|f| !f.is_empty());
        sheet.cells.insert(CellName::new(name), Cell::read(formula, Some(&value.to_string()), None, None, &mut 1_000));
    }
    sheet
}

fn near(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9
}

fn section(ix: u32, flags: &[&str], rows: &[&str]) -> Arc<Section> {
    let mut section = Section::new("Geometry", Some(ix));
    for name in flags {
        section.cells.insert(CellName::new(name), Cell::constant(Value::from_text("1")));
    }
    for kind in rows {
        section.rows.push(Arc::new(Row { row_type: Some(Arc::from(*kind)), ..Row::default() }));
    }
    Arc::new(section)
}

/// The same point of the rows is another place on the page in each frame, and the one map of a frame gives the place the frame gives.
#[test]
fn a_point_of_the_rows_is_placed_by_the_frame_the_connector_has() {
    let group = Affine { e: 10.0, f: 20.0, ..Affine::IDENTITY };
    for (cells, on_page) in [(&READ, (3.0, 7.0)), (&UPRIGHT, (6.0, 6.0))] {
        for (outer, by) in [(Affine::IDENTITY, (0.0, 0.0)), (group, (10.0, 20.0))] {
            let frame = LineFrame::of(&sheet(cells), &outer).unwrap();
            let want = (on_page.0 + by.0, on_page.1 + by.1);
            assert!(near(frame.on_page(2.0, 1.0), want), "{:?} against {want:?}", frame.on_page(2.0, 1.0));
            assert!(near(frame.map().apply(2.0, 1.0), want), "{:?} against {want:?}", frame.map().apply(2.0, 1.0));
        }
    }
}

/// The formulas say whose frame it is: values that a move of an end left behind do not, and a pin beside the line is a frame of the connector's own.
#[test]
fn a_frame_of_the_readers_formulas_follows_the_ends() {
    let mut moved = READ;
    (moved[7].1, moved[9].1) = (5.0, 5.0);
    let frame = LineFrame::of(&sheet(&moved), &Affine::IDENTITY).unwrap();
    assert!(near(frame.on_page(2.0, 1.0), (4.0, 7.0)), "{frame:?}");
    let mut beside = READ;
    (beside[3].1, beside[5].1) = (0.5, 0.25);
    let frame = LineFrame::of(&sheet(&beside), &Affine::IDENTITY).unwrap();
    assert!(matches!(frame, LineFrame::Own(_)) && near(frame.on_page(0.0, 0.25), (4.0, 5.0)), "{frame:?}");
    // No frame at all: the ends say it. A turn that is no number is none, and a cell with no value says no frame.
    let ends = sheet(&READ[7..]);
    assert!(near(LineFrame::of(&ends, &Affine::IDENTITY).unwrap().on_page(2.0, 1.0), (3.0, 7.0)));
    assert!(LineFrame::of(&Sheet::default(), &Affine::IDENTITY).is_none());
    let mut broken = sheet(&UPRIGHT);
    broken.cells.insert(CellName::new("Angle"), Cell::constant(Value::from_text("Nothing")));
    let of = |sheet: &Sheet| format!("{:?}", LineFrame::of(sheet, &Affine::IDENTITY).unwrap());
    assert_eq!(of(&broken), of(&sheet(&UPRIGHT)));
    broken.cells.insert(CellName::new("Angle"), Cell::default());
    assert!(LineFrame::of(&broken, &Affine::IDENTITY).is_none());
}

/// The route is the one section that draws a line. The reader gives back the rows of one that is alone, is section 0 and is in the reader's frame.
#[test]
fn the_route_is_the_one_section_that_draws_a_line() {
    let lines = ["MoveTo", "LineTo"];
    let ix_of = |sections: Vec<Arc<Section>>| {
        let mut sheet = sheet(&READ);
        sheet.sections = sections;
        (drawn_section(&sheet).map(|s| s.ix), rows_read_back(&sheet))
    };
    assert_eq!(ix_of(vec![section(0, &[], &lines)]), (Some(Some(0)), true));
    assert_eq!(ix_of(vec![section(0, &["NoShow"], &lines), section(1, &[], &lines)]), (Some(Some(1)), false));
    assert_eq!(ix_of(vec![section(0, &[], &lines), section(1, &["NoLine"], &lines)]), (Some(Some(0)), false));
    assert_eq!(ix_of(vec![section(1, &[], &lines)]), (Some(Some(1)), false));
    assert_eq!(ix_of(vec![section(0, &[], &lines), section(1, &[], &lines)]), (None, false), "two lines are no route");
    assert_eq!(ix_of(vec![section(0, &[], &["MoveTo"])]).0, None, "a move draws nothing");
    let mut upright = sheet(&UPRIGHT);
    upright.sections = vec![section(0, &[], &lines)];
    assert!(!rows_read_back(&upright), "the reader makes another frame");
}
