use std::sync::Arc;

use diacraft_doc::{CellName, Value};

use super::*;

const VB: ViewBox = ViewBox { left: 0.0, top: 0.0, width: 1000.0, height: 1000.0 };

const SQUARE: [(&str, u32, u32); 5] = [("MoveTo", 0, 0), ("LineTo", 8, 0), ("LineTo", 8, 8), ("LineTo", 0, 8), ("LineTo", 0, 0)];
const LINE: [(&str, u32, u32); 2] = [("MoveTo", 0, 4), ("LineTo", 8, 4)];

/// The end cells at the right end of the bottom edge of a frame of 2 by 1, as formulas of the size.
const BOTTOM_RIGHT: [(&str, Option<&str>); 2] = [("2", Some("Width")), ("0", None)];

/// A coordinate of a connection row in a test: its value and its formula.
type Coordinate<'a> = (&'a str, Option<&'a str>);

fn row(kind: &str, cells: &[(&str, &str, Option<&str>)]) -> Arc<Row> {
    let mut r = Row { row_type: Some(Arc::from(kind)), ..Row::default() };
    for (name, value, formula) in cells {
        let cell = match formula {
            Some(f) => Cell::read(Some(f), Some(value), None, None, &mut 1_000),
            None => Cell::constant(Value::from_text(value)),
        };
        r.cells.insert(CellName::new(name), cell);
    }
    Arc::new(r)
}

pub(super) fn sheet(rows: Vec<Arc<Row>>) -> Sheet {
    let mut s = Sheet::default();
    let mut section = Section::new("Geometry", Some(0));
    for r in rows {
        section.rows.push(r);
    }
    s.sections.push(Arc::new(section));
    s
}

fn rel(kind: &str, x: &str, y: &str) -> Arc<Row> {
    row(kind, &[("X", x, None), ("Y", y, None)])
}

#[test]
fn text_area_maps_the_pin_and_both_extents_and_leaves_unsupported_blocks_in_their_cells() {
    let mut sheet = Sheet::default();
    let put = |s: &mut Sheet, name: &str, value: &str| {
        s.cells.insert(CellName::new(name), Cell::constant(Value::from_text(value)));
    };
    for (name, value) in
        [("TxtAngle", "0.5"), ("Width", "1"), ("Height", "4"), ("TxtPinX", "0.25"), ("TxtPinY", "2"), ("TxtWidth", "3"), ("TxtHeight", "1")]
    {
        put(&mut sheet, name, value);
    }
    assert_eq!(rotated_text_area(&sheet).as_deref(), Some("-27000 8100 37800 13500"));
    put(&mut sheet, "Width", "0");
    assert_eq!(rotated_text_area(&sheet), None);
    put(&mut sheet, "Width", "1e-30");
    assert_eq!(rotated_text_area(&sheet), None);
    put(&mut sheet, "Width", "1");
    put(&mut sheet, "TxtLocPinX", "1");
    assert_eq!(rotated_text_area(&sheet), None);
    put(&mut sheet, "TxtLocPinX", "1.5");
    put(&mut sheet, "TxtHeight", "-1");
    assert_eq!(rotated_text_area(&sheet), None);
}

#[test]
fn a_polygon_gives_integer_points_in_its_view_box_and_leaves_its_closing_row_out() {
    // `0,0 1000,0 500,1000` read as (0, 1), (1, 1), (0.5, 0) and a closing row to (0, 1).
    let s = sheet(vec![rel("RelMoveTo", "0", "1"), rel("RelLineTo", "1", "1"), rel("RelLineTo", "0.5", "0"), rel("RelLineTo", "0", "1")]);
    assert_eq!(points_text(&s, &VB, true).unwrap(), "0,0 1000,0 500,1000");
    assert_eq!(points_text(&s, &VB, false).unwrap(), "0,0 1000,0 500,1000 0,0", "a polyline keeps its last point");
    let moved = sheet(vec![rel("RelMoveTo", "0", "1"), rel("RelLineTo", "1", "1"), rel("RelLineTo", "0.25", "0.25"), rel("RelLineTo", "0", "1")]);
    assert_eq!(points_text(&moved, &VB, true).unwrap(), "0,0 1000,0 250,750");
    let off_grid = sheet(vec![rel("RelMoveTo", "0", "1"), rel("RelLineTo", "0.3333333", "0")]);
    assert!(points_text(&off_grid, &VB, true).unwrap_err().contains("integer grid"));
    assert!(points_text(&sheet(vec![rel("RelMoveTo", "0", "0"), rel("LineTo", "1", "1")]), &VB, true).is_err());
}

#[test]
fn a_path_is_m_l_c_q_and_z_and_a_closed_section_closes() {
    let square = sheet(vec![
        rel("RelMoveTo", "0", "1"),
        rel("RelLineTo", "1", "1"),
        rel("RelLineTo", "1", "0"),
        rel("RelLineTo", "0", "0"),
        rel("RelLineTo", "0", "1"),
    ]);
    assert_eq!(path_text(&square, &VB).unwrap(), "M 0 0 L 1000 0 L 1000 1000 L 0 1000 Z");
    // Five points (the fifth added): the section still closes where it began.
    let five = sheet(vec![
        rel("RelMoveTo", "0", "1"),
        rel("RelLineTo", "1", "1"),
        rel("RelLineTo", "1", "0"),
        rel("RelLineTo", "0.5", "-0.25"),
        rel("RelLineTo", "0", "0"),
        rel("RelLineTo", "0", "1"),
    ]);
    assert_eq!(path_text(&five, &VB).unwrap(), "M 0 0 L 1000 0 L 1000 1000 L 500 1250 L 0 1000 Z");
    let curve = sheet(vec![
        rel("RelMoveTo", "0", "0"),
        row("RelCubBezTo", &[("X", "1", None), ("Y", "1", None), ("A", "0.25", None), ("B", "0", None), ("C", "0.75", None), ("D", "1", None)]),
    ]);
    let mut open = curve.clone();
    Arc::make_mut(&mut open.sections[0]).cells.insert(CellName::new("NoFill"), Cell::constant(Value::from_text("1")));
    assert_eq!(path_text(&open, &VB).unwrap(), "M 0 1000 C 250 1000 750 0 1000 0");
    assert!(
        path_text(&curve, &VB).unwrap_err().contains("fill flag"),
        "an open section that is not marked unfilled is not what the reader would read"
    );
    let arc = sheet(vec![rel("RelMoveTo", "0", "0"), rel("RelEllipticalArcTo", "1", "1")]);
    assert!(path_text(&arc, &VB).is_err(), "an arc is not written");
}

