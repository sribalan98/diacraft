//! Auto Align (`shape.autoalign`) and Auto Align & Space (`shape.autoalign_space`), the vectors, and what stops a shape.
//! Numbers are inches of the page. The squares of 1 inch are rectangles with a connection point in the middle of each side, where the connectors are glued, unless a test says otherwise.

use diacraft_engine::Session;
use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape};
use serde_json::{Value, json};

use crate::draw::connect::connectors::connect_whole::{glue_rows, reopened};
use crate::draw::protect::protect::lock;
use crate::draw::relayout::relayout::{bounds, centres, glue_of, graphics_reaching, join, marks, same_places, squares, us_page};
use crate::draw::shapes::edit::{doc, id_of, route};
use crate::draw::shapes::edit_foreign::Dir;
use crate::{check_session, run, snapshot};

const ALIGN: (&str, &str) = ("shape.autoalign", "Auto Align");
const SPACE: (&str, &str) = ("shape.autoalign_space", "Auto Align & Space");

/// The squares, joined in their order, and a loose one.
const STEPS: [P; 5] = [(2.0, 8.0), (3.6, 8.2), (5.9, 7.9), (5.6, 5.0), (7.5, 8.15)];

type P = (f64, f64);

/// Squares of 1 inch at `at`, joined by a connector for each pair of `pairs` (places in the list, the first the one it begins on), on a page whose spacing is `spacing`.
fn diagram(spacing: f64, at: &[P], pairs: &[(usize, usize)]) -> (Session, Vec<u32>) {
    let mut s = us_page(spacing);
    let ids = squares(&mut s, at, 1.0);
    for &(from, to) in pairs {
        join(&mut s, ids[from], ids[to]);
    }
    (s, ids)
}

/// Runs `command` with the shapes `select` names selected (`None`: nothing), and expects the shapes `ids` at `to`: in one undo step of the command's name, which an undo takes back, when one
/// of them moved, and with no step when none did. → the answer.
fn aligned(s: &mut Session, (command, label): (&str, &str), ids: &[u32], select: Option<&[usize]>, to: &[P]) -> Value {
    let params = select.map_or_else(|| json!({}), |which| json!({"ids": which.iter().map(|i| ids[*i]).collect::<Vec<u32>>()}));
    let (before, from) = (marks(s), centres(doc(s), ids));
    let glue = doc(s).page(1).unwrap().connects.clone();
    let r = run(s, command, params.clone());
    let have = centres(doc(s), ids);
    assert!(same_places(&have, to), "{command} {params}: from {from:?} expected {to:?}, have {have:?} ({r})");
    assert_eq!(doc(s).page(1).unwrap().connects, glue, "{command}: no end is glued anew");
    if same_places(&from, to) {
        assert_eq!(marks(s), before, "{command}: nothing moved, so no undo step");
        return r;
    }
    assert_eq!((snapshot(s).undo_steps, s.history().unwrap().next_undo_label()), (before.1 + 1, Some(label)), "{command}: one step");
    check_session(s).unwrap();
    let after = doc(s).clone();
    run(s, "edit.undo", json!({}));
    assert!(same_places(&centres(doc(s), ids), &from), "{command}: one undo takes it back");
    run(s, "edit.redo", json!({}));
    assert_eq!(doc(s), &after, "{command}: redo makes it again");
    r
}

