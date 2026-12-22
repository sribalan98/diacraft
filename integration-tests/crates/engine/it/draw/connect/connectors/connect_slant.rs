//! A connector glued to the whole of two boxes on a slant from each other or sharing a stretch of one axis, as the
//! reference was read: give the boxes and the ends, drawn and where one Rotate Right leaves them,
//! and for fresh connectors drawn either way. The places are set here directly, and a straight connector keeps the pair of places nearest each other.
//!
//! A diamond, a circle or a triangle side by side with a box: the leg through the middle of the shared stretch ends where
//! it meets the outline the shape draws, at each height from level to 0.4 in higher, from either end, on a diamond turned a quarter turn and on the
//! diamond member of a group. `ShapeFixedCode` 128 keeps the end on the box, and outlines that no line of the stretch meets near their box sides take
//! the rules of boxes that overlap. A connector DiaCraft routes between such outlines, from the tasks of a BPMN draft beside an
//! inclusive gateway that shares an eighth of an inch of height with them, ends at the nearest point on the side that faces the other shape, its
//! route between the two.

use diacraft_engine::Session;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape, shape_with};
use serde_json::json;

use crate::draw::connect::connectors::connect_whole::reopened;
use crate::draw::shapes::edit::{doc, id_of, num, route};
use crate::draw::shapes::edit_foreign::{Dir, box_master};
use crate::{check_session, run};

/// A and B as drawn, and as one Rotate Right leaves them.
const DRAWN: [P; 2] = [(1.0, 9.0), (9.25, 1.0625)];
const TURNED: [P; 2] = [(9.59375, 8.65625), (0.65625, 1.40625)];

/// The begin and the end for each: the middles of the bottom side of A and of the left side of B, then of the bottom side of A and of the right side of B.
const DRAWN_ENDS: [P; 2] = [(1.0, 8.5), (8.25, 1.0625)];
const TURNED_ENDS: [P; 2] = [(9.59375, 8.15625), (1.65625, 1.40625)];

/// The page: 12 by 12 inches.
const PAGE: &str = r#"<Cell N="PageWidth" V="12"/><Cell N="PageHeight" V="12"/>"#;

/// A and B, as drawn and where one Rotate Right leaves them, and the ends read for each.
const SIDE_BY_SIDE: [P; 2] = [(3.0, 6.0), (6.0, 6.5)];
const SIDE_BY_SIDE_TURNED: [P; 2] = [(4.25, 7.25), (4.75, 5.25)];
const SIDE_BY_SIDE_ENDS: [P; 2] = [(4.0, 6.25), (5.0, 6.25)];
const SIDE_BY_SIDE_TURNED_ENDS: [P; 2] = [(4.5, 6.75), (4.5, 5.75)];

/// A second pair: A (3, 8) and B (4.5, 3), which share x 3.5 to 4, and where one Rotate Right leaves them, A (6.75, 6.25) and B (0.75, 4.75), a long,
/// low slant; and the ends read for each.
const SECOND: [P; 2] = [(3.0, 8.0), (4.5, 3.0)];
const SECOND_TURNED: [P; 2] = [(6.75, 6.25), (0.75, 4.75)];
const SECOND_ENDS: [P; 2] = [(3.75, 7.5), (3.75, 3.5)];
const SECOND_TURNED_ENDS: [P; 2] = [(6.75, 5.75), (1.75, 4.75)];

/// A (2, 8) and B (9, 7), which touch up and down, and the ends drawn from A to B and, the begin's box at B's place, from B to A; A (2, 8) and
/// B (6, 5.5), apart both ways; A (2, 9) and B (3.5, 3), which share x 2.5 to 3.
const TOUCHING: [P; 2] = [(2.0, 8.0), (9.0, 7.0)];
const TOUCHING_ENDS: [P; 2] = [(3.0, 8.0), (9.0, 7.5)];
const TOUCHING_BACK_ENDS: [P; 2] = [(8.0, 7.0), (2.0, 7.5)];
const APART: [P; 2] = [(2.0, 8.0), (6.0, 5.5)];
const APART_ENDS: [P; 2] = [(2.0, 7.5), (5.0, 5.5)];
const SHARING_HALF: [P; 2] = [(2.0, 9.0), (3.5, 3.0)];
const SHARING_HALF_ENDS: [P; 2] = [(2.75, 8.5), (2.75, 3.5)];

/// A (2, 8) and B (10, 6.75), a quarter inch apart up and down and 6 in across, and the ends read for a fresh connector. Its other pair is the second
/// pair as one Rotate Right leaves it, half an inch apart up and down, with the ends read there.
const QUARTER_APART: [P; 2] = [(2.0, 8.0), (10.0, 6.75)];
const QUARTER_APART_ENDS: [P; 2] = [(3.0, 8.0), (10.0, 7.25)];

