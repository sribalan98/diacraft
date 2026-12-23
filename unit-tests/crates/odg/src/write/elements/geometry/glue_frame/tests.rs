use super::super::*;
use crate::write::elements::geometry::tests::*;
use diacraft_doc::{CellName, Value};

/// **A point of a turned or mirrored shape is written in the page's axes**, from the box the shape takes up on the page: a frame 3 by 2 inches turned a quarter turn
/// takes up 2 by 3, and its top middle (the way out up) is on the page's left side, at the middle, going left; mirrored top to bottom, the same top middle is the page's bottom,
/// going down. The shape's way out follows.
#[test]
fn a_point_of_a_turned_or_mirrored_shape_is_written_in_the_pages_axes() {
    let turned = |degrees: f64, flip: (bool, bool), boxed| GlueFrame {
        place: crate::read::Place { angle: degrees.to_radians(), flip, boxed },
        size: (3.0, 2.0),
    };
    let top = GluePoint { x: 0.5, y: 1.0, way: Some((0.0, 1.0)) };
    let quarter = glue_point_attributes(4, &top, &turned(90.0, (false, false), crate::read::Boxed::Frame)).unwrap();
    assert_eq!(
        [quarter[1].1.as_str(), quarter[2].1.as_str(), quarter[3].1.as_str()],
        ["-5cm", "0cm", "left"],
        "the top middle of a frame turned a quarter turn counterclockwise is the middle of the page's left side"
    );
    let half = glue_point_attributes(4, &top, &turned(180.0, (false, false), crate::read::Boxed::Frame)).unwrap();
    assert_eq!(
        [half[1].1.as_str(), half[2].1.as_str(), half[3].1.as_str()],
        ["0cm", "5cm", "down"],
        "turned half a turn it is the page's bottom middle"
    );
    let mirrored = glue_point_attributes(4, &top, &turned(0.0, (false, true), crate::read::Boxed::Frame)).unwrap();
    assert_eq!(
        [mirrored[1].1.as_str(), mirrored[2].1.as_str(), mirrored[3].1.as_str()],
        ["0cm", "5cm", "down"],
        "mirrored top to bottom the top middle is the bottom"
    );
    let side = GluePoint { x: 1.0, y: 0.5, way: Some((1.0, 0.0)) };
    let slanted = glue_point_attributes(4, &side, &turned(30.0, (false, false), crate::read::Boxed::Frame)).unwrap();
    // The box of a 3 by 2 frame turned 30 degrees is (3 cos 30 + 2 sin 30) by (3 sin 30 + 2 cos 30); the right middle is 1.5 along the turned x axis from the centre.
    let (c, s) = (30.0_f64.to_radians().cos(), 30.0_f64.to_radians().sin());
    let (bw, bh) = (3.0 * c + 2.0 * s, 3.0 * s + 2.0 * c);
    let want = (10.0 * 1.5 * c / bw, -10.0 * 1.5 * s / bh);
    let got = (slanted[1].1.trim_end_matches("cm").parse::<f64>().unwrap(), slanted[2].1.trim_end_matches("cm").parse::<f64>().unwrap());
    assert!((got.0 - want.0).abs() < 1e-5 && (got.1 - want.1).abs() < 1e-5, "{got:?} against {want:?}");
    assert_eq!(slanted[3].1, "auto", "a way out turned 30 degrees is along no axis of the page");
    // A whole ellipse's box is its own extent, tighter than its frame's.
    let ellipse = glue_point_attributes(4, &side, &turned(30.0, (false, false), crate::read::Boxed::Ellipse)).unwrap();
    let (ew, eh) = ((3.0 * c).hypot(2.0 * s), (3.0 * s).hypot(2.0 * c));
    let want = (10.0 * 1.5 * c / ew, -10.0 * 1.5 * s / eh);
    let got = (ellipse[1].1.trim_end_matches("cm").parse::<f64>().unwrap(), ellipse[2].1.trim_end_matches("cm").parse::<f64>().unwrap());
    assert!((got.0 - want.0).abs() < 1e-5 && (got.1 - want.1).abs() < 1e-5, "{got:?} against {want:?}");
    // A shape whose glue points are read in its own frame (an arc) is written there whatever its turn.
    let own = glue_point_attributes(4, &side, &turned(30.0, (true, false), crate::read::Boxed::Own)).unwrap();
    assert_eq!([own[1].1.as_str(), own[2].1.as_str(), own[3].1.as_str()], ["5cm", "0cm", "right"]);
}

/// The frame of a sheet: its size must be a length above 0, and its turn and mirrors are its cells'.
#[test]
fn the_glue_frame_of_a_sheet_is_its_size_turn_and_mirrors() {
    let mut sheet = with_points(&[(("1", None), ("1", None), (0.0, 1.0))]);
    for (name, v) in [("Angle", "0.5"), ("FlipX", "1"), ("FlipY", "0")] {
        sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text(v)));
    }
    let frame = GlueFrame::of(&sheet, crate::read::Boxed::Frame).unwrap();
    assert_eq!((frame.size, frame.place.angle, frame.place.flip), ((2.0, 1.0), 0.5, (true, false)));
    assert!(frame.turned());
    let plain = with_points(&[(("1", None), ("1", None), (0.0, 1.0))]);
    assert!(!GlueFrame::of(&plain, crate::read::Boxed::Frame).unwrap().turned());
    sheet.cells.insert(CellName::new("Width"), Cell::constant(Value::from_text("0")));
    assert!(GlueFrame::of(&sheet, crate::read::Boxed::Frame).is_none(), "no width, no box");
}