#[test]
fn diacrafts_rectangle_and_ellipse_are_written_as_their_paths() {
    // MoveTo (0, 0), LineTo (Width, 0), (Width, Height), (0, Height), (0, 0).
    let cell = |v: &'static str, f: Option<&'static str>| (v, f);
    let at = |x: (&'static str, Option<&'static str>), y: (&'static str, Option<&'static str>)| row("", &[("X", x.0, x.1), ("Y", y.0, y.1)]);
    let mut rows = vec![
        at(cell("0", None), cell("0", None)),
        at(cell("1.5", Some("Width")), cell("0", None)),
        at(cell("1.5", Some("Width")), cell("1", Some("Height"))),
        at(cell("0", None), cell("1", Some("Height"))),
        at(cell("0", None), cell("0", None)),
    ];
    for (i, r) in rows.iter_mut().enumerate() {
        Arc::make_mut(r).row_type = Some(Arc::from(if i == 0 { "MoveTo" } else { "LineTo" }));
    }
    assert_eq!(enhanced_path(&sheet(rows)).unwrap(), "M 0 21600 L 21600 21600 21600 0 0 0 0 21600 Z N");
    let ellipse = row(
        "Ellipse",
        &[
            ("X", "0.75", Some("Width*0.5")),
            ("Y", "0.5", Some("Height*0.5")),
            ("A", "1.5", Some("Width")),
            ("B", "0.5", Some("Height*0.5")),
            ("C", "0.75", Some("Width*0.5")),
            ("D", "1", Some("Height")),
        ],
    );
    assert_eq!(enhanced_path(&sheet(vec![ellipse.clone()])).unwrap(), "U 10800 10800 10800 10800 0 360 N");
    // A row in another form (a `Rel` row, an arc, a formula the forms do not cover) is tier 2.
    assert!(enhanced_path(&sheet(vec![rel("RelMoveTo", "0", "0")])).is_err());
    let odd = row("MoveTo", &[("X", "0.3", Some("Width*0.2+0.1 in")), ("Y", "0", None)]);
    assert!(enhanced_path(&sheet(vec![odd])).is_err());
    assert!(enhanced_path(&Sheet::default()).is_err());
}

/// A sheet of one move row at the share (`x`, `y`) of the frame.
fn one_point(x: &str, y: &str) -> Sheet {
    sheet(vec![rel("RelMoveTo", x, y)])
}

#[test]
fn a_polygon_of_one_point_keeps_it_and_a_point_that_is_off_the_grid_by_no_more_than_a_millionth_of_the_view_box_is_on_it() {
    // One row is its own last: the closing row is only left out where there is a first row to go back to.
    assert_eq!(points_text(&one_point("0", "1"), &VB, true).unwrap(), "0,0");
    // 500.0001 is a tenth of a thousandth off 500: inside the tolerance of a millionth of 1,000; 500.002 is two thousandths off: outside it.
    assert_eq!(points_text(&one_point("0.5000001", "0"), &VB, false).unwrap(), "500,1000");
    assert!(points_text(&one_point("0.500002", "0"), &VB, false).is_err());
    assert_eq!(points_text(&one_point("0", "0.9999999"), &VB, false).unwrap(), "0,0");
    assert!(points_text(&one_point("0", "0.999998"), &VB, false).is_err());
}

#[test]
fn each_of_the_four_conditions_of_a_point_refuses_it_alone() {
    // x off the grid and y on it, and the reverse; x or y past a thousand million million with the other on the grid.
    assert!(points_text(&one_point("0.0005", "0"), &VB, false).unwrap_err().contains("integer grid"));
    assert!(points_text(&one_point("0", "0.9995"), &VB, false).unwrap_err().contains("integer grid"));
    assert!(points_text(&one_point("2000000000000", "1"), &VB, false).is_err(), "x of 2e15");
    assert!(points_text(&one_point("0", "-1999999999999"), &VB, false).is_err(), "y of 2e15");
    // The limit is 1e15 itself, which is allowed.
    assert_eq!(points_text(&one_point("1000000000000", "1"), &VB, false).unwrap(), "1000000000000000,0");
    assert_eq!(points_text(&one_point("0", "-999999999999"), &VB, false).unwrap(), "0,1000000000000000");
}

#[test]
fn a_point_exactly_the_tolerance_off_the_grid_is_on_it() {
    // A view box 500,000 wide: the tolerance is 0.5, and a point at 0.5 is exactly that far from the grid (rounding goes to 1).
    let wide = ViewBox { left: 0.5, top: 0.5, width: 500_000.0, height: 500_000.0 };
    assert_eq!(1e-6 * wide.width.max(wide.height), 0.5);
    assert_eq!(points_text(&one_point("0", "1"), &wide, false).unwrap(), "1,1", "x and y at 0.5 are on the grid at the tolerance");
    let tall = ViewBox { left: 0.5, top: 0.0, width: 500_000.0, height: 500_000.0 };
    assert_eq!(points_text(&one_point("0", "1"), &tall, false).unwrap(), "1,0", "x alone, at the tolerance");
    let flat = ViewBox { left: 0.0, top: 0.5, width: 500_000.0, height: 500_000.0 };
    assert_eq!(points_text(&one_point("0", "1"), &flat, false).unwrap(), "0,1", "y alone, at the tolerance");
}

#[test]
fn a_path_writes_quadratic_curves_and_goes_back_to_its_start_in_the_middle_without_closing_there() {
    let mut quad =
        sheet(vec![rel("RelMoveTo", "0", "0"), row("RelQuadBezTo", &[("X", "1", None), ("Y", "1", None), ("A", "0.5", None), ("B", "0", None)])]);
    Arc::make_mut(&mut quad.sections[0]).cells.insert(CellName::new("NoFill"), Cell::constant(Value::from_text("1")));
    assert_eq!(path_text(&quad, &VB).unwrap(), "M 0 1000 Q 500 1000 1000 0");
    // A section that passes its first point, goes on, and ends elsewhere: its lines are lines and it does not close at the pass, nor at its end.
    let mut loopy = sheet(vec![rel("RelMoveTo", "0", "1"), rel("RelLineTo", "1", "1"), rel("RelLineTo", "0", "1"), rel("RelLineTo", "1", "0")]);
    Arc::make_mut(&mut loopy.sections[0]).cells.insert(CellName::new("NoFill"), Cell::constant(Value::from_text("1")));
    assert_eq!(path_text(&loopy, &VB).unwrap(), "M 0 0 L 1000 0 L 0 0 L 1000 1000");
    // A section whose first row is a line has no first point.
    assert_eq!(path_text(&sheet(vec![rel("RelLineTo", "0", "1")]), &VB).unwrap_err(), WORDS_FORM);
    assert_eq!(path_text(&sheet(vec![rel("RelLineTo", "0", "1"), rel("RelLineTo", "1", "1")]), &VB).unwrap_err(), WORDS_FORM);
}

#[test]
fn a_custom_shape_path_of_one_point_is_a_move_and_one_of_two_is_open() {
    let at = |kind: &str, x: (&str, Option<&str>), y: (&str, Option<&str>)| row(kind, &[("X", x.0, x.1), ("Y", y.0, y.1)]);
    let (zero, wide, high) = (("0", None), ("1.5", Some("Width")), ("1", Some("Height")));
    assert_eq!(enhanced_path(&sheet(vec![at("MoveTo", zero, zero)])).unwrap(), "M 0 21600 N");
    assert_eq!(enhanced_path(&sheet(vec![at("MoveTo", zero, zero), at("LineTo", wide, high)])).unwrap(), "M 0 21600 L 21600 0 N");
}