/// A (2, 8) and B (10, 6.625), three eighths of an inch apart up and down, and the ends read for a fresh connector.
const THREE_EIGHTHS_APART: [P; 2] = [(2.0, 8.0), (10.0, 6.625)];
const THREE_EIGHTHS_APART_ENDS: [P; 2] = [(3.0, 8.0), (10.0, 7.125)];

/// A (2, 8) and B (4.5, 6.75), a quarter inch apart up and down and half an inch across, and the ends read for a fresh connector: the gap up and
/// down decides, not its ratio to the gap across.
const NEAR_ACROSS: [P; 2] = [(2.0, 8.0), (4.5, 6.75)];
const NEAR_ACROSS_ENDS: [P; 2] = [(3.0, 8.0), (4.5, 7.25)];

/// The marker row of a connector DiaCraft routes (`User.DiaCraftRoute`), as one it drew holds.
const ROUTE_MARKER: &str = r#"<Section N="User"><Row N="DiaCraftRoute"><Cell N="Value" V="1"/></Row></Section>"#;

/// The pins of the BPMN draft's Print, its Publish below, and the inclusive gateway to their right: Print shares y 6.125 to 6.25 with the gateway, Publish y 5.5 to 5.625.
const PRINT: P = (3.0, 6.5);
const PUBLISH: P = (3.0, 5.25);
const GATEWAY: P = (4.5, 5.875);

/// What a shape side by side with a box draws in its frame: a diamond whose corners are the middles of its sides, the ellipse that fills it, a
/// triangle pointing up or down, or its box.
#[derive(Clone, Copy, Debug)]
enum Outline {
    Diamond,
    Ellipse,
    Triangle,
    PointingDown,
    Box,
}

type P = (f64, f64);

