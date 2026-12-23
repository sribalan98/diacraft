//! The title of a swimlane and the connection points of a shape that is turned or flipped: the header is the text
//! block, a title that does not wrap begins and ends with its header, and a group, which has no flip cell, has its title and its points where the outline has them.

use std::sync::Arc;

use diacraft_doc::{Shape, ShapeType, Value};
use diacraft_mxfile::Read;

use crate::model::mapping_vectors::shapes_model::{S, only, read_cells, top, vtx};

/// What a cell of the text block holds: its formula and its number.
type Pin = (Option<&'static str>, f64);

#[test]
fn the_title_of_a_swimlane_stands_in_its_header_whichever_way_the_shape_is_turned() {
    let mut outside = Vec::new();
    for direction in ["east", "south", "west", "north"] {
        let style = format!("swimlane;startSize=30;direction={direction};");
        let lane = only(&read_cells(&vtx("s", "1", &style, 40.0, 40.0, 200.0, 120.0).replace("value=\"\"", "value=\"Sales\"")));
        let header = S(&lane).geo()[0].draw();
        let (x, y) = (S(&lane).n("TxtPinX") / S(&lane).n("Width"), 1.0 - S(&lane).n("TxtPinY") / S(&lane).n("Height"));
        let within = |at: f64, side: fn(&(f64, f64)) -> f64| {
            let sides = header.iter().map(side);
            sides.clone().fold(f64::MAX, f64::min) <= at && at <= sides.fold(f64::MIN, f64::max)
        };
        if !(within(x, |p| p.0) && within(y, |p| p.1)) {
            outside.push(format!("{direction}: the title at ({x}, {y}) of the box, the header {header:?}"));
        }
    }
    assert!(outside.is_empty(), "titles outside their headers: {outside:#?}");
}

/// A lane of `style` in a box of `w` by `h` px at (100, 100) with the title `title`, holding a box of 60 by 30 px when `child`.
fn lane(style: &str, (w, h): (f64, f64), title: &str, child: bool) -> Arc<Shape> {
    let mut cells = vtx("s", "1", style, 100.0, 100.0, w, h).replace("value=\"\"", &format!("value=\"{title}\""));
    if child {
        cells.push_str(&vtx("c", "s", "rounded=0;", 20.0, 40.0, 60.0, 30.0));
    }
    let shape = only(&read_cells(&cells));
    assert_eq!(shape.kind == ShapeType::Group, child, "{style}: a lane with a child is a group");
    shape
}

/// What differs between the cell `name` of `shape` and `want`.
fn differs(shape: &Shape, name: &str, want: Pin) -> Option<String> {
    let got = (S(shape).f(name), S(shape).o(name).unwrap_or(0.0));
    let same = got.0.as_deref() == want.0 && (got.1 - want.1).abs() < 1e-6;
    (!same).then(|| format!("{name} is {got:?}, not {want:?}"))
}

/// The turn of the title of `shape`, in degrees.
fn title_turn(shape: &Shape) -> f64 {
    S(shape).o("TxtAngle").unwrap_or(0.0).to_degrees()
}

#[test]
fn the_title_of_a_flipped_lane_that_holds_a_child_goes_with_its_header() {
    // The lane with its header at the left and no flip, at the right, and at the top and at the bottom: the pins across and the pins along the header.
    let at_left: [(&str, Pin); 2] = [("TxtPinX", (None, 0.15)), ("TxtPinY", (Some("Height*0.5"), 0.5))];
    let at_right: [(&str, Pin); 2] = [("TxtPinX", (Some("Width-0.15"), 2.85)), ("TxtPinY", (Some("Height*0.5"), 0.5))];
    let at_top: [(&str, Pin); 2] = [("TxtPinX", (Some("Width*0.5"), 1.5)), ("TxtPinY", (Some("Height-0.15"), 0.85))];
    let at_bottom: [(&str, Pin); 2] = [("TxtPinX", (Some("Width*0.5"), 1.5)), ("TxtPinY", (None, 0.15))];
    let down_the_side = "swimlane;horizontal=0;startSize=30;html=1;whiteSpace=wrap;";
    let across_the_top = "swimlane;startSize=30;html=1;whiteSpace=wrap;";
    let cases = [
        (format!("{down_the_side}flipH=1;"), at_right, 90.0),
        (format!("{down_the_side}flipH=1;flipV=1;"), at_right, 90.0),
        (format!("{down_the_side}flipV=1;"), at_left, 90.0),
        (format!("{across_the_top}flipV=1;"), at_bottom, 0.0),
        (format!("{across_the_top}flipH=1;"), at_top, 0.0),
    ];
    let mut wrong = Vec::new();
    for (style, pins, turn) in cases {
        let group = lane(&style, (300.0, 100.0), "Group lane", true);
        for flip in ["FlipX", "FlipY"] {
            assert!(!S(&group).has(flip), "{style}: a group holds no {flip}");
        }
        let (width, height) = if turn == 90.0 { ((Some("Height"), 1.0), (None, 0.3)) } else { ((Some("Width"), 3.0), (None, 0.3)) };
        let others: [(&str, Pin); 2] = [("TxtWidth", width), ("TxtHeight", height)];
        for (name, want) in pins.into_iter().chain(others) {
            wrong.extend(differs(&group, name, want).map(|d| format!("{style}: {d}")));
        }
        if (title_turn(&group) - turn).abs() > 1e-6 {
            wrong.push(format!("{style}: the title turns {} degrees, not {turn}", title_turn(&group)));
        }
    }
    assert!(wrong.is_empty(), "titles not with their headers: {wrong:#?}");
}

#[test]
fn a_flipped_lane_with_no_child_keeps_its_flip_cell_and_the_pins_of_the_lane_without_it() {
    let lane = lane("swimlane;horizontal=0;startSize=30;html=1;whiteSpace=wrap;flipH=1;", (300.0, 100.0), "Group lane", false);
    assert_eq!(S(&lane).o("FlipX"), Some(1.0));
    assert_eq!(differs(&lane, "TxtPinX", (None, 0.15)), None);
    assert!(
        (title_turn(&lane) + 90.0).abs() < 1e-6,
        "one flip turns the title the other way, so that it reads from bottom to top: {}",
        title_turn(&lane)
    );
}

#[test]
fn a_title_that_does_not_wrap_begins_or_ends_with_its_header_as_it_is_aligned() {
    const TITLE: &str = "A title that is much longer than its short header";
    const AT_LEFT: Pin = (None, 0.0);
    let (width, half, whole): (Pin, Pin, Pin) = ((Some("Width"), 1.0), (Some("Width*0.5"), 0.5), (Some("Height"), 1.0));
    let (start, end, middle): (Pin, Pin, Pin) = ((None, 0.0), (Some("TxtWidth"), 1.0), (Some("TxtWidth*0.5"), 0.5));
    // The keys, the pin along the header by its cell, and the block's own pin along it.
    let level: [(&str, Pin, Pin); 4] =
        [("align=left;", AT_LEFT, start), ("align=right;", width, end), ("align=center;", half, middle), ("align=left;flipH=1;", width, start)];
    let turned: [(&str, Pin, Pin); 3] =
        [("horizontal=0;align=left;", AT_LEFT, start), ("horizontal=0;align=right;", whole, end), ("horizontal=0;align=left;flipV=1;", whole, start)];
    let mut wrong = Vec::new();
    let mut check = |keys: &str, child: bool, along: (&str, Pin), across: (&str, Pin), own: Pin, wide: &str| {
        let style = format!("swimlane;startSize=30;html=1;{keys}");
        let shape = lane(&style, (100.0, 100.0), TITLE, child);
        let cells = [along, across, ("TxtLocPinX", own), ("TxtHeight", (None, 0.3)), ("TxtLocPinY", (Some("TxtHeight*0.5"), 0.15))];
        for (name, want) in cells {
            wrong.extend(differs(&shape, name, want).map(|d| format!("{style} child {child}: {d}")));
        }
        if S(&shape).f("TxtWidth").as_deref() != Some(wide) {
            wrong.push(format!("{style} child {child}: TxtWidth is {:?}, not {wide}", S(&shape).f("TxtWidth")));
        }
    };
    let top_across: Pin = (Some("Height-0.15"), 0.85);
    let left_across: Pin = (None, 0.15);
    for (keys, along, own) in level {
        check(keys, false, ("TxtPinX", along), ("TxtPinY", top_across), own, "MAX(Width,TEXTWIDTH(TheText))");
    }
    for (keys, along, own) in turned {
        check(keys, false, ("TxtPinY", along), ("TxtPinX", left_across), own, "MAX(Height,TEXTWIDTH(TheText))");
    }
    // A group holds no flip cell: its title is that of the lane with no flip, but for the side the header has gone to.
    check("align=left;flipH=1;", true, ("TxtPinX", AT_LEFT), ("TxtPinY", top_across), start, "MAX(Width,TEXTWIDTH(TheText))");
    check("horizontal=0;align=left;flipV=1;", true, ("TxtPinY", AT_LEFT), ("TxtPinX", left_across), start, "MAX(Height,TEXTWIDTH(TheText))");
    check("align=left;flipV=1;", true, ("TxtPinX", AT_LEFT), ("TxtPinY", (None, 0.15)), start, "MAX(Width,TEXTWIDTH(TheText))");
    check("align=left;whiteSpace=wrap;", false, ("TxtPinX", half), ("TxtPinY", top_across), middle, "Width");
    check("horizontal=0;align=right;whiteSpace=wrap;", false, ("TxtPinY", (Some("Height*0.5"), 0.5)), ("TxtPinX", left_across), middle, "Height");
    assert!(wrong.is_empty(), "titles not aligned to their headers: {wrong:#?}");
}

/// A connector from the shape `s`, fixed at the shares of the style `exit`, to a free point.
fn from_shape(exit: &str) -> String {
    format!(
        "<mxCell id=\"e\" value=\"\" style=\"{exit}exitPerimeter=0;\" edge=\"1\" parent=\"1\" source=\"s\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"600\" y=\"600\" as=\"targetPoint\"/></mxGeometry></mxCell>"
    )
}

/// The page of the shape of `style` (200 by 100 px at (100, 100), with a box in it when `child`) and a connector from it.
fn joined(style: &str, (w, h): (f64, f64), child: bool, exit: &str) -> Read {
    let mut cells = vtx("s", "1", style, 100.0, 100.0, w, h);
    if child {
        cells.push_str(&vtx("c", "s", "rounded=0;", 70.0, 35.0, 60.0, 30.0));
    }
    cells.push_str(&from_shape(exit));
    read_cells(&cells)
}

/// Where the connector of `read` begins, in inches.
fn begins(read: &Read) -> (f64, f64) {
    let connector = top(read).into_iter().find(|s| S(s).has("BeginX")).expect("the connector");
    (S(&connector).n("BeginX"), S(&connector).n("BeginY"))
}

/// The connection rows of the first shape of `read`, as numbers.
fn rows_of(read: &Read) -> Vec<(f64, f64)> {
    let shape = top(read)[0].clone();
    let section = shape.sheet.sections.iter().find(|s| s.name.as_str() == "Connection").expect("its connection rows");
    let number = |row: &diacraft_doc::Row, c: &str| row.cells.get(c).and_then(|c| c.value.as_ref()).and_then(Value::number).unwrap_or(f64::NAN);
    section.rows.iter().map(|row| (number(row, "X"), number(row, "Y"))).collect()
}

#[test]
fn the_connection_points_of_a_flipped_group_are_mirrored_with_its_outline() {
    // The end fixed at the left side of a shape flipped from left to right is at its right side, and one fixed at the top of a shape flipped from top to bottom is at its bottom.
    let cases = [
        ("ellipse;flipH=1;", "exitX=0;exitY=0.5;", (3.0, 9.5)),
        ("ellipse;flipV=1;", "exitX=0.5;exitY=0;", (2.0, 9.0)),
        ("ellipse;flipH=1;", "exitX=0;exitY=0.5;exitDx=10;exitDy=0;", (2.9, 9.5)),
        ("ellipse;flipV=1;", "exitX=0.5;exitY=0;exitDx=0;exitDy=10;", (2.0, 9.1)),
    ];
    let mut wrong = Vec::new();
    for (style, exit, want) in cases {
        for child in [false, true] {
            let got = begins(&joined(style, (200.0, 100.0), child, exit));
            if (got.0 - want.0).abs() > 1e-6 || (got.1 - want.1).abs() > 1e-6 {
                wrong.push(format!("{style} {exit} child {child}: the connector begins at {got:?}, not {want:?}"));
            }
        }
    }
    let style = "swimlane;horizontal=0;startSize=30;html=1;whiteSpace=wrap;flipH=1;points=[[1,0.25]];";
    let group = joined(style, (300.0, 100.0), true, "exitX=1;exitY=0.5;");
    let got = begins(&group);
    if (got.0 - 1.0).abs() > 1e-6 || (got.1 - 9.5).abs() > 1e-6 {
        wrong.push(format!("the lane: the connector begins at {got:?}, not at the middle of its left side"));
    }
    if rows_of(&group) != [(0.0, 0.75), (0.0, 0.5)] {
        wrong.push(format!("the lane: its connection rows are {:?}", rows_of(&group)));
    }
    assert!(wrong.is_empty(), "points that did not flip with their shape: {wrong:#?}");
}