/// A coordinate or a modifier past 1e15, or that is not a number, is refused in words, and each of a point's two numbers
/// is looked at by itself, in a path, in a custom shape's path and in a modifier; 1e15 itself is written, whole.
#[test]
fn a_coordinate_or_a_modifier_past_what_is_written_is_refused_each_number_by_itself() {
    let range = |r: Result<String, &'static str>| assert!(r.as_ref().is_err_and(|w| w.contains("too large to write")), "{r:?}");
    for (x, y) in [("1e300", "0"), ("0", "1e300"), ("-1e300", "0"), ("0", "-1e300")] {
        range(path_text(&sheet(vec![rel("RelMoveTo", x, y)]), &VB));
    }
    let curve = |a: &str, b: &str, c: &str, d: &str| {
        sheet(vec![
            rel("RelMoveTo", "0", "0"),
            row("RelCubBezTo", &[("X", "1", None), ("Y", "1", None), ("A", a, None), ("B", b, None), ("C", c, None), ("D", d, None)]),
        ])
    };
    for control in [("1e300", "0", "0", "0"), ("0", "1e300", "0", "0"), ("0", "0", "1e300", "0"), ("0", "0", "0", "1e300")] {
        range(path_text(&curve(control.0, control.1, control.2, control.3), &VB));
    }
    let at = |kind: &str, x: (&str, Option<&str>), y: (&str, Option<&str>)| row(kind, &[("X", x.0, x.1), ("Y", y.0, y.1)]);
    let (zero, huge) = (("0", None), ("1", Some("Width*1e300")));
    range(enhanced_path(&sheet(vec![at("MoveTo", zero, zero), at("LineTo", huge, zero)])));
    range(enhanced_path(&sheet(vec![at("MoveTo", zero, zero), at("LineTo", zero, ("1", Some("Height*1e300")))])));
    range(enhanced_path(&sheet(vec![at("MoveTo", zero, zero), at("LineTo", ("1", Some("Width*1e12")), zero)])));
    assert_eq!(
        enhanced_path(&sheet(vec![at("MoveTo", zero, zero), at("LineTo", ("1", Some("Width*1e10")), zero)])).unwrap(),
        "M 0 21600 L 216000000000000 21600 N"
    );
    for bad in [f64::NAN, f64::INFINITY, 1e300, -1e16] {
        assert!(modifiers_text("1 2", &[(1, bad)]).is_err_and(|w| w.contains("too large to write")), "{bad}");
    }
    assert_eq!(modifiers_text("1 2", &[(1, 1e15)]).unwrap(), "1 1000000000000000");
    assert_eq!(modifiers_text("1 2", &[(1, -1e15)]).unwrap(), "1 -1000000000000000");
}

#[test]
fn modifiers_are_replaced_in_their_places_and_the_rest_is_as_written() {
    assert_eq!(modifiers_text("5400 -10 7", &[(1, 2700.0)]).unwrap(), "5400 2700 7");
    assert_eq!(modifiers_text("0.5", &[(0, 0.25)]).unwrap(), "0.25");
    assert!(modifiers_text("1", &[(3, 1.0)]).is_err());
    // A modifier of the file that is no number is read as 0 with a warning, and kept as written it is a text the reader refuses: a save that writes another modifier
    // beside it is refused in words, and not given to the check of the bytes (the fuzz target found it with a handle's drag on a file that held an `x`).
    let refused = modifiers_text("5400 16200 x", &[(0, 0.0)]);
    assert!(refused.as_ref().is_err_and(|w| w.contains("is not a number")), "{refused:?}");
    assert_eq!(modifiers_text("5400 16200 x", &[(2, 3.0)]).unwrap(), "5400 16200 3", "the one that is no number is written over");
    assert_eq!(modifiers_text("5400 1e3 .5 -2", &[(0, 1.0)]).unwrap(), "1 1e3 .5 -2", "any text the reader reads as a number is kept as written");
    assert_eq!(num(-0.0), "0");
    assert_eq!(num(0.1 + 0.2), "0.3");
    assert_eq!(num(250.0), "250");
}

// ---- the outline of a new custom shape: sets and arcs ---------------------------------------------------------------------------------

/// A sheet 2 by 1 inches whose `Geometry` sections are `sections`: the frame the arcs and the coordinates that are values are worked out in.
fn framed(sections: Vec<Section>) -> Sheet {
    let mut s = Sheet::default();
    for (name, v) in [("Width", "2"), ("Height", "1")] {
        s.cells.insert(CellName::new(name), Cell::read(None, Some(v), Some("IN"), None, &mut 1_000));
    }
    for g in sections {
        s.sections.push(Arc::new(g));
    }
    s
}

/// A `Geometry` section `ix` with the flags `flags` set (constants of 1) and rows of the shares given: (`kind`, x, y), x and y each a share of the frame in eighths.
fn eighths(ix: u32, flags: &[&str], rows: &[(&str, u32, u32)]) -> Section {
    let share = |axis: &str, size: f64, n: u32| match n {
        0 => (String::from("0"), None),
        8 => (size.to_string(), Some(axis.to_owned())),
        n => ((f64::from(n) / 8.0 * size).to_string(), Some(format!("{axis}*{}", f64::from(n) / 8.0))),
    };
    let mut section = Section::new("Geometry", Some(ix));
    for f in flags {
        section.cells.insert(CellName::new(f), Cell::constant(Value::from_text("1")));
    }
    for (i, (kind, x, y)) in rows.iter().enumerate() {
        let (xv, xf) = share("Width", 2.0, *x);
        let (yv, yf) = share("Height", 1.0, *y);
        let mut r = Row { row_type: Some(Arc::from(*kind)), ix: Some(u32::try_from(i + 1).unwrap()), ..Row::default() };
        r.cells.insert(CellName::new("X"), Cell::read(xf.as_deref(), Some(&xv), Some("IN"), None, &mut 1_000));
        r.cells.insert(CellName::new("Y"), Cell::read(yf.as_deref(), Some(&yv), Some("IN"), None, &mut 1_000));
        section.rows.push(Arc::new(r));
    }
    section
}

#[test]
fn a_formula_that_names_another_cell_or_a_function_is_told_from_a_share_and_from_a_length_beside_the_size() {
    let cell = |f: &str| Cell::read(Some(f), Some("1"), Some("IN"), None, &mut 1_000);
    for named in ["MIN(Width,Height)*0.1", "Width*0.5+Height*0.1", "Width-User.Radius", "Sheet.5!Width", "ABS(Width)", "Height*0.5", "Width[2]"] {
        assert!(names_another(&cell(named), "Width"), "{named}");
    }
    for own in ["Width", "Width*0.5", "Width*0.5+0.25", "-Width*2+0.1 in", "0.3", "(Width+1)/2"] {
        assert!(!names_another(&cell(own), "Width"), "{own}");
    }
    assert!(names_another(&cell("Width*0.5"), "Height"), "the other axis's size is another cell");
    assert!(!names_another(&Cell::constant(Value::from_text("1")), "Width"), "a constant names nothing");
    assert!(!names_another(&cell("(("), "Width"), "a formula that does not parse is not one that names another cell");
}