/// A box of 2 by 1 with a connection point at the middle of each side (the box master: 0 right, 1 left, 2 top, 3 bottom), as a drawn rectangle has, with its pin at (`x`, `y`).
fn pointed(id: u32, (x, y): P) -> String {
    shape_with(id, r#" Master="7""#, &format!(r#"<Cell N="PinX" V="{x}"/><Cell N="PinY" V="{y}"/>"#))
}

/// A box of 2 by 1 with no connection point, with its pin at (`x`, `y`).
fn plain(id: u32, (x, y): P) -> String {
    let cells = format!(
        r#"<Cell N="PinX" V="{x}"/><Cell N="PinY" V="{y}"/><Cell N="Width" V="2"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="1" F="Width*0.5"/><Cell N="LocPinY" V="0.5" F="Height*0.5"/>"#
    );
    let outline = r#"<Section N="Geometry" IX="0"><Cell N="NoFill" V="0"/><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="2"><Cell N="X" V="2"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="3"><Cell N="X" V="2"/><Cell N="Y" V="1"/></Row><Row T="LineTo" IX="4"><Cell N="X" V="0"/><Cell N="Y" V="1"/></Row><Row T="LineTo" IX="5"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row></Section>"#;
    shape(id, &format!("{cells}{outline}"))
}

/// Connector `id` as a file holds it, glued from the whole of shape 1, its begin saved at `from`, to the whole of shape 2, its end saved at `to`: the formula of that glue in each
/// end, a trigger that names each shape, `ToPart` 3, and `ShapeRouteStyle` `style`, with the cells and sections `more` besides (the route marker of a connector DiaCraft
/// routes). → the shape and its two `Connect` elements.
fn connector(id: u32, from: P, to: P, style: u32, more: &str) -> (String, String) {
    let (mut cells, mut rows) = (more.to_owned(), String::new());
    for (target, at, x, y, from_part, own, other) in
        [(1, from, "BeginX", "BeginY", 9, "BegTrigger", "EndTrigger"), (2, to, "EndX", "EndY", 12, "EndTrigger", "BegTrigger")]
    {
        let formula = format!("_WALKGLUE({own},{other},WalkPreference)");
        cells += &format!(r#"<Cell N="{own}" V="2" F="_XFTRIGGER(Sheet.{target}!EventXFMod)"/>"#);
        cells += &format!(r#"<Cell N="{x}" V="{}" F="{formula}"/><Cell N="{y}" V="{}" F="{formula}"/>"#, at.0, at.1);
        rows += &format!(r#"<Connect FromSheet="{id}" FromCell="{x}" FromPart="{from_part}" ToSheet="{target}" ToCell="PinX" ToPart="3"/>"#);
    }
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let (width, angle) = (dx.hypot(dy), dy.atan2(dx));
    let (px, py, half) = ((from.0 + to.0) / 2.0, (from.1 + to.1) / 2.0, width / 2.0);
    cells += &format!(
        r#"<Cell N="PinX" V="{px}" F="(BeginX+EndX)/2"/><Cell N="PinY" V="{py}" F="(BeginY+EndY)/2"/><Cell N="Width" V="{width}" F="SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"/>"#
    );
    cells += &format!(
        r#"<Cell N="Height" V="0"/><Cell N="LocPinX" V="{half}" F="Width*0.5"/><Cell N="LocPinY" V="0" F="Height*0.5"/><Cell N="Angle" V="{angle}" F="ATAN2(EndY-BeginY,EndX-BeginX)"/>"#
    );
    cells += &format!(
        r#"<Cell N="ObjType" V="2"/><Cell N="ShapeRouteStyle" V="{style}"/><Section N="Geometry" IX="0"><Cell N="NoFill" V="1"/><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="2"><Cell N="X" V="{width}"/><Cell N="Y" V="0"/></Row></Section>"#
    );
    (shape(id, &cells), rows)
}

/// A drawing of the boxes `boxes` (shapes 1 and 2) and, when `style` is given, connector 3 of that style glued to the whole of both, saved where DiaCraft's rule put it when A
/// was one inch higher: opened, then A set to its place, which places the ends again.
fn opened(boxes: &str, style: Option<u32>) -> (Session, Dir) {
    opened_with(boxes, style, "")
}

/// [`opened`], connector 3 holding the cells and sections `more` besides.
fn opened_with(boxes: &str, style: Option<u32>, more: &str) -> (Session, Dir) {
    let (shapes, connects) = match style {
        Some(style) => {
            let (c, rows) = connector(3, (2.0, 10.0), (8.25, 1.0625), style, more);
            (format!("{boxes}{c}"), rows)
        }
        None => (boxes.to_owned(), String::new()),
    };
    let page = PageSpec::new(1, "Page-1").sheet(PAGE).shapes(&shapes).connects(&connects);
    let dir = Dir::new();
    let path = dir.path("slant.vsdx");
    std::fs::write(&path, VsdxBuilder::new().master(MasterSpec::new(7, "Box").shapes(&box_master())).page(page).build()).unwrap();
    (reopened(&path), dir)
}

/// Boxes A (1) one inch above its place and B (2) at its place, each with points or with none.
fn boxes(with_points: bool) -> String {
    let (a, b) = ((DRAWN[0].0, DRAWN[0].1 + 1.0), DRAWN[1]);
    if with_points { format!("{}{}", pointed(1, a), pointed(2, b)) } else { format!("{}{}", plain(1, a), plain(2, b)) }
}

/// Sets the pin of shape `id`.
fn put(s: &mut Session, id: u32, (x, y): P) {
    for (cell, v) in [("PinX", x), ("PinY", y)] {
        run(s, "sheet.set_cell", json!({"id": id, "cell": cell, "formula": format!("{v} in")}));
    }
}

fn near(a: P, b: P) -> bool {
    (a.0 - b.0).abs() < 1.0e-6 && (a.1 - b.1).abs() < 1.0e-6
}

/// The begin and the end of connector `c`.
fn ends(s: &Session, c: u32) -> [P; 2] {
    let d = doc(s);
    [(num(d, c, "BeginX"), num(d, c, "BeginY")), (num(d, c, "EndX"), num(d, c, "EndY"))]
}

/// The shape and the `ToPart` of each end of connector `c`, the begin and then the end.
fn glue(s: &Session, c: u32) -> Vec<(u32, u32)> {
    let page = doc(s).page(1).unwrap();
    ["BeginX", "EndX"]
        .iter()
        .flat_map(|cell| {
            page.connects.iter().filter(move |r| r.from_sheet == c && r.from_cell.as_deref() == Some(*cell)).map(|r| (r.to_sheet, r.to_part.unwrap()))
        })
        .collect()
}

/// Asserts that connector `c` is glued to the whole of A and of B, has its ends at `want`, and is one straight leg between them.
fn assert_straight(what: &str, s: &Session, c: u32, want: [P; 2]) {
    assert_eq!(glue(s, c), [(1, 3), (2, 3)], "{what}: both ends are glued to the whole of their boxes");
    let got = ends(s, c);
    assert!(near(got[0], want[0]) && near(got[1], want[1]), "{what}: the ends are at {got:?}, the census read {want:?}");
    let line = route(doc(s), c);
    let on_leg = |p: &P| {
        let (lo, hi) = ((want[0].0.min(want[1].0), want[0].1.min(want[1].1)), (want[0].0.max(want[1].0), want[0].1.max(want[1].1)));
        p.0 > lo.0 - 1.0e-6 && p.0 < hi.0 + 1.0e-6 && p.1 > lo.1 - 1.0e-6 && p.1 < hi.1 + 1.0e-6
    };
    assert!(
        line.len() >= 2 && near(line[0], want[0]) && near(line[line.len() - 1], want[1]) && line.iter().all(on_leg),
        "{what}: the route {line:?} is not one leg from {:?} to {:?}",
        want[0],
        want[1]
    );
    assert_eq!(check_session(s), Ok(()), "{what}");
}

/// Asserts that connector `c` is glued to the whole of A and of B, has its ends at `want`, and goes from the one to the other in one bend, upright out of A and level into B.
fn assert_one_bend(what: &str, s: &Session, c: u32, want: [P; 2]) {
    assert_bend(what, s, c, want, (want[0].0, want[1].1));
}

/// Asserts the same with the bend the other way: level out of A and upright into B.
fn assert_one_bend_level(what: &str, s: &Session, c: u32, want: [P; 2]) {
    assert_bend(what, s, c, want, (want[1].0, want[0].1));
}

/// Asserts that connector `c` is glued to the whole of A and of B, has its ends at `want`, and goes from the one to the other in one bend at `corner`.
fn assert_bend(what: &str, s: &Session, c: u32, want: [P; 2], corner: P) {
    assert_eq!(glue(s, c), [(1, 3), (2, 3)], "{what}: both ends are glued to the whole of their boxes");
    let got = ends(s, c);
    assert!(near(got[0], want[0]) && near(got[1], want[1]), "{what}: the ends are at {got:?}, the census read {want:?}");
    let line = route(doc(s), c);
    assert!(
        line.len() == 3 && near(line[0], want[0]) && near(line[1], corner) && near(line[2], want[1]),
        "{what}: the route {line:?} is not one bend from {:?} through {corner:?} to {:?}",
        want[0],
        want[1]
    );
    assert_eq!(check_session(s), Ok(()), "{what}");
}

#[test]
fn a_connector_glued_to_the_whole_of_two_boxes_on_a_slant_leaves_the_first_by_its_bottom_and_enters_the_second_from_the_side_as_the_census_read_it() {
    let (mut s, _dir) = opened(&boxes(true), Some(1));
    put(&mut s, 1, DRAWN[0]);
    assert_one_bend("as drawn", &s, 3, DRAWN_ENDS);
    put(&mut s, 1, TURNED[0]);
    put(&mut s, 2, TURNED[1]);
    assert_one_bend("where a Rotate Right leaves them", &s, 3, TURNED_ENDS);
}

#[test]
fn boxes_with_no_connection_point_take_the_middles_of_the_same_sides() {
    let (mut s, _dir) = opened(&boxes(false), Some(1));
    put(&mut s, 1, DRAWN[0]);
    assert_one_bend("as drawn", &s, 3, DRAWN_ENDS);
    put(&mut s, 1, TURNED[0]);
    put(&mut s, 2, TURNED[1]);
    assert_one_bend("where a Rotate Right leaves them", &s, 3, TURNED_ENDS);
}

#[test]
fn a_connector_made_between_two_boxes_with_no_connection_point_on_a_slant_takes_the_same_sides() {
    let (mut s, _dir) = opened(&boxes(false), None);
    put(&mut s, 1, DRAWN[0]);
    let made = run(&mut s, "connector.add", json!({"page": 1, "from": {"id": 1}, "to": {"id": 2}}));
    assert_eq!((made["begin"].clone(), made["end"].clone()), (json!({"id": 1, "point": null}), json!({"id": 2, "point": null})), "{made}");
    let c = id_of(&made);
    assert_one_bend("made", &s, c, DRAWN_ENDS);
    put(&mut s, 1, TURNED[0]);
    put(&mut s, 2, TURNED[1]);
    assert_one_bend("where a Rotate Right leaves them", &s, c, TURNED_ENDS);
}

#[test]
fn a_straight_connector_on_the_same_slant_keeps_the_pair_of_points_nearest_each_other() {
    // Straight (ShapeRouteStyle 2) is no right-angle route: the right side of A and the left side of B, nearest each other; after the turn the left side of A and the right side of B.
    let (mut s, _dir) = opened(&boxes(true), Some(2));
    put(&mut s, 1, DRAWN[0]);
    let got = ends(&s, 3);
    assert!(near(got[0], (2.0, 9.0)) && near(got[1], (8.25, 1.0625)), "as drawn: {got:?}");
    put(&mut s, 1, TURNED[0]);
    put(&mut s, 2, TURNED[1]);
    let got = ends(&s, 3);
    assert!(near(got[0], (8.59375, 8.65625)) && near(got[1], (1.65625, 1.40625)), "turned: {got:?}");
    assert_eq!(glue(&s, 3), [(1, 3), (2, 3)]);
}

#[test]
fn a_connector_glued_to_the_whole_of_two_boxes_that_share_a_stretch_runs_straight_through_its_middle_as_the_census_read_it() {
    for with_points in [true, false] {
        let (mut s, _dir) = opened(&boxes(with_points), Some(1));
        put(&mut s, 2, SIDE_BY_SIDE[1]);
        put(&mut s, 1, SIDE_BY_SIDE[0]);
        assert_straight(&format!("side by side (points {with_points})"), &s, 3, SIDE_BY_SIDE_ENDS);
        put(&mut s, 1, SIDE_BY_SIDE_TURNED[0]);
        put(&mut s, 2, SIDE_BY_SIDE_TURNED[1]);
        assert_straight(&format!("where a Rotate Right leaves them (points {with_points})"), &s, 3, SIDE_BY_SIDE_TURNED_ENDS);
    }
}

#[test]
fn the_second_census_pair_runs_straight_through_the_shared_stretch_and_on_a_long_low_slant_leaves_the_first_box_downward() {
    for with_points in [true, false] {
        let (mut s, _dir) = opened(&boxes(with_points), Some(1));
        put(&mut s, 1, SECOND[0]);
        put(&mut s, 2, SECOND[1]);
        assert_straight(&format!("sharing x 3.5 to 4 (points {with_points})"), &s, 3, SECOND_ENDS);
        put(&mut s, 1, SECOND_TURNED[0]);
        put(&mut s, 2, SECOND_TURNED[1]);
        assert_one_bend(&format!("a long, low slant (points {with_points})"), &s, 3, SECOND_TURNED_ENDS);
    }
}

#[test]
fn a_connector_made_between_two_boxes_that_share_a_stretch_runs_straight_through_its_middle() {
    let (mut s, _dir) = opened(&boxes(false), None);
    put(&mut s, 2, SIDE_BY_SIDE[1]);
    put(&mut s, 1, SIDE_BY_SIDE[0]);
    let c = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"id": 1}, "to": {"id": 2}})));
    assert_straight("made", &s, c, SIDE_BY_SIDE_ENDS);
    put(&mut s, 1, SIDE_BY_SIDE_TURNED[0]);
    put(&mut s, 2, SIDE_BY_SIDE_TURNED[1]);
    assert_straight("where a Rotate Right leaves them", &s, c, SIDE_BY_SIDE_TURNED_ENDS);
}