/// A box of `w` by `h` with its middle at (`x`, `y`), as a file holds it, with a connection point for each of `points` (from its lower left corner) and none without.
fn file_box(id: u32, (x, y): P, (w, h): P, points: &[P]) -> String {
    let rows: String =
        points.iter().enumerate().map(|(i, (px, py))| format!(r#"<Row IX="{i}"><Cell N="X" V="{px}"/><Cell N="Y" V="{py}"/></Row>"#)).collect();
    let section = if points.is_empty() { String::new() } else { format!(r#"<Section N="Connection">{rows}</Section>"#) };
    shape(
        id,
        &format!(
            r#"<Cell N="PinX" V="{x}"/><Cell N="PinY" V="{y}"/><Cell N="Width" V="{w}"/><Cell N="Height" V="{h}"/><Cell N="LocPinX" V="{}" F="Width*0.5"/><Cell N="LocPinY" V="{}" F="Height*0.5"/>
<Section N="Geometry" IX="0"><Cell N="NoFill" V="0"/><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="2"><Cell N="X" V="{w}"/><Cell N="Y" V="0"/></Row>
<Row T="LineTo" IX="3"><Cell N="X" V="{w}"/><Cell N="Y" V="{h}"/></Row><Row T="LineTo" IX="4"><Cell N="X" V="0"/><Cell N="Y" V="{h}"/></Row><Row T="LineTo" IX="5"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row></Section>{section}"#,
            w / 2.0,
            h / 2.0
        ),
    )
}

/// A drawing of those boxes, opened from a file, its page's spacing `spacing`.
fn opened(dir: &Dir, boxes: &[String], spacing: f64) -> Session {
    let path = dir.path("in.vsdx");
    let page = PageSpec::new(1, "Page-1").sheet(r#"<Cell N="PageWidth" V="12"/><Cell N="PageHeight" V="12"/>"#).shapes(&boxes.concat());
    std::fs::write(&path, VsdxBuilder::new().page(page).build()).unwrap();
    let mut s = reopened(&path);
    run(&mut s, "page.spacing", json!({"horizontal": spacing, "vertical": spacing}));
    s
}

/// The drawing: boxes of 1 by 0.75 at (1, 5), (3, 5.25) and (4.25, 5.383), joined each to the next on the whole shape, the spacing half an inch.
fn three_boxes(dir: &Dir) -> (Session, [u32; 3]) {
    let at = [(1.0, 5.0), (3.0, 5.25), (4.25, 5.383)];
    let boxes: Vec<String> = (1..).zip(at).map(|(id, at)| file_box(id, at, (1.0, 0.75), &[])).collect();
    let mut s = opened(dir, &boxes, 0.5);
    for (from, to) in [(1, 2), (2, 3)] {
        let wire = join(&mut s, from, to);
        assert!(glue_rows(doc(&s), wire).iter().all(|row| row.3 == 3), "glued to the whole of both shapes");
    }
    (s, [1, 2, 3])
}

#[test]
fn v56_the_box_selected_is_lined_up_with_the_one_before_it_and_the_one_after_it_goes_along() {
    let dir = Dir::new();
    let (mut s, ids) = three_boxes(&dir);
    aligned(&mut s, ALIGN, &ids, Some(&[1]), &[(1.0, 5.0), (3.0, 5.0), (4.25, 5.133)]);
    let (mut s, ids) = three_boxes(&dir);
    let r = aligned(&mut s, SPACE, &ids, Some(&[1]), &[(1.0, 5.0), (2.5, 5.0), (3.75, 5.133)]);
    assert_eq!((r["shapes"].as_u64(), r["moved"].as_u64(), r["spacing"]["x"].as_f64()), (Some(3), Some(2), Some(0.5)), "{r}");
}

#[test]
fn v57_with_all_three_selected_the_first_stays_and_the_others_line_up_with_it() {
    let dir = Dir::new();
    let (mut s, ids) = three_boxes(&dir);
    aligned(&mut s, ALIGN, &ids, Some(&[0, 1, 2]), &[(1.0, 5.0), (3.0, 5.0), (4.25, 5.0)]);
    let (mut s, ids) = three_boxes(&dir);
    aligned(&mut s, SPACE, &ids, Some(&[0, 1, 2]), &[(1.0, 5.0), (2.5, 5.0), (4.0, 5.0)]);
}

#[test]
fn v58_a_pair_is_lined_up_while_the_two_overlap_across_the_link_and_not_past_it() {
    for (d, to) in [(0.2, 10.0), (0.45, 10.0), (0.55, 10.0), (0.8, 10.0), (1.05, 8.95), (1.5, 8.5)] {
        let (mut s, ids) = diagram(0.375, &[(1.5, 10.0), (3.5, 10.0 - d)], &[(0, 1)]);
        aligned(&mut s, ALIGN, &ids, None, &[(1.5, 10.0), (3.5, to)]);
    }
}

#[test]
fn a_link_of_more_than_four_spacings_is_left_with_nothing_selected_and_lined_up_with_a_selection() {
    // At 0.375 a gap of 1.5 is on the line and near, 1.6 is far. B is 0.3 off its parent's line, beside it or under it.
    for (gap, near) in [(1.0, true), (1.5, true), (1.6, false), (1.9, false)] {
        let beside = [(1.5, 10.0), (2.5 + gap, 10.3)];
        let (mut s, ids) = diagram(0.375, &beside, &[(0, 1)]);
        aligned(&mut s, ALIGN, &ids, None, &[beside[0], (beside[1].0, if near { 10.0 } else { 10.3 })]);
        let (mut s, ids) = diagram(0.375, &beside, &[(0, 1)]);
        aligned(&mut s, ALIGN, &ids, Some(&[1]), &[beside[0], (beside[1].0, 10.0)]);
        let under = [(3.0, 8.0), (3.3, 7.0 - gap)];
        let (mut s, ids) = diagram(0.375, &under, &[(0, 1)]);
        aligned(&mut s, ALIGN, &ids, None, &[under[0], (if near { 3.0 } else { 3.3 }, under[1].1)]);
        let (mut s, ids) = diagram(0.375, &under, &[(0, 1)]);
        aligned(&mut s, ALIGN, &ids, Some(&[1]), &[under[0], (3.0, under[1].1)]);
    }
    // The page's spaces count, and each axis its own.
    let beside = [(1.5, 10.0), (4.6, 10.3)];
    let (mut s, ids) = diagram(0.75, &beside, &[(0, 1)]);
    aligned(&mut s, ALIGN, &ids, None, &[beside[0], (4.6, 10.0)]);
}

#[test]
fn v59_a_chain_is_lined_up_from_its_first_shape_across_and_down_and_a_loose_shape_stays() {
    let pairs = [(0, 1), (1, 2), (2, 3)];
    // The last link is 1.9 long, past four spacings: the fourth square is not lined up with the third, and goes along with it.
    let (mut s, ids) = diagram(0.375, &STEPS, &pairs);
    let r = aligned(&mut s, ALIGN, &ids, None, &[(2.0, 8.0), (3.6, 8.0), (5.9, 8.0), (5.6, 5.1), (7.5, 8.15)]);
    assert_eq!((r["page"].as_u64(), r["shapes"].as_u64(), r["moved"].as_u64()), (Some(1), Some(4), Some(3)), "{r}");
    // In line already: the same again is no step.
    aligned(&mut s, ALIGN, &ids, None, &[(2.0, 8.0), (3.6, 8.0), (5.9, 8.0), (5.6, 5.1), (7.5, 8.15)]);
    // With a selection the length of a link does not count.
    let (mut s, ids) = diagram(0.375, &STEPS, &pairs);
    aligned(&mut s, ALIGN, &ids, Some(&[1]), &[(2.0, 8.0), (3.6, 8.0), (5.9, 7.7), (5.6, 4.8), (7.5, 8.15)]);
    let (mut s, ids) = diagram(0.375, &STEPS, &pairs);
    aligned(&mut s, ALIGN, &ids, Some(&[2, 4]), &[(2.0, 8.0), (3.6, 8.2), (5.9, 8.2), (5.6, 5.3), (7.5, 8.15)]);
    let (mut s, ids) = diagram(0.375, &STEPS, &pairs);
    aligned(&mut s, ALIGN, &ids, Some(&[0, 1, 2, 3, 4]), &[(2.0, 8.0), (3.6, 8.0), (5.9, 8.0), (5.9, 5.1), (7.5, 8.15)]);
    // Auto Align & Space: each shape one space from the one it follows, and the last, 1.9 from the third, goes as the third did.
    let (mut s, ids) = diagram(0.375, &STEPS, &pairs);
    let r = aligned(&mut s, SPACE, &ids, None, &[(2.0, 8.0), (3.375, 8.0), (4.75, 8.0), (4.45, 5.1), (7.5, 8.15)]);
    assert_eq!((r["shapes"].as_u64(), r["moved"].as_u64()), (Some(4), Some(3)), "{r}");
    let (mut s, ids) = diagram(0.375, &STEPS, &pairs);
    aligned(&mut s, SPACE, &ids, Some(&[1]), &[(2.0, 8.0), (3.375, 8.0), (5.675, 7.7), (5.375, 4.8), (7.5, 8.15)]);
    // With a selection a link of any length is set to one space.
    let (mut s, ids) = diagram(0.375, &STEPS, &pairs);
    aligned(&mut s, SPACE, &ids, Some(&[3]), &[(2.0, 8.0), (3.6, 8.2), (5.9, 7.9), (5.9, 6.525), (7.5, 8.15)]);
}

#[test]
fn v60_the_shape_a_connector_begins_on_is_the_parent() {
    let (mut s, ids) = diagram(0.375, &STEPS[..4], &[(3, 2), (2, 1), (1, 0)]);
    aligned(&mut s, ALIGN, &ids, None, &[(2.0, 7.9), (3.6, 7.9), (5.9, 7.9), (5.6, 5.0)]);
    // A second press moves nothing and makes no step.
    aligned(&mut s, ALIGN, &ids, None, &[(2.0, 7.9), (3.6, 7.9), (5.9, 7.9), (5.6, 5.0)]);
}

#[test]
fn v61_a_closed_loop_is_walked_from_the_shape_its_last_drawn_connector_begins_on() {
    let (mut s, ids) = diagram(0.375, &[(2.0, 2.6), (4.0, 2.5), (4.1, 1.0), (1.9, 0.9)], &[(0, 1), (1, 2), (2, 3), (3, 0)]);
    aligned(&mut s, ALIGN, &ids, None, &[(1.9, 2.6), (3.9, 2.6), (3.9, 1.1), (1.9, 0.9)]);
    // Spaced, what hangs below a shape goes with it.
    let (mut s, ids) = diagram(0.375, &[(2.0, 2.6), (4.0, 2.5), (4.1, 1.0), (1.9, 0.9)], &[(0, 1), (1, 2), (2, 3), (3, 0)]);
    aligned(&mut s, SPACE, &ids, None, &[(1.9, 2.275), (3.275, 2.275), (3.275, 0.9), (1.9, 0.9)]);
}

#[test]
fn v62_children_in_a_stack_take_the_line_of_the_one_on_a_straight_link_though_it_is_too_far_to_be_lined_up() {
    let at = [(2.0, 6.0), (4.4, 7.7), (4.6, 6.1), (4.5, 4.4)];
    let (mut s, ids) = diagram(0.375, &at, &[(0, 1), (0, 2), (0, 3)]);
    aligned(&mut s, ALIGN, &ids, None, &[(2.0, 6.0), (4.6, 7.7), (4.6, 6.1), (4.6, 4.4)]);
    // The order the connectors were drawn in does not change it.
    let (mut s, ids) = diagram(0.375, &at, &[(0, 3), (0, 2), (0, 1)]);
    aligned(&mut s, ALIGN, &ids, None, &[(2.0, 6.0), (4.6, 7.7), (4.6, 6.1), (4.6, 4.4)]);
    // With only the first child selected it takes the line of the stack, and the others stay.
    let (mut s, ids) = diagram(0.375, &at, &[(0, 1), (0, 2), (0, 3)]);
    aligned(&mut s, ALIGN, &ids, Some(&[1]), &[(2.0, 6.0), (4.6, 7.7), (4.6, 6.1), (4.5, 4.4)]);
    // Spaced, the stack goes outward from the child on the straight link, which keeps its 1.6.
    let (mut s, ids) = diagram(0.375, &at, &[(0, 1), (0, 2), (0, 3)]);
    aligned(&mut s, SPACE, &ids, None, &[(2.0, 6.0), (4.6, 7.475), (4.6, 6.1), (4.6, 4.725)]);
}

#[test]
fn a_stack_is_spaced_from_the_leader_outward_one_child_from_the_one_before_it() {
    // Four beside a parent on its left: the second is level with it and 4.1 from it, the third and fourth are above it and the last under it.
    let at = [(0.5, 6.0), (4.6, 6.1), (4.5, 7.7), (4.4, 9.4), (4.5, 4.4)];
    let pairs = [(0, 1), (0, 2), (0, 3), (0, 4)];
    let (mut s, ids) = diagram(0.375, &at, &pairs);
    aligned(&mut s, ALIGN, &ids, None, &[(0.5, 6.0), (4.6, 6.1), (4.6, 7.7), (4.6, 9.4), (4.6, 4.4)]);
    let (mut s, ids) = diagram(0.375, &at, &pairs);
    aligned(&mut s, SPACE, &ids, None, &[(0.5, 6.0), (4.6, 6.1), (4.6, 7.475), (4.6, 8.85), (4.6, 4.725)]);
}

#[test]
fn a_row_over_its_parent_takes_the_height_of_the_child_on_a_straight_link_and_is_spaced_from_it() {
    let at = [(5.0, 2.0), (3.0, 4.4), (5.2, 4.3), (6.8, 4.1)];
    let pairs = [(0, 1), (0, 2), (0, 3)];
    let (mut s, ids) = diagram(0.375, &at, &pairs);
    aligned(&mut s, ALIGN, &ids, None, &[(5.0, 2.0), (3.0, 4.3), (5.0, 4.3), (6.8, 4.3)]);
    let (mut s, ids) = diagram(0.375, &at, &pairs);
    aligned(&mut s, SPACE, &ids, None, &[(5.0, 2.0), (3.625, 3.375), (5.0, 3.375), (6.375, 3.375)]);
}

#[test]
fn v63_the_middles_are_put_in_line_whatever_the_connector_is_glued_to() {
    let dir = Dir::new();
    // The second pair has a connection point on each side that faces the other shape, the second a quarter of its height under its middle; the third pair has none.
    for (points, end) in [([vec![(1.0, 0.5)], vec![(0.0, 0.75)]], 6.25), ([vec![], vec![]], 6.0)] {
        let boxes = [
            file_box(1, (2.0, 9.0), (2.0, 1.0), &[]),
            file_box(2, (4.6, 9.2), (1.0, 1.6), &[]),
            file_box(3, (2.0, 6.0), (1.0, 1.0), &points[0]),
            file_box(4, (4.0, 5.3), (1.0, 1.0), &points[1]),
        ];
        let mut s = opened(&dir, &boxes, 0.375);
        let (wide, narrow) = (join(&mut s, 1, 2), join(&mut s, 3, 4));
        aligned(&mut s, ALIGN, &[1, 2, 3, 4], None, &[(2.0, 9.0), (4.6, 9.0), (2.0, 6.0), (4.0, 6.0)]);
        let path = route(doc(&s), wide);
        assert!(path.iter().all(|p| (p.1 - 9.0).abs() < 1.0e-6), "one level line at y 9: {path:?}");
        assert!((path[0].0 - 3.0).abs() < 1.0e-6 && (path.last().unwrap().0 - 4.1).abs() < 1.0e-6, "from side to side: {path:?}");
        let path = route(doc(&s), narrow);
        assert!((path[0].0 - 2.5).abs() < 1.0e-6 && (path[0].1 - 6.0).abs() < 1.0e-6, "from the middle of the side: {path:?}");
        let last = path.last().unwrap();
        assert!((last.0 - 3.5).abs() < 1.0e-6 && (last.1 - end).abs() < 1.0e-6, "to the point, or the middle of the side: {path:?}");
        // Spaced: the second of each pair one space from the first.
        let mut s = opened(&dir, &boxes, 0.375);
        let (wide, narrow) = (join(&mut s, 1, 2), join(&mut s, 3, 4));
        aligned(&mut s, SPACE, &[1, 2, 3, 4], None, &[(2.0, 9.0), (3.875, 9.0), (2.0, 6.0), (3.375, 6.0)]);
        let (path, last) = (route(doc(&s), wide), route(doc(&s), narrow));
        assert!((path[0].0 - 3.0).abs() < 1.0e-6 && (path.last().unwrap().0 - 3.375).abs() < 1.0e-6, "a gap of one space: {path:?}");
        assert!((last[0].0 - 2.5).abs() < 1.0e-6 && (last.last().unwrap().0 - 2.875).abs() < 1.0e-6, "a gap of one space: {last:?}");
    }
    // A point that is not on the side that faces the other shape: the middles too.
    let boxes = [file_box(1, (2.0, 6.0), (1.0, 1.0), &[(1.0, 0.5)]), file_box(2, (4.0, 5.3), (1.0, 1.0), &[(0.25, 0.0)])];
    let mut s = opened(&dir, &boxes, 0.375);
    join(&mut s, 1, 2);
    aligned(&mut s, ALIGN, &[1, 2], None, &[(2.0, 6.0), (4.0, 6.0)]);
}

#[test]
fn v71_each_pair_of_a_page_is_lined_up_on_its_own_and_a_pair_on_a_slant_stays() {
    let at = [
        (1.5, 10.0),
        (3.5, 9.8),
        (1.5, 7.5),
        (3.5, 7.05),
        (1.5, 5.0),
        (3.5, 4.45),
        (5.5, 10.0),
        (7.5, 9.2),
        (5.5, 7.5),
        (7.5, 6.45),
        (5.5, 5.0),
        (7.5, 3.5),
        (1.5, 2.8),
        (1.8, 0.8),
    ];
    let pairs: Vec<(usize, usize)> = (0..7).map(|k| (2 * k, 2 * k + 1)).collect();
    let (mut s, ids) = diagram(0.375, &at, &pairs);
    let mut to = at;
    for (k, y) in [(1, 10.0), (3, 7.5), (5, 5.0), (7, 10.0)] {
        to[k].1 = y;
    }
    to[13] = (1.5, 0.8);
    aligned(&mut s, ALIGN, &ids, None, &to);
    // Spaced, only the second of each pair moves, one space from the first: a pair on a slant one space along both axes, and no pair against another.
    let (mut s, ids) = diagram(0.375, &at, &pairs);
    let mut to = at;
    for (k, place) in
        [(1, (2.875, 10.0)), (3, (2.875, 7.5)), (5, (2.875, 5.0)), (7, (6.875, 10.0)), (9, (6.875, 6.125)), (11, (6.875, 3.625)), (13, (1.5, 1.425))]
    {
        to[k] = place;
    }
    let r = aligned(&mut s, SPACE, &ids, None, &to);
    assert_eq!((r["shapes"].as_u64(), r["moved"].as_u64()), (Some(14), Some(7)), "{r}");
}

#[test]
fn v64_loose_shapes_selected_are_not_moved_by_either_command() {
    for command in [ALIGN, SPACE] {
        let at = [(2.0, 5.0), (4.0, 5.2)];
        let (mut s, ids) = diagram(0.375, &at, &[]);
        let r = aligned(&mut s, command, &ids, Some(&[0, 1]), &at);
        assert_eq!((r["shapes"].as_u64(), r["moved"].as_u64()), (Some(0), Some(0)), "{r}");
        aligned(&mut s, command, &ids, None, &at);
    }
}

#[test]
fn the_spaces_of_the_call_win_over_the_pages() {
    let (mut s, ids) = diagram(0.375, &STEPS[..3], &[(0, 1), (1, 2)]);
    let r = run(&mut s, SPACE.0, json!({"horizontal": 0.75}));
    assert!(same_places(&centres(doc(&s), &ids), &[(2.0, 8.0), (3.75, 8.0), (5.5, 8.0)]), "{:?} {r}", centres(doc(&s), &ids));
    assert_eq!((r["spacing"]["x"].as_f64(), r["spacing"]["y"].as_f64()), (Some(0.75), Some(0.375)), "{r}");
}

#[test]
fn a_shape_on_a_locked_layer_stays_and_the_chain_below_it_is_lined_up_with_it_where_it_stands() {
    let (mut s, ids) = diagram(0.375, &STEPS[..4], &[(0, 1), (1, 2), (2, 3)]);
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": [ids[2]], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    let r = aligned(&mut s, ALIGN, &ids, None, &[(2.0, 8.0), (3.6, 8.0), (5.9, 7.9), (5.6, 5.0)]);
    assert_eq!(r["locked"], json!([ids[2]]), "{r}");
}

#[test]
fn a_move_lock_holds_its_axis_and_the_chain_below_is_lined_up_with_the_shape_where_it_stands() {
    let (mut s, ids) = diagram(0.375, &STEPS[..4], &[(0, 1), (1, 2), (2, 3)]);
    lock(&mut s, ids[1], "LockMoveY", "1");
    aligned(&mut s, ALIGN, &ids, None, &[(2.0, 8.0), (3.6, 8.2), (5.9, 8.2), (5.6, 5.3)]);
    // A lock of the other axis does not hold a shape that is lined up across it.
    let (mut s, ids) = diagram(0.375, &STEPS[..4], &[(0, 1), (1, 2), (2, 3)]);
    lock(&mut s, ids[1], "LockMoveX", "1");
    aligned(&mut s, ALIGN, &ids, None, &[(2.0, 8.0), (3.6, 8.0), (5.9, 8.0), (5.6, 5.1)]);
}

#[test]
fn a_move_lock_holds_its_axis_in_auto_align_and_space_and_the_next_shape_is_spaced_from_where_it_stands() {
    let (mut s, ids) = diagram(0.375, &STEPS[..3], &[(0, 1), (1, 2)]);
    lock(&mut s, ids[1], "LockMoveX", "1");
    aligned(&mut s, SPACE, &ids, None, &[(2.0, 8.0), (3.6, 8.0), (4.975, 8.0)]);
    let (mut s, ids) = diagram(0.375, &STEPS[..3], &[(0, 1), (1, 2)]);
    lock(&mut s, ids[1], "LockMoveY", "1");
    aligned(&mut s, SPACE, &ids, None, &[(2.0, 8.0), (3.375, 8.2), (4.75, 8.2)]);
}

#[test]
fn a_shape_that_would_come_to_lie_on_another_keeps_its_offset() {
    // A loose square right under the second: moved down into line, the second would lie on it. The third, joined to the second, is lined up with it where it stays.
    let (mut s, ids) = diagram(0.375, &[(2.0, 5.0), (4.0, 5.4), (6.0, 5.2), (4.3, 4.3)], &[(0, 1), (1, 2)]);
    aligned(&mut s, ALIGN, &ids, None, &[(2.0, 5.0), (4.0, 5.4), (6.0, 5.4), (4.3, 4.3)]);
    // Two children beside a tall parent, one over the other: neither may take the place of the other.
    let dir = Dir::new();
    let boxes = [file_box(1, (2.0, 6.0), (1.0, 3.0), &[]), file_box(2, (4.0, 7.0), (1.0, 1.0), &[]), file_box(3, (4.0, 5.9), (1.0, 1.0), &[])];
    let mut s = opened(&dir, &boxes, 0.375);
    join(&mut s, 1, 2);
    join(&mut s, 1, 3);
    aligned(&mut s, ALIGN, &[1, 2, 3], None, &[(2.0, 6.0), (4.0, 7.0), (4.0, 6.0)]);
    // A shape that lay on another before may go on lying on it.
    let (mut s, ids) = diagram(0.375, &[(2.0, 5.0), (4.0, 5.4), (4.2, 5.0)], &[(0, 1)]);
    aligned(&mut s, ALIGN, &ids, None, &[(2.0, 5.0), (4.0, 5.0), (4.2, 5.0)]);
}

#[test]
fn with_avoid_page_breaks_on_a_shape_that_would_land_across_a_break_goes_off_it() {
    // The page is one sheet across and two down, with one break. The parent stands clear of it, and level with the parent the taller child is across it.
    let dir = Dir::new();
    let boxes = [file_box(1, (2.0, 0.0), (1.0, 0.5), &[]), file_box(2, (4.0, 0.0), (1.0, 2.0), &[])];
    let mut s = opened(&dir, &boxes, 0.375);
    run(&mut s, "page.size", json!({"width": 7.5, "height": 18.0}));
    let breaks = run(&mut s, "page.breaks", json!({}));
    let at = breaks["y"][0].as_f64().unwrap_or_else(|| panic!("no break down the page: {breaks}"));
    assert_eq!((breaks["x"].as_array().unwrap().len(), breaks["y"].as_array().unwrap().len()), (0, 1), "{breaks}");
    run(&mut s, "shape.move", json!({"ids": [1], "dx": 0.0, "dy": at + 0.5}));
    run(&mut s, "shape.move", json!({"ids": [2], "dx": 0.0, "dy": at + 1.2}));
    join(&mut s, 1, 2);
    aligned(&mut s, ALIGN, &[1, 2], None, &[(2.0, at + 0.5), (4.0, at + 0.5)]);
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "page.avoid_page_breaks", json!({"on": true}));
    // Its lower edge a twentieth of an inch over the break.
    for (command, x) in [(ALIGN, 4.0), (SPACE, 3.375)] {
        aligned(&mut s, command, &[1, 2], None, &[(2.0, at + 0.5), (x, at + 1.05)]);
        run(&mut s, "edit.undo", json!({}));
    }
}

#[test]
fn a_shape_is_measured_with_its_data_graphic_and_lined_up_by_its_own_middle() {
    // The second square is 1.05 above the first, so their own boxes are apart both ways. The graphic under it reaches down beside the first: the two are beside each other, and the squares are put level.
    let (mut s, ids) = diagram(0.375, &[(2.0, 5.0), (4.0, 6.05)], &[(0, 1)]);
    let graphics = graphics_reaching(&mut s, &ids[1..], 0.0, 0.5);
    let graphic = bounds(doc(&s), graphics[0]);
    assert!(graphic.1 < 5.5 && graphic.0 > 2.5, "the graphic reaches beside the first square: {graphic:?}");
    let offset = |s: &Session| bounds(doc(s), graphics[0]).1 - bounds(doc(s), ids[1]).1;
    let before = offset(&s);
    aligned(&mut s, ALIGN, &ids, None, &[(2.0, 5.0), (4.0, 5.0)]);
    assert!((offset(&s) - before).abs() < 1.0e-6, "the graphic goes with its shape");
}

#[test]
fn a_group_is_one_shape_and_a_callout_goes_along_with_its_shape() {
    // The second and the third square are a group: it goes as one until its middle, 0.2 over the second's, is level with the first's.
    let (mut s, ids) = diagram(0.375, &[(2.0, 5.0), (4.0, 5.4), (5.5, 5.8)], &[(0, 1)]);
    let group = id_of(&run(&mut s, "shape.group", json!({"ids": [ids[1], ids[2]]})));
    let r = run(&mut s, ALIGN.0, json!({}));
    assert_eq!((r["shapes"].as_u64(), r["moved"].as_u64()), (Some(2), Some(1)), "{r}");
    assert!((centres(doc(&s), &[group])[0].1 - 5.0).abs() < 1.0e-6, "{:?}", centres(doc(&s), &[group]));
    // A callout over the second square goes where it goes, and does not stand in its way.
    let (mut s, ids) = diagram(0.375, &[(2.0, 5.0), (4.0, 4.6)], &[(0, 1)]);
    let callout = id_of(&run(&mut s, "callout.insert", json!({"ids": [ids[1]]})));
    let was = centres(doc(&s), &[ids[1], callout]);
    run(&mut s, ALIGN.0, json!({}));
    let now = centres(doc(&s), &[ids[1], callout]);
    assert!((now[0].1 - 5.0).abs() < 1.0e-6 && (now[1].1 - was[1].1 - 0.4).abs() < 1.0e-6, "{was:?} {now:?}");
}

#[test]
fn the_members_of_a_container_are_left_to_it_with_nothing_selected_and_are_lined_up_when_they_are_selected() {
    // As Auto Space reads the page: a member goes with its container, which no connector joins here.
    let at = [(3.0, 5.0), (5.0, 5.3)];
    let (mut s, ids) = diagram(0.375, &at, &[(0, 1)]);
    run(&mut s, "container.add", json!({"ids": ids}));
    aligned(&mut s, ALIGN, &ids, None, &at);
    let r = run(&mut s, "shape.autospace", json!({}));
    assert_eq!(r["moved"], 0, "{r}");
    aligned(&mut s, ALIGN, &ids, Some(&[0, 1]), &[(3.0, 5.0), (5.0, 5.0)]);
}

#[test]
fn the_connectors_are_routed_again_and_stay_glued() {
    let (mut s, ids) = diagram(0.375, &STEPS[..4], &[]);
    let wires: Vec<u32> = ids.windows(2).map(|w| join(&mut s, w[0], w[1])).collect();
    aligned(&mut s, ALIGN, &ids, None, &[(2.0, 8.0), (3.6, 8.0), (5.9, 8.0), (5.6, 5.1)]);
    for (i, wire) in wires.iter().enumerate() {
        let path = route(doc(&s), *wire);
        let (first, last) = (path[0], *path.last().unwrap());
        assert_eq!(glue_of(doc(&s), *wire).len(), 2);
        // The last link was too long to be lined up, so its connector bends.
        if i < 2 {
            assert!(path.iter().all(|p| (p.1 - 8.0).abs() < 1.0e-6), "a level line: {path:?}");
        }
        assert!((first.0 - last.0).hypot(first.1 - last.1) > 0.5, "{path:?}");
    }
}

#[test]
fn what_is_no_call_is_refused_and_an_unknown_shape_changes_nothing() {
    let (mut s, _) = diagram(0.375, &STEPS[..2], &[(0, 1)]);
    let before = marks(&s);
    for (command, params) in [
        (ALIGN.0, json!({"ids": [9_999]})),
        (ALIGN.0, json!({"page": 77})),
        (ALIGN.0, json!({"ids": "all"})),
        (SPACE.0, json!({"horizontal": 0})),
        (SPACE.0, json!({"vertical": -1})),
        (SPACE.0, json!({"horizontal": 1.0e300})),
    ] {
        s.execute(command, &params).expect_err("refused");
        assert_eq!(marks(&s), before, "{command} {params}");
    }
}