#[test]
fn a_bow_and_three_points_make_the_circle_and_the_ellipse_the_arc_is_drawn_on() {
    // From (0, 0.5) to (2, 0.5) with the bow -0.5 (to the left of the way, clockwise), 0.5 (to the right, counterclockwise) and 0 (a chord).
    let (centre, radii, ccw) = sagitta_circle((0.0, 0.5), (2.0, 0.5), -0.5).unwrap();
    assert!((centre.0 - 1.0).abs() < 1e-12 && (centre.1 + 0.25).abs() < 1e-12 && radii == (1.25, 1.25) && !ccw, "{centre:?} {radii:?}");
    let (centre, radii, ccw) = sagitta_circle((0.0, 0.5), (2.0, 0.5), 0.5).unwrap();
    assert!((centre.0 - 1.0).abs() < 1e-12 && (centre.1 - 1.25).abs() < 1e-12 && radii == (1.25, 1.25) && ccw, "{centre:?}");
    assert!(sagitta_circle((0.0, 0.5), (2.0, 0.5), 0.0).is_none());
    assert!(sagitta_circle((0.0, 0.5), (2.0, 0.5), 1e-10).is_none(), "a bow of a thousand-millionth of the chord is a chord");
    assert!(sagitta_circle((1.0, 1.0), (1.0, 1.0), 0.5).is_none(), "no chord");
    assert!(sagitta_circle((0.0, 0.0), (1.0, 0.0), f64::NAN).is_none());
    // A bow past half the chord: the arc is more than half a circle and its centre is on the side it bulges to.
    let (centre, _, ccw) = sagitta_circle((0.0, 0.0), (0.0, 1.0), -1.0).unwrap();
    assert!(centre.0 < 0.0 && !ccw, "{centre:?}");
    // The ellipse through three points of a half circle, and of a flat half ellipse whose ratio is 2.
    let (centre, radii, ccw) = ellipse_through((0.0, 0.0), (1.0, 1.0), (2.0, 0.0), 1.0).unwrap();
    assert!((centre.0 - 1.0).abs() < 1e-12 && centre.1.abs() < 1e-12 && (radii.0 - 1.0).abs() < 1e-12 && (radii.1 - 1.0).abs() < 1e-12 && !ccw);
    let (centre, radii, ccw) = ellipse_through((0.0, 0.0), (1.0, 0.5), (2.0, 0.0), 2.0).unwrap();
    assert!((centre.0 - 1.0).abs() < 1e-12 && centre.1.abs() < 1e-12 && (radii.0 - 1.0).abs() < 1e-12 && (radii.1 - 0.5).abs() < 1e-12 && !ccw);
    let (_, _, ccw) = ellipse_through((2.0, 0.0), (1.0, 0.5), (0.0, 0.0), 2.0).unwrap();
    assert!(ccw, "the same arc the other way goes counterclockwise");
    // Three points on a line, two the same, and a ratio that is not a number: no ellipse.
    assert!(ellipse_through((0.0, 0.0), (1.0, 1.0), (2.0, 2.0), 1.0).is_none());
    assert!(ellipse_through((0.0, 0.0), (0.0, 0.0), (1.0, 0.0), 1.0).is_none());
    assert!(ellipse_through((0.0, 0.0), (1.0, 1.0), (2.0, 0.0), f64::NAN).is_none());
}

#[test]
fn a_new_outline_writes_a_set_for_each_kind_of_section_and_a_subpath_for_each_run() {
    // A closed square and an open line with `NoFill`.
    let o = new_outline(&framed(vec![eighths(0, &[], &SQUARE), eighths(1, &["NoFill"], &LINE)])).unwrap();
    assert_eq!(o.path, "M 0 21600 L 21600 21600 21600 0 0 0 0 21600 Z N M 0 10800 L 21600 10800 F N");
    assert_eq!((o.subpaths, o.rows, o.reader_form), (2, 7, true));
    // A section with no line is a set with `S`; one not shown is the last, with `F` and `S`; one that does not fill goes before it.
    let o = new_outline(&framed(vec![eighths(0, &["NoLine"], &SQUARE), eighths(1, &["NoFill"], &LINE), eighths(2, &["NoShow"], &LINE)])).unwrap();
    assert_eq!(o.path, "M 0 21600 L 21600 21600 21600 0 0 0 0 21600 Z S N M 0 10800 L 21600 10800 F N M 0 10800 L 21600 10800 F S N");
    assert!(o.reader_form);
    // Sections that are not in the order of the sets are written in it, and are not what the reader numbers them as.
    let o = new_outline(&framed(vec![eighths(0, &["NoFill"], &LINE), eighths(1, &[], &SQUARE)])).unwrap();
    assert_eq!(o.path, "M 0 21600 L 21600 21600 21600 0 0 0 0 21600 Z N M 0 10800 L 21600 10800 F N");
    assert!(!o.reader_form);
    // One section of two open runs is a ring with `S` and its runs with `F`.
    let runs = [("MoveTo", 0, 0), ("LineTo", 8, 0), ("LineTo", 8, 8), ("MoveTo", 0, 4), ("LineTo", 4, 4)];
    let o = new_outline(&framed(vec![eighths(0, &[], &runs)])).unwrap();
    assert_eq!(o.path, "M 0 21600 L 21600 21600 21600 0 L 0 10800 L 10800 10800 Z S N M 0 21600 L 21600 21600 21600 0 M 0 10800 L 10800 10800 F N");
    assert_eq!((o.subpaths, o.reader_form), (3, false));
    // Runs that are all closed stay in the set as subpaths, and are not one section for the reader.
    let closed = [("MoveTo", 0, 0), ("LineTo", 4, 0), ("LineTo", 0, 0), ("MoveTo", 4, 4), ("LineTo", 8, 4), ("LineTo", 4, 4)];
    let o = new_outline(&framed(vec![eighths(0, &[], &closed)])).unwrap();
    assert_eq!(o.path, "M 0 21600 L 10800 21600 0 21600 Z M 10800 10800 L 21600 10800 10800 10800 Z N");
    assert_eq!((o.subpaths, o.reader_form), (2, false));
    // A fill-only section beside one that fills and strokes: the ring set and the strokes.
    let o = new_outline(&framed(vec![eighths(0, &[], &SQUARE), eighths(1, &["NoLine"], &SQUARE)])).unwrap();
    assert_eq!(
        o.path,
        "M 0 21600 L 21600 21600 21600 0 0 0 0 21600 Z M 0 21600 L 21600 21600 21600 0 0 0 0 21600 Z S N M 0 21600 L 21600 21600 21600 0 0 0 0 21600 Z F N"
    );
    assert!(!o.reader_form);
}

#[test]
fn a_section_is_what_the_reader_gives_back_only_in_the_forms_it_writes() {
    let sheet_of = |section: Section| framed(vec![section]);
    let plain = |section: Section| new_outline(&sheet_of(section)).unwrap().reader_form;
    assert!(plain(eighths(0, &[], &SQUARE)));
    assert!(plain(eighths(0, &["NoFill"], &LINE)));
    // One flag at most: a section with neither fill nor line is read as `NoShow`, and a hidden one with another flag as `NoShow` alone.
    assert!(!plain(eighths(0, &["NoFill", "NoLine"], &LINE)));
    assert!(!plain(eighths(0, &["NoShow", "NoFill"], &LINE)));
    // A section that is not numbered as the reader numbers it.
    assert!(!plain(eighths(1, &[], &SQUARE)));
    // A cell beside the flags, a formula on a flag, a flag that is not 0 or 1, and `NoSnap` that is 1: the reader gives none of them back.
    let with = |name: &str, formula: Option<&str>, value: &str| {
        let mut s = eighths(0, &[], &SQUARE);
        s.cells.insert(CellName::new(name), Cell::read(formula, Some(value), None, None, &mut 1_000));
        plain(s)
    };
    assert!(with("NoSnap", None, "0") && with("NoQuickDrag", None, "0"), "the two the reader never makes, at 0, are its default");
    assert!(!with("NoSnap", None, "1") && !with("Comment", None, "1") && !with("NoFill", Some("1-1"), "0") && !with("NoFill", None, "2"));
    // A row the reader gives back with another formula (`Width*1`, `Width*0`), a coordinate that is a value, an arc.
    let mut starred = eighths(0, &[], &SQUARE);
    let row = Arc::make_mut(starred.rows.get_mut(1).unwrap());
    row.cells.insert(CellName::new("X"), Cell::read(Some("Width*1"), Some("2"), Some("IN"), None, &mut 1_000));
    assert!(!plain(starred.clone()), "the reader reads `Width*1` back as `Width`");
    assert!(new_outline(&sheet_of(starred)).is_ok(), "and the path is still written");
    let with_arc = {
        let mut s = eighths(0, &[], &[("MoveTo", 0, 0), ("LineTo", 8, 0)]);
        let mut r = Row { row_type: Some(Arc::from("EllipticalArcTo")), ix: Some(3), ..Row::default() };
        for (n, f, v) in [("X", "Width", "2"), ("Y", "Height*0.5", "0.5"), ("A", "Width*0.5", "1"), ("B", "Height*0.8", "0.8")] {
            r.cells.insert(CellName::new(n), Cell::read(Some(f), Some(v), Some("IN"), None, &mut 1_000));
        }
        for (n, v) in [("C", "0"), ("D", "1")] {
            r.cells.insert(CellName::new(n), Cell::constant(Value::from_text(v)));
        }
        s.rows.push(Arc::new(r));
        s
    };
    let o = new_outline(&sheet_of(with_arc)).unwrap();
    assert!(o.path.contains(" W ") || o.path.contains(" A "), "{}", o.path);
    assert!(!o.reader_form, "an arc comes back as another row");
}