#[test]
fn boxes_that_share_a_little_of_an_axis_are_joined_through_the_middle_of_it_and_not_at_their_points() {
    // B below A and three quarters of a box to the right: the two share x 1.5 to 2, so the leg runs down x 1.75, off the points at the middles of the sides.
    let (mut s, _dir) = opened(&boxes(true), Some(1));
    put(&mut s, 2, (2.5, 2.0));
    put(&mut s, 1, DRAWN[0]);
    assert_straight("sharing half an inch", &s, 3, [(1.75, 8.5), (1.75, 2.5)]);
}

#[test]
fn boxes_that_touch_up_and_down_are_left_by_the_side_and_boxes_apart_both_ways_by_the_bottom_as_census_c_routeside_1_read_them() {
    for with_points in [true, false] {
        let (mut s, _dir) = opened(&boxes(with_points), Some(1));
        put(&mut s, 1, TOUCHING[0]);
        put(&mut s, 2, TOUCHING[1]);
        assert_one_bend_level(&format!("touching, from A to B (points {with_points})"), &s, 3, TOUCHING_ENDS);
        put(&mut s, 2, (TOUCHING[0].0, TOUCHING[0].1 + 3.0));
        put(&mut s, 1, TOUCHING[1]);
        put(&mut s, 2, TOUCHING[0]);
        assert_one_bend_level(&format!("touching, from B to A (points {with_points})"), &s, 3, TOUCHING_BACK_ENDS);
        put(&mut s, 1, APART[0]);
        put(&mut s, 2, APART[1]);
        assert_one_bend(&format!("apart both ways (points {with_points})"), &s, 3, APART_ENDS);
        put(&mut s, 1, SHARING_HALF[0]);
        put(&mut s, 2, SHARING_HALF[1]);
        assert_straight(&format!("sharing x 2.5 to 3 (points {with_points})"), &s, 3, SHARING_HALF_ENDS);
    }
}