#[test]
fn a_row_of_shares_is_written_as_its_share_of_the_view_box_and_is_not_what_the_reader_gives_back() {
    // The basic rectangle as `RelMoveTo` and `RelLineTo` rows writes the path of the absolute rows; the reader reads that path as `MoveTo` and `LineTo`, so the rows are tier 2.
    let square = sheet(vec![
        rel("RelMoveTo", "0", "0"),
        rel("RelLineTo", "1", "0"),
        rel("RelLineTo", "1", "1"),
        rel("RelLineTo", "0", "1"),
        rel("RelLineTo", "0", "0"),
    ]);
    let o = new_outline(&square).unwrap();
    assert_eq!(o.path, "M 0 21600 L 21600 21600 21600 0 0 0 0 21600 Z N");
    assert_eq!((o.subpaths, o.rows, o.reader_form), (1, 5, false));
    // The triangle the reader makes of `draw:points="0,0 4000,0 1000,3000"` in the view box 4000 by 3000: its y runs up.
    let triangle = sheet(vec![rel("RelMoveTo", "0", "1"), rel("RelLineTo", "1", "1"), rel("RelLineTo", "0.25", "0"), rel("RelLineTo", "0", "1")]);
    assert_eq!(new_outline(&triangle).unwrap().path, "M 0 0 L 21600 0 5400 21600 0 0 Z N");
    // A section of shares that does not fill (a polyline) goes in the set with `F`, and one that begins with a line is no outline.
    let mut open = Section::new("Geometry", Some(0));
    open.cells.insert(CellName::new("NoFill"), Cell::constant(Value::from_text("1")));
    open.rows.push(rel("RelMoveTo", "0", "0"));
    open.rows.push(rel("RelLineTo", "0.5", "1"));
    assert_eq!(new_outline(&framed(vec![open])).unwrap().path, "M 0 21600 L 10800 0 F N");
    assert_eq!(new_outline(&sheet(vec![rel("RelLineTo", "0", "0")])).unwrap_err(), WORDS_FORM);
    // A share that is no number is refused, as is a share too large to write.
    assert_eq!(new_outline(&sheet(vec![rel("RelMoveTo", "x", "0")])).unwrap_err(), WORDS_FORM);
    assert_eq!(new_outline(&sheet(vec![rel("RelMoveTo", "1e300", "0")])).unwrap_err(), WORDS_RANGE);
}

#[test]
fn new_outlines_keep_literal_zero_and_parenthesized_shares_as_formulas_beside_the_path() {
    let at = |f: &str| {
        let mut s = eighths(0, &[], &[("MoveTo", 0, 0), ("LineTo", 8, 0)]);
        let row = Arc::make_mut(s.rows.get_mut(1).unwrap());
        row.cells.insert(CellName::new("X"), Cell::read(Some(f), Some("1"), Some("IN"), None, &mut 1_000));
        new_outline(&framed(vec![s]))
    };
    for (f, x) in [("0", 0), ("Width*(0)", 0), ("Width*(0.25)", 5400), ("Width*(-0.5)", -10800)] {
        let outline = at(f).unwrap();
        assert!(outline.path.contains(&format!(" L {x} 21600")), "{}", outline.path);
        assert!(!outline.reader_form, "{f} must travel alongside the path");
    }
    assert_eq!(at("Width*(1e300)").unwrap_err(), WORDS_RANGE);
    for f in ["Width*(1e999)", "Width*(NaN)", "Width*(inf)", "Width*(0.25 in)", "Width*(0.25)+0.5", "Width*(0.25"] {
        assert!(at(f).is_err(), "{f}");
    }
}

#[test]
fn a_coordinate_that_is_a_value_is_written_at_the_size_and_a_length_beside_the_size_is_refused() {
    let at = |x: &str, f: Option<&str>| {
        let mut s = eighths(0, &[], &[("MoveTo", 0, 0), ("LineTo", 8, 0)]);
        let row = Arc::make_mut(s.rows.get_mut(1).unwrap());
        row.cells.insert(CellName::new("X"), Cell::read(f, Some(x), Some("IN"), None, &mut 1_000));
        new_outline(&framed(vec![s]))
    };
    assert_eq!(at("0.5", Some("MIN(Width,Height)*0.5")).unwrap().path, "M 0 21600 L 5400 21600 N");
    assert_eq!(at("1", Some("Width*0.25+Height*0.5")).unwrap().path, "M 0 21600 L 10800 21600 N");
    assert!(!at("0.5", Some("MIN(Width,Height)*0.5")).unwrap().reader_form);
    for words in [at("0.5", Some("Width*0.25+0")), at("0.5", None), at("0.5", Some("Width*0.25+0.5 in"))] {
        assert_eq!(words.unwrap_err(), WORDS_FORM);
    }
    // A size that is not a length above 0 is no size to work a value out in.
    let mut s = framed(vec![eighths(0, &[], &[("MoveTo", 0, 0)])]);
    s.cells.insert(CellName::new("Width"), Cell::read(None, Some("0"), Some("IN"), None, &mut 1_000));
    let mut sec = eighths(0, &[], &[("MoveTo", 0, 0), ("LineTo", 8, 0)]);
    let row = Arc::make_mut(sec.rows.get_mut(1).unwrap());
    row.cells.insert(CellName::new("X"), Cell::read(Some("MIN(Width,Height)*0.5"), Some("0.5"), Some("IN"), None, &mut 1_000));
    s.sections = vec![Arc::new(sec)];
    assert_eq!(new_outline(&s).unwrap_err(), WORDS_FORM);
}