#[test]
fn a_connector_made_from_either_of_two_boxes_that_touch_up_and_down_leaves_it_by_the_side_that_faces_the_other() {
    for (begin_box, end_box, want) in [(TOUCHING[0], TOUCHING[1], TOUCHING_ENDS), (TOUCHING[1], TOUCHING[0], TOUCHING_BACK_ENDS)] {
        let (mut s, _dir) = opened(&boxes(false), None);
        put(&mut s, 2, end_box);
        put(&mut s, 1, begin_box);
        let made = run(&mut s, "connector.add", json!({"page": 1, "from": {"id": 1}, "to": {"id": 2}}));
        assert_eq!((made["begin"].clone(), made["end"].clone()), (json!({"id": 1, "point": null}), json!({"id": 2, "point": null})), "{made}");
        assert_one_bend_level(&format!("made from {begin_box:?}"), &s, id_of(&made), want);
    }
}

#[test]
fn boxes_half_an_inch_apart_up_and_down_are_left_by_the_bottom_and_three_eighths_or_a_quarter_apart_by_the_side_as_the_census_read_them() {
    for with_points in [true, false] {
        let (mut s, _dir) = opened(&boxes(with_points), Some(1));
        put(&mut s, 1, SECOND_TURNED[0]);
        put(&mut s, 2, SECOND_TURNED[1]);
        assert_one_bend(&format!("half an inch apart (points {with_points})"), &s, 3, SECOND_TURNED_ENDS);
        put(&mut s, 1, QUARTER_APART[0]);
        put(&mut s, 2, QUARTER_APART[1]);
        assert_one_bend_level(&format!("a quarter inch apart (points {with_points})"), &s, 3, QUARTER_APART_ENDS);
        put(&mut s, 2, THREE_EIGHTHS_APART[1]);
        assert_one_bend_level(&format!("three eighths of an inch apart (points {with_points})"), &s, 3, THREE_EIGHTHS_APART_ENDS);
        put(&mut s, 2, NEAR_ACROSS[1]);
        assert_one_bend_level(&format!("a quarter inch apart, half an inch across (points {with_points})"), &s, 3, NEAR_ACROSS_ENDS);
    }
}