#[test]
fn a_new_outline_is_refused_in_words_for_a_row_that_is_not_one_it_writes_and_past_what_the_reader_reads() {
    let refused = |rows: &[(&str, u32, u32)]| new_outline(&framed(vec![eighths(0, &[], rows)])).unwrap_err();
    assert_eq!(refused(&[("LineTo", 8, 0)]), WORDS_FORM, "a section begins with its move");
    assert_eq!(refused(&[("MoveTo", 0, 0), ("RelCubBezTo", 8, 0)]), WORDS_FORM, "a curve in shares");
    assert_eq!(refused(&[("MoveTo", 0, 0), ("NURBSTo", 8, 0)]), WORDS_FORM);
    assert!(refused(&[]).contains("no row"));
    assert!(new_outline(&Sheet::default()).unwrap_err().contains("no geometry"));
    // A deleted section draws nothing, and a deleted row is left out of the path, which gives no deletion back.
    let mut gone = eighths(0, &[], &SQUARE);
    gone.del = true;
    assert!(new_outline(&framed(vec![gone])).unwrap_err().contains("no geometry"));
    let mut deleted = eighths(0, &[], &SQUARE);
    Arc::make_mut(deleted.rows.get_mut(1).unwrap()).del = true;
    let drawn = new_outline(&framed(vec![deleted])).unwrap();
    assert!(
        !drawn.reader_form && !drawn.path.is_empty() && drawn.path.len() < new_outline(&framed(vec![eighths(0, &[], &SQUARE)])).unwrap().path.len()
    );
    // An arc row whose axis is turned or whose ratio is not above 0.
    let arc = |c: &str, d: &str| {
        let mut s = eighths(0, &[], &[("MoveTo", 0, 0)]);
        let mut r = Row { row_type: Some(Arc::from("EllipticalArcTo")), ix: Some(2), ..Row::default() };
        for (n, f, v) in [("X", Some("Width"), "2"), ("Y", None, "0"), ("A", Some("Width*0.5"), "1"), ("B", Some("Height"), "1")] {
            r.cells.insert(CellName::new(n), Cell::read(f, Some(v), Some("IN"), None, &mut 1_000));
        }
        r.cells.insert(CellName::new("C"), Cell::constant(Value::from_text(c)));
        r.cells.insert(CellName::new("D"), Cell::constant(Value::from_text(d)));
        s.rows.push(Arc::new(r));
        new_outline(&framed(vec![s]))
    };
    assert!(arc("0", "1").is_ok());
    // A turned ellipse is cubic curves the reader does not give the row back from, and an arc of no ratio above 0 the straight line the renderer draws (the table).
    let turned = arc("0.5", "1").unwrap();
    assert!(turned.path.contains(" C ") && !turned.reader_form, "{}", turned.path);
    for ratio in ["0", "-2"] {
        assert_eq!(arc("0", ratio).unwrap().path, "M 0 21600 L 21600 21600 N");
    }
    // Past what the reader reads in one shape: more sections than subpaths it makes, and more rows than a path is written from.
    let many: Vec<Section> = (0..MOST_SUBPATHS + 1).map(|i| eighths(u32::try_from(i).unwrap(), &[], &[("MoveTo", 0, 0)])).collect();
    assert_eq!(new_outline(&framed(many)).unwrap_err(), WORDS_TOO_MANY);
    let rows: Vec<(&str, u32, u32)> = std::iter::once(("MoveTo", 0, 0)).chain(std::iter::repeat_n(("LineTo", 1, 1), MOST_ROWS)).collect();
    assert_eq!(new_outline(&framed(vec![eighths(0, &[], &rows)])).unwrap_err(), WORDS_TOO_MANY);
    let fewer: Vec<(&str, u32, u32)> = std::iter::once(("MoveTo", 0, 0)).chain(std::iter::repeat_n(("LineTo", 1, 1), MOST_ROWS - 1)).collect();
    assert!(new_outline(&framed(vec![eighths(0, &[], &fewer)])).is_ok(), "the last row that is written");
    // A section of runs that are closed and many: more subpaths than the reader makes, though there is only one section.
    let mut runs: Vec<(&str, u32, u32)> = Vec::new();
    for _ in 0..MOST_SUBPATHS / 2 + 1 {
        runs.extend([("MoveTo", 0, 0), ("LineTo", 8, 0), ("LineTo", 0, 0), ("MoveTo", 4, 4), ("LineTo", 8, 4), ("LineTo", 4, 4)]);
    }
    assert_eq!(new_outline(&framed(vec![eighths(0, &[], &runs)])).unwrap_err(), WORDS_TOO_MANY);
}

#[test]
fn a_whole_ellipse_is_u_from_0_to_360_whatever_its_size_and_a_turned_one_is_curves() {
    // The cells of an `Ellipse` row: (name, value, formula).
    let ellipse = |cells: [(&str, &str, &str); 6]| {
        let mut s = Section::new("Geometry", Some(0));
        let mut r = Row { row_type: Some(Arc::from("Ellipse")), ix: Some(1), ..Row::default() };
        for (n, v, f) in cells {
            r.cells.insert(CellName::new(n), Cell::read(Some(f), Some(v), Some("IN"), None, &mut 1_000));
        }
        s.rows.push(Arc::new(r));
        new_outline(&framed(vec![s]))
    };
    let (x, y, b) = (("X", "1", "Width*0.5"), ("Y", "0.5", "Height*0.5"), ("B", "0.5", "Height*0.5"));
    let whole = ellipse([x, y, ("A", "2", "Width"), b, ("C", "1", "Width*0.5"), ("D", "1", "Height")]).unwrap();
    assert_eq!(whole.path, "U 10800 10800 10800 10800 0 360 N");
    assert!(whole.reader_form, "DiaCraft's own form comes back as the same row");
    let small = ellipse([x, y, ("A", "1.5", "Width*0.75"), b, ("C", "1", "Width*0.5"), ("D", "0.75", "Height*0.75")]).unwrap();
    assert_eq!(small.path, "U 10800 10800 5400 5400 0 360 N");
    assert!(!small.reader_form);
    // The point on the other axis is off its line: cubic curves from the first point, four a quarter turn. So for an axis of no length, from the centre.
    let turned = ellipse([x, y, ("A", "2", "Width"), b, ("C", "1.5", "Width*0.75"), ("D", "1", "Height")]).unwrap();
    assert!(turned.path.starts_with("M 21600 10800 C ") && !turned.reader_form, "{}", turned.path);
    assert_eq!(turned.path.matches(" C ").count(), 16, "{}", turned.path);
    let flat = ellipse([x, y, ("A", "1", "Width*0.5"), b, ("C", "1", "Width*0.5"), ("D", "1", "Height")]).unwrap();
    assert!(flat.path.starts_with("M 10800 10800 C "), "{}", flat.path);
    assert_eq!(flat.path.matches(" C ").count(), 16, "{}", flat.path);
}

/// A shape 2 by 1 with the connection rows `rows` (X and Y as a coordinate each, then the way out).
pub(super) fn with_points(rows: &[(Coordinate<'_>, Coordinate<'_>, (f64, f64))]) -> Sheet {
    let mut sheet = Sheet::default();
    for (name, v) in [("Width", "2"), ("Height", "1")] {
        sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text(v)));
    }
    let mut section = Section::new("Connection", None);
    for (i, ((xv, xf), (yv, yf), (dx, dy))) in rows.iter().enumerate() {
        let mut r = Row { ix: Some(i as u32), ..Row::default() };
        r.cells.insert(CellName::new("X"), Cell::read(*xf, Some(xv), Some("IN"), None, &mut 1_000));
        r.cells.insert(CellName::new("Y"), Cell::read(*yf, Some(yv), Some("IN"), None, &mut 1_000));
        r.cells.insert(CellName::new("DirX"), Cell::constant(Value::from_number(*dx).unwrap_or_else(|| Value::from_text("0"))));
        r.cells.insert(CellName::new("DirY"), Cell::constant(Value::from_number(*dy).unwrap_or_else(|| Value::from_text("0"))));
        section.rows.push(Arc::new(r));
    }
    sheet.sections.push(Arc::new(section));
    sheet
}

/// **A row that is not a share of the frame is written from its value**: a point a doubling put on a curve (`PNTX(POINTALONGPATH(...))`) or a constant length is the
/// share of the frame it stands at, and a row in the forms DiaCraft's basic shapes use is the share its formula says.
#[test]
fn a_connection_row_that_is_no_share_is_listed_from_its_value() {
    let sheet = with_points(&[
        (("1", Some("Width*0.5")), ("1", Some("Height")), (0.0, 1.0)),
        (("0.5", Some("PNTX(POINTALONGPATH(Geometry1.Path,0.125,0,1))")), ("0.75", None), (0.0, 1.0)),
        (("1.5", None), ("0", None), (0.0, -1.0)),
    ]);
    let (points, ways) = glue_points_text(&sheet).unwrap();
    assert_eq!(
        points, "10800 0 5400 5400 16200 21600",
        "a share, a point on a curve at a quarter across and three quarters up, a length of 1.5 inches in a frame 2 wide"
    );
    assert_eq!(ways.as_deref(), Some("270 270 90"), "every row has a way out");
    // A row with no value is no point.
    let mut broken = with_points(&[(("1", None), ("1", None), (0.0, 1.0))]);
    Arc::make_mut(&mut Arc::make_mut(&mut broken.sections[0]).rows[0]).cells.insert(CellName::new("X"), Cell::constant(Value::from_text("text")));
    assert!(glue_points_text(&broken).is_none());
    // A frame with no width gives no share to a length.
    let mut flat = with_points(&[(("1", None), ("1", None), (0.0, 1.0))]);
    flat.cells.insert(CellName::new("Width"), Cell::constant(Value::from_text("0")));
    assert!(glue_points_text(&flat).is_none());
}