#[test]
fn a_connector_made_between_boxes_half_an_inch_apart_up_and_down_leaves_by_the_bottom_and_three_eighths_or_a_quarter_apart_by_the_side() {
    for (pair, want, level) in [
        (SECOND_TURNED, SECOND_TURNED_ENDS, false),
        (QUARTER_APART, QUARTER_APART_ENDS, true),
        (THREE_EIGHTHS_APART, THREE_EIGHTHS_APART_ENDS, true),
        (NEAR_ACROSS, NEAR_ACROSS_ENDS, true),
    ] {
        let (mut s, _dir) = opened(&boxes(false), None);
        put(&mut s, 2, pair[1]);
        put(&mut s, 1, pair[0]);
        let c = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"id": 1}, "to": {"id": 2}})));
        let what = format!("made between {pair:?}");
        if level { assert_one_bend_level(&what, &s, c, want) } else { assert_one_bend(&what, &s, c, want) }
    }
}

/// Shape `id`, `w` by `h`, with its pin at (`x`, `y`), drawing `outline`, with the cells `more` besides.
fn outlined(id: u32, (x, y): P, (w, h): P, outline: Outline, more: &str) -> String {
    let cells = format!(
        r#"<Cell N="PinX" V="{x}"/><Cell N="PinY" V="{y}"/><Cell N="Width" V="{w}"/><Cell N="Height" V="{h}"/><Cell N="LocPinX" V="{}" F="Width*0.5"/><Cell N="LocPinY" V="{}" F="Height*0.5"/>{more}"#,
        w / 2.0,
        h / 2.0
    );
    let polygon = |points: &[P]| {
        let mut rows = String::new();
        for (ix, (px, py)) in (1..).zip(points.iter().chain(points.first())) {
            let kind = if ix == 1 { "MoveTo" } else { "LineTo" };
            rows += &format!(r#"<Row T="{kind}" IX="{ix}"><Cell N="X" V="{px}"/><Cell N="Y" V="{py}"/></Row>"#);
        }
        rows
    };
    let rows = match outline {
        Outline::Diamond => polygon(&[(w / 2.0, 0.0), (w, h / 2.0), (w / 2.0, h), (0.0, h / 2.0)]),
        Outline::Triangle => polygon(&[(0.0, 0.0), (w, 0.0), (w / 2.0, h)]),
        Outline::PointingDown => polygon(&[(0.0, h), (w, h), (w / 2.0, 0.0)]),
        Outline::Box => polygon(&[(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)]),
        Outline::Ellipse => format!(
            r#"<Row T="Ellipse" IX="1"><Cell N="X" V="{}"/><Cell N="Y" V="{}"/><Cell N="A" V="{w}"/><Cell N="B" V="{}"/><Cell N="C" V="{}"/><Cell N="D" V="{h}"/></Row>"#,
            w / 2.0,
            h / 2.0,
            h / 2.0,
            w / 2.0
        ),
    };
    shape(id, &format!(r#"{cells}<Section N="Geometry" IX="0"><Cell N="NoFill" V="0"/>{rows}</Section>"#))
}

/// A right-angle connector glued to the whole of a 2 by 1 box at (3, 6) and of a shape drawing `outline` at (6, 6 + `rise`), `size` big, to its right, with the cells `more`:
/// from the box to the shape, or, with `back`, from the shape to the box. The shape that is the connector's begin is put in its place last, which places the ends.
fn beside(outline: Outline, size: P, rise: f64, more: &str, back: bool) -> (Session, Dir) {
    let (boxed, other) = ((3.0, 6.0), (6.0, 6.0 + rise));
    let (first, second) = if back { (other, boxed) } else { (boxed, other) };
    let raised = (first.0, first.1 + 1.0);
    let shapes = if back {
        format!("{}{}", outlined(1, raised, size, outline, more), plain(2, second))
    } else {
        format!("{}{}", plain(1, raised), outlined(2, second, size, outline, more))
    };
    let (mut s, dir) = opened(&shapes, Some(1));
    put(&mut s, 1, first);
    (s, dir)
}

/// Where the leg through the middle of the stretch, at height 6 + `rise` / 2, meets `outline`, whose box has its left side at x 5 and its middle at height 6 + `rise`.
fn on_outline(outline: Outline, rise: f64) -> f64 {
    match outline {
        Outline::Diamond => 5.0 + rise,
        Outline::Ellipse => 6.0 - (0.25 - (rise / 2.0) * (rise / 2.0)).sqrt(),
        Outline::Triangle => 5.5 - rise / 2.0,
        Outline::PointingDown => 5.5 + rise / 2.0,
        Outline::Box => 5.0,
    }
}

#[test]
fn a_leg_between_a_box_and_a_diamond_a_circle_or_a_triangle_side_by_side_ends_on_the_outline_at_each_height_either_way() {
    for (outline, size) in [(Outline::Diamond, (2.0, 1.0)), (Outline::Ellipse, (1.0, 1.0)), (Outline::Triangle, (2.0, 1.0))] {
        for step in 0..=4 {
            let rise = f64::from(step) / 10.0;
            // The leg at the middle of the stretch the boxes share, y 5.5 + rise to 6.5; the box's end on its right side, the shape's on the outline it draws.
            let (y, x) = (6.0 + rise / 2.0, on_outline(outline, rise));
            let (s, _dir) = beside(outline, size, rise, "", false);
            assert_straight(&format!("{outline:?} raised {rise} in"), &s, 3, [(4.0, y), (x, y)]);
            let (s, _dir) = beside(outline, size, rise, "", true);
            assert_straight(&format!("from the {outline:?} raised {rise} in"), &s, 3, [(x, y), (4.0, y)]);
        }
    }
}

#[test]
fn a_leg_ends_on_a_diamond_turned_a_quarter_turn() {
    // A diamond 1 by 2 turned a quarter turn stands on the page as the diamond 2 by 1 does.
    let turned = r#"<Cell N="Angle" V="1.5707963267948966"/>"#;
    let (s, _dir) = beside(Outline::Diamond, (1.0, 2.0), 0.2, turned, false);
    assert_straight("a turned diamond", &s, 3, [(4.0, 6.1), (5.2, 6.1)]);
    let (s, _dir) = beside(Outline::Diamond, (1.0, 2.0), 0.2, turned, true);
    assert_straight("from a turned diamond", &s, 3, [(5.2, 6.1), (4.0, 6.1)]);
}

#[test]
fn a_shape_whose_glue_goes_to_its_box_keeps_the_end_on_its_box() {
    // ShapeFixedCode 128: glue to the shape goes to its alignment box, not its outline.
    let (s, _dir) = beside(Outline::Diamond, (2.0, 1.0), 0.2, r#"<Cell N="ShapeFixedCode" V="128"/>"#, false);
    assert_straight("ShapeFixedCode 128", &s, 3, [(4.0, 6.1), (5.0, 6.1)]);
}

#[test]
fn outlines_that_no_line_of_the_shared_stretch_meets_near_their_sides_take_the_rules_of_boxes_that_overlap() {
    // A triangle pointing down, raised 0.4 in: through the middle of the stretch, y 6.2, its side is 0.7 in into a box 2 in wide, and the stretch holds none of its
    // corners. The ends go where puts them on two shapes with no connection point: the point of each outline nearest the middle of the other, the box's
    // right side at (4.0, 6.4) and the triangle's upper left corner at (5.0, 6.9), which is on its outline where the middle of its box's left side, (5.0, 6.0), was not (round 3).
    assert!((on_outline(Outline::PointingDown, 0.4) - 5.0 - 0.7).abs() < 1.0e-12);
    let (s, _dir) = beside(Outline::PointingDown, (2.0, 1.0), 0.4, "", false);
    assert_eq!(glue(&s, 3), [(1, 3), (2, 3)]);
    let got = ends(&s, 3);
    assert!(near(got[0], (4.0, 6.4)) && near(got[1], (5.0, 6.9)), "{got:?}");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_leg_ends_on_the_diamond_a_group_draws_and_not_on_the_name_box_that_paints_nothing() {
    // A figure as a group: a diamond member and a member of the group's size that draws no line and no fill and holds the name.
    let members = format!(
        "{}{}",
        outlined(4, (1.0, 0.5), (2.0, 1.0), Outline::Diamond, ""),
        outlined(5, (1.0, 0.5), (2.0, 1.0), Outline::Box, r#"<Cell N="LinePattern" V="0"/><Cell N="FillPattern" V="0"/>"#)
    );
    let cells = r#"<Cell N="PinX" V="6"/><Cell N="PinY" V="6.2"/><Cell N="Width" V="2"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="1" F="Width*0.5"/><Cell N="LocPinY" V="0.5" F="Height*0.5"/>"#;
    let figure = shape_with(2, r#" Type="Group""#, &format!("{cells}<Shapes>{members}</Shapes>"));
    let (mut s, _dir) = opened(&format!("{}{figure}", plain(1, (3.0, 7.0))), Some(1));
    put(&mut s, 1, (3.0, 6.0));
    assert_straight("a group's diamond", &s, 3, [(4.0, 6.1), (5.2, 6.1)]);
}

/// A `Connection` section of the points (`x`, `y`, `dir_x`, `dir_y`) in their rows' order.
fn connection(points: &[(f64, f64, f64, f64)]) -> String {
    let mut rows = String::new();
    for (ix, (x, y, dx, dy)) in points.iter().enumerate() {
        rows += &format!(r#"<Row IX="{ix}"><Cell N="X" V="{x}"/><Cell N="Y" V="{y}"/><Cell N="DirX" V="{dx}"/><Cell N="DirY" V="{dy}"/></Row>"#);
    }
    format!(r#"<Section N="Connection">{rows}</Section>"#)
}

/// A BPMN task of 1 by 0.75 in with its pin at `at`: a box with a point at each quarter of each side, facing out, in the rows' order of the BPMN stencil's task (left, top,
/// right, bottom; the four first rows are not LibreOffice's four standard points).
fn task(id: u32, at: P) -> String {
    let (w, h) = (1.0, 0.75);
    let points = connection(&[
        (0.0, 0.25 * h, -1.0, 0.0),
        (0.0, 0.5 * h, -1.0, 0.0),
        (0.0, 0.75 * h, -1.0, 0.0),
        (0.25 * w, h, 0.0, 1.0),
        (0.5 * w, h, 0.0, 1.0),
        (0.75 * w, h, 0.0, 1.0),
        (w, 0.75 * h, 1.0, 0.0),
        (w, 0.5 * h, 1.0, 0.0),
        (w, 0.25 * h, 1.0, 0.0),
        (0.75 * w, 0.0, 0.0, -1.0),
        (0.5 * w, 0.0, 0.0, -1.0),
        (0.25 * w, 0.0, 0.0, -1.0),
    ]);
    outlined(id, at, (w, h), Outline::Box, &points)
}

/// A BPMN gateway of 1 by 0.75 in with its pin at `at`: a diamond with a point at each corner, facing out (top, right, bottom, left, the BPMN stencil's rows).
fn gateway(id: u32, at: P) -> String {
    let (w, h) = (1.0, 0.75);
    let points = connection(&[(0.5 * w, h, 0.0, 1.0), (w, 0.5 * h, 1.0, 0.0), (0.5 * w, 0.0, 0.0, -1.0), (0.0, 0.5 * h, -1.0, 0.0)]);
    outlined(id, at, (w, h), Outline::Diamond, &points)
}

#[test]
fn a_connector_diacraft_routes_from_a_task_to_a_gateway_beside_it_leaves_the_side_that_faces_the_gateway_either_way() {
    // Through the middle of Print's stretch, y 6.1875, the gateway's side is 0.42 in into a box 1 in wide, and the stretch holds no corner of either outline: no leg meets
    // both near their sides. The ends go to the nearest points on the facing sides: Print's lowest point on its right side, (3.5, 6.3125), and the gateway's left corner.
    for (name, at, from) in [("Print", PRINT, (3.5, 6.3125)), ("Publish", PUBLISH, (3.5, 5.4375))] {
        for back in [false, true] {
            let raised = (at.0, at.1 + 1.0);
            let (first, second) = if back { (gateway(1, GATEWAY), task(2, at)) } else { (task(1, raised), gateway(2, GATEWAY)) };
            let (mut s, _dir) = opened_with(&format!("{first}{second}"), Some(1), ROUTE_MARKER);
            // The begin is put in its place last, which places the ends: the gateway one inch higher and back for `back`.
            if back {
                put(&mut s, 1, (GATEWAY.0, GATEWAY.1 + 1.0));
                put(&mut s, 1, GATEWAY);
            } else {
                put(&mut s, 1, at);
            }
            assert_eq!(glue(&s, 3), [(1, 3), (2, 3)], "{name}, back {back}");
            let got = ends(&s, 3);
            let want = if back { [(4.0, 5.875), from] } else { [from, (4.0, 5.875)] };
            assert!(near(got[0], want[0]) && near(got[1], want[1]), "{name}, back {back}: ends {got:?}, want {want:?}");
            // The route stays between the task's right side and the gateway's left corner: it does not turn back across the task or the lines before it.
            let path = route(doc(&s), 3);
            assert!(path.iter().all(|p| p.0 >= 3.5 - 1.0e-6 && p.0 <= 4.0 + 1.0e-6), "{name}, back {back}: route {path:?}");
            assert_eq!(check_session(&s), Ok(()));
        }
    }
}