/// The rows are a list from 0 with none deleted and not more than [`MOST_GLUE_POINTS`]; a way out is none for 0 and 0; one row without a way out leaves the list of ways out out.
#[test]
fn the_rows_are_glue_points_only_when_numbered_from_0_in_order_and_a_missing_way_leaves_the_directions_out() {
    let sheet = with_points(&[(("1", None), ("1", None), (0.0, 1.0)), (("0", None), ("0.5", None), (0.0, 0.0))]);
    let list = glue_points_of(&sheet).unwrap();
    assert_eq!(list.len(), 2);
    assert_eq!(list[0], GluePoint { x: 0.5, y: 1.0, way: Some((0.0, 1.0)) });
    assert_eq!(list[1].way, None);
    assert_eq!(glue_points_text(&sheet).unwrap().1, None, "a row without a way out");
    let mut gap = with_points(&[(("1", None), ("1", None), (0.0, 1.0)), (("0", None), ("0.5", None), (1.0, 0.0))]);
    Arc::make_mut(&mut Arc::make_mut(&mut gap.sections[0]).rows[1]).ix = Some(3);
    assert!(glue_points_of(&gap).is_none(), "a row numbered 3 after row 0: the reader would not number them as the model does");
    let mut deleted = with_points(&[(("1", None), ("1", None), (0.0, 1.0))]);
    Arc::make_mut(&mut Arc::make_mut(&mut deleted.sections[0]).rows[0]).del = true;
    assert!(glue_points_of(&deleted).is_none());
    let many: Vec<_> = (0..=MOST_GLUE_POINTS).map(|_| (("1", None), ("1", None), (0.0, 1.0))).collect();
    assert!(glue_points_of(&with_points(&many)).is_none(), "past the most a save writes");
    assert_eq!(glue_points_of(&with_points(&many[..MOST_GLUE_POINTS])).map(|l| l.len()), Some(MOST_GLUE_POINTS));
}

/// A frame that is the page's: no turn, no mirror.
fn plain_frame() -> GlueFrame {
    GlueFrame { place: crate::read::Place { angle: 0.0, flip: (false, false), boxed: crate::read::Boxed::Frame }, size: (3.0, 2.0) }
}

/// A `draw:glue-point` element in LibreOffice's own form: lengths in centimetres from the frame's centre, 10 cm for a whole width or height, y down the
/// page, and an escape direction along an axis or `auto`.
#[test]
fn a_glue_point_element_is_in_centimetres_from_the_centre_with_y_down_and_an_escape_direction() {
    let frame = plain_frame();
    let at = |x: f64, y: f64, way: Option<(f64, f64)>| glue_point_attributes(7, &GluePoint { x, y, way }, &frame).unwrap();
    let top = at(0.75, 1.0, Some((0.0, 1.0)));
    assert_eq!(top, [("id", "7".to_owned()), ("x", "2.5cm".to_owned()), ("y", "-5cm".to_owned()), ("escape-direction", "up".to_owned())]);
    let corner = at(0.0, 0.0, Some((-1.0, 0.0)));
    assert_eq!((corner[1].1.as_str(), corner[2].1.as_str(), corner[3].1.as_str()), ("-5cm", "5cm", "left"));
    let middle = at(0.5, 0.5, None);
    assert_eq!((middle[1].1.as_str(), middle[2].1.as_str(), middle[3].1.as_str()), ("0cm", "0cm", "auto"));
    assert_eq!(at(0.5, 0.5, Some((1.0, 0.0)))[3].1, "right");
    assert_eq!(at(0.5, 0.5, Some((0.0, -1.0)))[3].1, "down");
    assert_eq!(at(0.5, 0.5, Some((1.0, 1.0)))[3].1, "auto", "a way that is none of the four axes");
    assert!(glue_point_attributes(0, &GluePoint { x: 1e300, y: 0.5, way: None }, &frame).is_none(), "a place out of range is no element");
}

// ---- PolylineTo (odg-shapes R33, sections-geometry) -------------------------------------------------------------------------------

/// A `Geometry` section `ix` of a `RelMoveTo` to the share `start` and one `PolylineTo` to the end cells `end` (value, formula) through the constructor `a`.
fn polyline_section(ix: u32, start: (&str, &str), end: [(&str, Option<&str>); 2], a: Option<&str>) -> Section {
    let mut section = Section::new("Geometry", Some(ix));
    section.rows.push(rel("RelMoveTo", start.0, start.1));
    let mut r = Row { row_type: Some(Arc::from("PolylineTo")), ix: Some(2), ..Row::default() };
    for (name, (value, formula)) in ["X", "Y"].into_iter().zip(end) {
        r.cells.insert(CellName::new(name), Cell::read(formula, Some(value), Some("IN"), None, &mut 1_000));
    }
    if let Some(a) = a {
        r.cells.insert(CellName::new("A"), Cell::constant(Value::from_text(a)).with_unit("POLYLINE"));
    }
    section.rows.push(Arc::new(r));
    section
}

/// One path for a `PolylineTo` row of the points (0.25, 0.5) and (0.5, 0.25) of the frame to its bottom right corner, however its constructor says them: shares, lengths of the frame
/// of 2 by 1 and one of each, with the end as a formula of the size, a formula of another cell, and a length.
#[test]
fn a_polyline_row_is_written_as_the_lines_it_draws() {
    let path = "M 0 21600 L 5400 10800 10800 16200 21600 21600 N";
    let ends: [[(&str, Option<&str>); 2]; 4] = [
        BOTTOM_RIGHT,
        [("2", None), ("0", None)],
        [("2", Some("Width*1")), ("0", Some("Height*0"))],
        [("2", Some("MIN(Width,Height)*2")), ("0", None)],
    ];
    for a in [
        "POLYLINE(0,0,0.25,0.5,0.5,0.25)",
        "POLYLINE(1,1,0.5,0.5,1,0.25)",
        "POLYLINE(0,1,0.25,0.5,0.5,0.25)",
        "POLYLINE(1,0,0.5,0.5,1,0.25)",
        "POLYLINE(7,-1,0.5,0.5,1,0.25)",
        "polyline ( 0 , 0 , 0.25 , 0.5 , 0.5 , 0.25 )",
    ] {
        for end in ends {
            let o = new_outline(&framed(vec![polyline_section(0, ("0", "0"), end, Some(a))])).unwrap();
            assert_eq!(o.path, path, "{a} to {end:?}");
            assert!(!o.reader_form, "the reader gives the row back as `LineTo` rows: {a}");
            assert_eq!((o.subpaths, o.rows), (1, 4), "{a}: the move, the polyline and its two points");
        }
    }
    // No point before the end: one line.
    let o = new_outline(&framed(vec![polyline_section(0, ("0", "0"), BOTTOM_RIGHT, Some("POLYLINE(0,0)"))])).unwrap();
    assert_eq!(o.path, "M 0 21600 L 21600 21600 N");
    // An end that is a length beside the size is no end the writer writes, as it is none of a `LineTo` (an equation, which is not written yet).
    let beside = [("2", Some("Width*0.5+1 in")), ("0", None)];
    assert_eq!(new_outline(&framed(vec![polyline_section(0, ("0", "0"), beside, Some("POLYLINE(0,0,1,1)"))])).unwrap_err(), WORDS_FORM);
    // A polyline that begins a section has no pen.
    let mut first = Section::new("Geometry", Some(0));
    first.rows.push(Arc::clone(polyline_section(0, ("0", "0"), BOTTOM_RIGHT, Some("POLYLINE(0,0,1,1)")).rows.get(1).unwrap()));
    assert_eq!(new_outline(&framed(vec![first])).unwrap_err(), WORDS_FORM);
}

/// A polyline that goes back to where its section began closes with `Z`, whether its end says so as a share of the size or as a length whose share differs from the start's by a rounding.
#[test]
fn a_polyline_that_comes_back_to_its_start_closes() {
    let square = polyline_section(0, ("0", "0"), [("0", None), ("0", None)], Some("POLYLINE(0,0,1,0,1,1,0,1)"));
    let o = new_outline(&framed(vec![square])).unwrap();
    assert_eq!(o.path, "M 0 21600 L 21600 21600 21600 0 0 0 0 21600 Z N");
    // 0.3 in of a frame 3 in wide is 0.09999999999999999 of it, a rounding away from the share 0.1 the section starts at.
    let mut sheet = framed(vec![polyline_section(0, ("0.1", "0.1"), [("0.3", None), ("0.1", None)], Some("POLYLINE(0,0,0.9,0.1)"))]);
    sheet.cells.insert(CellName::new("Width"), Cell::read(None, Some("3"), Some("IN"), None, &mut 1_000));
    let o = new_outline(&sheet).unwrap();
    assert_eq!(o.path, "M 2160 19440 L 19440 19440 2160 19440 Z N");
}

/// Three sections of closed polygons with `NoLine` 1, one inside another: one set of three closed subpaths that is not stroked, which fills by even-odd.
#[test]
fn a_filled_area_of_several_sections_of_polylines_is_one_set() {
    let square = |ix: u32, a: f64, b: f64| {
        let mut s = polyline_section(
            ix,
            (&a.to_string(), &a.to_string()),
            [(&format!("{}", a * 2.0), None), (&a.to_string(), None)],
            Some(&format!("POLYLINE(0,0,{b},{a},{b},{b},{a},{b})")),
        );
        s.cells.insert(CellName::new("NoLine"), Cell::constant(Value::from_text("1")));
        s
    };
    let o = new_outline(&framed(vec![square(0, 0.0, 1.0), square(1, 0.25, 0.75), square(2, 0.375, 0.625)])).unwrap();
    assert_eq!(
        o.path,
        "M 0 21600 L 21600 21600 21600 0 0 0 0 21600 Z M 5400 16200 L 16200 16200 16200 5400 5400 5400 5400 16200 Z M 8100 13500 L 13500 13500 13500 8100 8100 8100 8100 13500 Z S N"
    );
    assert_eq!(o.subpaths, 3);
}

/// The text of `n` points, alternately the left bottom and the right top, as shares.
fn corners(n: usize) -> String {
    let mut a = String::from("POLYLINE(0,0");
    for i in 0..n {
        a.push_str(if i % 2 == 0 { ",0,0" } else { ",1,1" });
    }
    a.push(')');
    a
}

/// The constructor's own cap of points and the writer's cap of rows, which counts each point as a row: past either, the outline is refused as any outline too long is today.
#[test]
fn the_point_caps_hold() {
    let one = |points: usize| new_outline(&framed(vec![polyline_section(0, ("0", "0"), BOTTOM_RIGHT, Some(&corners(points)))]));
    assert!(one(diacraft_geom::MAX_CONSTRUCTOR_POINTS).is_ok(), "as many points as a constructor holds");
    assert_eq!(one(diacraft_geom::MAX_CONSTRUCTOR_POINTS + 1).unwrap_err(), WORDS_POLYLINE);
    // Two sections: the move, the polyline and its points of each come to the writer's most rows exactly, and one point more.
    let two = |second: usize| {
        new_outline(&framed(vec![
            polyline_section(0, ("0", "0"), BOTTOM_RIGHT, Some(&corners(diacraft_geom::MAX_CONSTRUCTOR_POINTS))),
            polyline_section(1, ("0", "0"), BOTTOM_RIGHT, Some(&corners(second))),
        ]))
    };
    let room = MOST_ROWS - (2 + diacraft_geom::MAX_CONSTRUCTOR_POINTS) - 2;
    assert_eq!(two(room).map(|o| o.rows).unwrap(), MOST_ROWS);
    assert_eq!(two(room + 1).unwrap_err(), WORDS_TOO_MANY);
    // Many rows of many points are refused at the row that passes the cap, however many follow.
    let many: Vec<Section> = (0..50).map(|i| polyline_section(i, ("0", "0"), BOTTOM_RIGHT, Some(&corners(10_000)))).collect();
    assert_eq!(new_outline(&framed(many)).unwrap_err(), WORDS_TOO_MANY);
}

/// A path longer than one attribute of a file may be is not written: a file with it could not be read back. Only an outline of polylines is held to it (an outline of `LineTo` rows is as
/// it was).
#[test]
fn a_polyline_path_longer_than_one_attribute_is_refused() {
    // 45,000 points of six decimals each: over a mebibyte of path.
    let mut a = String::from("POLYLINE(0,0");
    for i in 0..45_000u32 {
        let v = f64::from(i % 997) / 1013.0 + 1.0e-4;
        a.push_str(&format!(",{v},{v}"));
    }
    a.push(')');
    let long = new_outline(&framed(vec![polyline_section(0, ("0", "0"), BOTTOM_RIGHT, Some(&a))]));
    assert_eq!(long.unwrap_err(), WORDS_TOO_MANY);
}

/// A constructor that cannot be read is refused in words: an odd number of values, a number that is not finite or is out of range, an empty cell, a cell that is not there, a call of
/// another name, and lengths on a shape with no size.
#[test]
fn an_unreadable_polyline_is_refused_in_words() {
    let at = |a: Option<&str>| new_outline(&framed(vec![polyline_section(0, ("0", "0"), BOTTOM_RIGHT, a)]));
    for a in [
        "POLYLINE(0,0,0.25)",
        "POLYLINE(0)",
        "POLYLINE(0,0,1e999,0)",
        "POLYLINE(0,0,NaN,0)",
        "POLYLINE(0,0,0,inf)",
        "POLYLINE(0,0,0,x)",
        "POLYLINE",
        "POLYLINE(0,0,1,1",
        "LINE(0,0,1,1)",
        "",
        "   ",
    ] {
        assert_eq!(at(Some(a)).unwrap_err(), WORDS_POLYLINE, "{a:?}");
    }
    assert_eq!(at(None).unwrap_err(), WORDS_POLYLINE, "no `A` cell");
    assert_eq!(at(Some("POLYLINE(0,0,1e300,0)")).unwrap_err(), WORDS_RANGE);
    assert_eq!(at(Some("POLYLINE(1,1,1e300,0)")).unwrap_err(), WORDS_RANGE);
    // Lengths on a shape with no size: nothing to work a share out in.
    let sheet = sheet(polyline_section(0, ("0", "0"), BOTTOM_RIGHT, Some("POLYLINE(1,1,1,1)")).rows.to_vec());
    assert_eq!(new_outline(&sheet).unwrap_err(), WORDS_FORM);
}
