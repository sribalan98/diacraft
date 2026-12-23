//! Distribute (`shape.distribute`, with and without `guides`; in and its vectors, and `docs/commands/shapes.md`):
//! three or more shapes spaced evenly between the outermost two, and the guides that hold them there.
//!
//! Numbers are paper inches on a page of the default scale. A shape is a rectangle put by its box, so the numbers read straight off the vectors.

use diacraft_doc::{CellAddr, CellEdit, Owner, SheetRef, Value as Cell, WriteOrigin};
use diacraft_engine::draw::shape_corners;
use diacraft_engine::{EngineError, Session};
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, drop_shape, id_of, num};
use crate::{blank_session, check_session, run, snapshot};

const TOL: f64 = 1.0e-7;

/// The box of a shape on page 1: (left, bottom, right, top).
type B = (f64, f64, f64, f64);

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < TOL
}

fn box_of(s: &Session, id: u32) -> B {
    let c = shape_corners(doc(s), 1, id).unwrap_or_else(|| panic!("no shape {id}"));
    let (xs, ys): (Vec<f64>, Vec<f64>) = c.iter().copied().unzip();
    let low = |v: &[f64]| v.iter().copied().fold(f64::INFINITY, f64::min);
    let high = |v: &[f64]| v.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    (low(&xs), low(&ys), high(&xs), high(&ys))
}

fn middle_of(s: &Session, id: u32) -> (f64, f64) {
    let b = box_of(s, id);
    ((b.0 + b.2) / 2.0, (b.1 + b.3) / 2.0)
}

/// A rectangle with its box where the arguments say.
fn put(s: &mut Session, left: f64, bottom: f64, width: f64, height: f64) -> u32 {
    let id = drop_shape(s, "legacy.rectangle", left + width / 2.0, bottom + height / 2.0);
    run(s, "shape.resize", json!({"id": id, "x": left, "y": bottom, "width": width, "height": height}));
    assert!(box_of(s, id).0 - left < TOL, "the shape is put by its box");
    id
}

/// A rectangle with its middle where the arguments say.
fn put_middle(s: &mut Session, x: f64, y: f64, width: f64, height: f64) -> u32 {
    put(s, x - width / 2.0, y - height / 2.0, width, height)
}

/// The vectors' three rectangles: A 1 by 1 at (1.5, 8), B 2 by 1 at (3.2, 8.5) and C 3 by 0.5 at (6.5, 7).
fn v65() -> (Session, [u32; 3]) {
    let mut s = blank_session();
    let a = put_middle(&mut s, 1.5, 8.0, 1.0, 1.0);
    let b = put_middle(&mut s, 3.2, 8.5, 2.0, 1.0);
    let c = put_middle(&mut s, 6.5, 7.0, 3.0, 0.5);
    (s, [a, b, c])
}

/// Five shapes of unequal sizes, in the order of their `ID`s (the page's drawing order), which is not their order across the page: A (1 to 2 across, 5 to 6 up), B (2.5 to 4.5, 3 to 3.8),
/// C (4 to 4.5, 7 to 8.5), D (6 to 7.5, 2 to 3) and E (9 to 10, 4 to 6).
fn row() -> (Session, [u32; 5]) {
    let mut s = blank_session();
    let a = put(&mut s, 1.0, 5.0, 1.0, 1.0);
    let b = put(&mut s, 2.5, 3.0, 2.0, 0.8);
    let c = put(&mut s, 4.0, 7.0, 0.5, 1.5);
    let d = put(&mut s, 6.0, 2.0, 1.5, 1.0);
    let e = put(&mut s, 9.0, 4.0, 1.0, 2.0);
    (s, [a, b, c, d, e])
}

fn boxes(s: &Session, ids: &[u32]) -> Vec<B> {
    ids.iter().map(|id| box_of(s, *id)).collect()
}

fn steps(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

fn distribute(s: &mut Session, ids: &[u32], how: &str) -> Value {
    run(s, "shape.distribute", json!({"ids": ids, "how": how}))
}

fn ids_of(v: &Value) -> Vec<u32> {
    v.as_array().unwrap().iter().map(|id| u32::try_from(id.as_u64().unwrap()).unwrap()).collect()
}

/// The error of a call that is refused, and the proof that it changed nothing and left no undo step.
fn refused(s: &mut Session, params: &Value) -> String {
    let before = snapshot(s);
    let words = s.execute("shape.distribute", params).expect_err("the call is refused").to_string();
    let after = snapshot(s);
    assert_eq!(after.document, before.document, "{words}: nothing changed");
    assert_eq!((after.undo_steps, after.revision), (before.undo_steps, before.revision), "{words}: no undo step");
    words
}

// ---- the vectors -------------------------------------------------------------------------------------------------------------------

/// A, B and C selected in any order. `center` puts B at (4, 8.5); `space_across` at (3.5, 8.5) with gaps of 0.5; `middle` puts A at (1.5, 7.75), since B is the top one; `space_down`
/// at (1.5, 7.625) with gaps of -0.125. A and C across, and B and C down, stay.
#[test]
fn v65_the_four_ways_put_the_middle_shape_where_the_vector_says() {
    for (how, shape, at) in [("center", 1, (4.0, 8.5)), ("space_across", 1, (3.5, 8.5)), ("middle", 0, (1.5, 7.75)), ("space_down", 0, (1.5, 7.625))]
    {
        for order in [[0, 1, 2], [2, 0, 1], [1, 2, 0], [2, 1, 0]] {
            let (mut s, ids) = v65();
            let was = [middle_of(&s, ids[0]), middle_of(&s, ids[1]), middle_of(&s, ids[2])];
            distribute(&mut s, &order.map(|i| ids[i]), how);
            let got = middle_of(&s, ids[shape]);
            assert!(near(got.0, at.0) && near(got.1, at.1), "{how} {order:?}: {got:?}, want {at:?}");
            // The two outer shapes stay, and the middle one moves along one axis only.
            let outer: &[usize] = if shape == 1 { &[0, 2] } else { &[1, 2] };
            for i in outer {
                assert_eq!(middle_of(&s, ids[*i]), was[*i], "{how} {order:?}: shape {i} stays");
            }
            let across = how.ends_with("across") || how == "center";
            let (now, before) = (middle_of(&s, ids[shape]), was[shape]);
            assert!(if across { near(now.1, before.1) } else { near(now.0, before.0) }, "{how}: moved across the way");
        }
    }
}

/// The gaps of the `space_across` are 0.5 in and those of `space_down` are -0.125 in.
#[test]
fn v65_the_gaps_are_the_ones_the_vector_gives() {
    let (mut s, [a, b, c]) = v65();
    distribute(&mut s, &[a, b, c], "space_across");
    let (ba, bb, bc) = (box_of(&s, a), box_of(&s, b), box_of(&s, c));
    assert!(near(bb.0 - ba.2, 0.5) && near(bc.0 - bb.2, 0.5), "{ba:?} {bb:?} {bc:?}");
    let (mut s, [a, b, c]) = v65();
    distribute(&mut s, &[a, b, c], "space_down");
    let (ba, bb, bc) = (box_of(&s, a), box_of(&s, b), box_of(&s, c));
    // Down the page C is the lowest, then A, then B: the gap from C's top to A's bottom, and from A's top to B's bottom.
    assert!(near(ba.1 - bc.3, -0.125) && near(bb.1 - ba.3, -0.125), "{ba:?} {bb:?} {bc:?}");
}

/// Two rectangles and a connector between them selected are refused in words; three rectangles of which two are joined distribute, and the connector follows and is not counted.
#[test]
fn v66_a_connector_between_two_selected_shapes_is_not_counted_and_follows() {
    let (mut s, [a, b, c]) = v65();
    let wire = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}})));
    let words = refused(&mut s, &json!({"ids": [a, b, wire], "how": "center"}));
    assert!(words.contains("Distribute needs three shapes or more") && words.contains("2 of the 3 named"), "{words}");
    let was = box_of(&s, wire);
    let r = distribute(&mut s, &[a, b, c], "center");
    assert_eq!(r["moved"], 1, "{r}");
    assert!(box_of(&s, wire) != was, "the connector follows the shape that moved");
}

// ---- the arithmetic ----------------------------------------------------------------------------------------------------------------

/// A shape's line for each way: the key that way makes even.
fn key_of(how: &str, b: &B) -> f64 {
    match how {
        "left" => b.0,
        "center" => (b.0 + b.2) / 2.0,
        "right" => b.2,
        "top" => b.3,
        "middle" => (b.1 + b.3) / 2.0,
        _ => b.1,
    }
}

#[test]
fn the_edges_and_the_middles_come_to_equal_steps_between_the_first_and_the_last() {
    // For each way, the line of each shape A to E once distributed. Down the page the first is the highest, and A and E tie on their tops: A is drawn first.
    let cases: [(&str, [f64; 5]); 6] = [
        ("left", [1.0, 3.0, 5.0, 7.0, 9.0]),
        ("center", [1.5, 3.5, 5.5, 7.5, 9.5]),
        ("right", [2.0, 4.0, 6.0, 8.0, 10.0]),
        ("top", [7.125, 4.375, 8.5, 3.0, 5.75]),
        ("middle", [6.4375, 3.8125, 7.75, 2.5, 5.125]),
        ("bottom", [5.75, 3.25, 7.0, 2.0, 4.5]),
    ];
    for (how, want) in cases {
        let (mut s, ids) = row();
        let was = boxes(&s, &ids);
        distribute(&mut s, &ids, how);
        for ((id, (now, before)), want) in ids.iter().zip(boxes(&s, &ids).iter().zip(&was)).zip(want) {
            assert!(near(key_of(how, now), want), "{how}: shape {id} is at {}, want {want}", key_of(how, now));
            // Only that coordinate changes: the size and the other axis are as they were.
            let across = matches!(how, "left" | "center" | "right");
            assert!(near(now.2 - now.0, before.2 - before.0) && near(now.3 - now.1, before.3 - before.1), "{how}: shape {id} was resized");
            assert!(if across { near(now.1, before.1) } else { near(now.0, before.0) }, "{how}: shape {id} moved across the way");
        }
    }
}

#[test]
fn equal_gaps_make_the_gaps_between_neighbouring_boxes_equal_whatever_the_sizes() {
    let (mut s, [a, b, c, d, e]) = row();
    let r = distribute(&mut s, &[a, b, c, d, e], "space_across");
    assert_eq!(r, json!({"page": 1, "moved": 3}));
    // Between A's right edge (2) and E's left edge (9) are B, C and D, 4 wide together: three inches left, four gaps of 0.75.
    let lefts: Vec<f64> = boxes(&s, &[a, b, c, d, e]).iter().map(|b| b.0).collect();
    assert!(lefts.iter().zip([1.0, 2.75, 5.5, 6.75, 9.0]).all(|(l, w)| near(*l, w)), "{lefts:?}");
    // Down the page: from C (7 to 8.5) at the top to D (2 to 3) at the bottom, the others in between by their middles: A, E, B.
    let (mut s, ids) = row();
    distribute(&mut s, &ids, "space_down");
    let tops: Vec<f64> = boxes(&s, &ids).iter().map(|b| b.3).collect();
    assert!(tops.iter().zip([6.95, 3.85, 8.5, 3.0, 5.9]).all(|(t, w)| near(*t, w)), "{tops:?}");
}

#[test]
fn boxes_that_overlap_keep_equal_gaps_that_are_below_zero() {
    let mut s = blank_session();
    let ids = [put(&mut s, 0.0, 2.0, 2.0, 1.0), put(&mut s, 0.5, 4.0, 2.0, 1.0), put(&mut s, 3.0, 6.0, 2.0, 1.0)];
    let r = distribute(&mut s, &ids, "space_across");
    assert_eq!(r, json!({"page": 1, "moved": 1}));
    // The span is 0 to 5 and the boxes are 6 wide together: the gap is -0.5, so the middle box is at 1.5.
    assert!(near(box_of(&s, ids[1]).0, 1.5), "{:?}", box_of(&s, ids[1]));
}

#[test]
fn ties_keep_the_pages_drawing_order() {
    // A and E have their tops at 6; A was drawn first, so it comes first below C. Sending A to the back keeps it first; bringing it to the front puts E first.
    let (mut s, [a, b, c, d, e]) = row();
    let ids = [a, b, c, d, e];
    run(&mut s, "shape.order", json!({"ids": [a], "to": "front"}));
    distribute(&mut s, &ids, "top");
    assert!(near(box_of(&s, e).3, 7.125) && near(box_of(&s, a).3, 5.75), "{:?} {:?}", box_of(&s, a), box_of(&s, e));
}

#[test]
fn a_distribution_in_place_is_no_undo_step() {
    let (mut s, ids) = row();
    distribute(&mut s, &ids, "left");
    let (before, shapes) = (steps(&s), boxes(&s, &ids));
    let r = distribute(&mut s, &ids, "left");
    assert_eq!(r, json!({"page": 1, "moved": 0}));
    assert_eq!((steps(&s), boxes(&s, &ids)), (before, shapes));
}

#[test]
fn one_undo_step_named_distribute_shapes_puts_every_shape_back() {
    let (mut s, ids) = row();
    let was = boxes(&s, &ids);
    let before = steps(&s);
    distribute(&mut s, &ids, "space_across");
    assert_eq!(steps(&s), before + 1);
    assert_eq!(s.history().and_then(|h| h.next_undo_label()), Some("Distribute Shapes"));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(boxes(&s, &ids), was);
    assert_eq!(check_session(&s), Ok(()));
}

/// The window's two rows name their step for what they make: `label` names the one undo step, and without it the step is Distribute Shapes.
#[test]
fn the_call_may_name_its_one_undo_step() {
    for (label, with_guides) in [("Distribute Horizontal Spacing", false), ("Distribute Vertical Spacing", true)] {
        let (mut s, ids) = row();
        let before = steps(&s);
        run(&mut s, "shape.distribute", json!({"ids": ids, "how": "space_across", "guides": with_guides, "label": label}));
        assert_eq!(steps(&s), before + 1);
        assert_eq!(s.history().and_then(|h| h.next_undo_label()), Some(label));
    }
    let (mut s, ids) = row();
    run(&mut s, "shape.distribute", json!({"ids": ids, "how": "space_across", "label": null}));
    assert_eq!(s.history().and_then(|h| h.next_undo_label()), Some("Distribute Shapes"));
}

#[test]
fn a_name_that_is_not_a_name_for_an_undo_step_is_refused_before_anything_is_touched() {
    let (mut s, ids) = row();
    for label in [json!(""), json!("   "), json!("two\nlines"), json!(7), json!("x".repeat(500))] {
        refused(&mut s, &json!({"ids": ids, "how": "space_across", "label": label}));
    }
}

// ---- which shapes take part --------------------------------------------------------------------------------------------------------

#[test]
fn fewer_than_three_shapes_are_refused_in_words() {
    let (mut s, [a, b, ..]) = row();
    for ids in [json!([a, b]), json!([a]), json!([a, a, a, b])] {
        let words = refused(&mut s, &json!({"ids": ids, "how": "space_across"}));
        assert!(words.contains("Distribute needs three shapes or more"), "{words}");
    }
}

#[test]
fn a_guide_is_not_counted_and_not_moved() {
    let (mut s, [a, b, c, ..]) = row();
    let guide = id_of(&run(&mut s, "guide.add", json!({"page": 1, "orientation": "vertical", "at": 5.0})));
    let words = refused(&mut s, &json!({"ids": [a, b, guide], "how": "left"}));
    assert!(words.contains("2 of the 3 named"), "{words}");
    // Named with three shapes, the guide stays where it is.
    run(&mut s, "shape.distribute", json!({"ids": [a, b, c, guide], "how": "center"}));
    assert_eq!(run(&mut s, "guide.list", json!({"page": 1}))["guides"][0]["at"], 5.0);
}

#[test]
fn a_turned_shape_is_distributed_by_its_box_on_the_page() {
    let (mut s, [a, b, c, d, e]) = row();
    run(&mut s, "shape.rotate", json!({"ids": [d], "angle": 40}));
    let turned = box_of(&s, d);
    assert!(turned.2 - turned.0 > 1.5, "a turned box is wider than the shape: {turned:?}");
    distribute(&mut s, &[a, b, c, d, e], "left");
    let mut lefts: Vec<f64> = [a, b, c, d, e].iter().map(|id| box_of(&s, *id).0).collect();
    lefts.sort_by(f64::total_cmp);
    let step = lefts[1] - lefts[0];
    assert!(lefts.windows(2).all(|w| near(w[1] - w[0], step)), "{lefts:?}");
}

#[test]
fn a_shape_named_with_its_group_is_carried_by_the_group_and_does_not_count() {
    let (mut s, [a, b, c, d, e]) = row();
    let group = id_of(&run(&mut s, "shape.group", json!({"ids": [b, c]})));
    // The group and a member named together are two shapes named, one that takes part: with the others that is four.
    let r = distribute(&mut s, &[a, group, c, d, e], "left");
    assert!(r["moved"].as_u64().is_some_and(|n| n >= 1), "{r}");
    let mut lefts: Vec<f64> = [a, group, d, e].iter().map(|id| box_of(&s, *id).0).collect();
    lefts.sort_by(f64::total_cmp);
    let step = lefts[1] - lefts[0];
    assert!(lefts.windows(2).all(|w| near(w[1] - w[0], step)), "{lefts:?}");
}

// ---- locks -----------------------------------------------------------------------------------------------------------------------------

/// Gives shape `id` the lock cell `cell` holding `formula`: a shape of a new drawing holds no `Protection` cell, so it is made holding 0 first, as a file holds it.
fn lock(s: &mut Session, id: u32, cell: &str, formula: &str) {
    s.edit("test: a lock cell", |d| {
        let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap());
        d.write_cell(&sheet, &CellAddr::direct(cell), CellEdit::Value(Cell::from_text("0")), WriteOrigin::Drawing)
            .map(|_| ())
            .map_err(|e| EngineError::Internal { cmd: "test".into(), msg: e.to_string() })
    })
    .unwrap();
    run(s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": cell, "formula": formula}));
}

#[test]
fn a_shape_locked_against_moving_sideways_stays_and_is_named() {
    let (mut s, [a, b, c, d, e]) = row();
    lock(&mut s, c, "LockMoveX", "1");
    let was = box_of(&s, c);
    let r = distribute(&mut s, &[a, b, c, d, e], "left");
    assert_eq!(r["locked"], json!([c]), "{r}");
    assert!(r["says"].as_str().is_some_and(|w| w.contains("locked against moving left and right")), "{r}");
    assert_eq!(box_of(&s, c), was, "the locked shape stays");
    assert!(near(box_of(&s, b).0, 3.0) && near(box_of(&s, d).0, 7.0), "the others are placed as if it had moved");
    // A lock against moving up and down does not hold an distribution across the page.
    let (mut s, [a, b, c, d, e]) = row();
    lock(&mut s, c, "LockMoveY", "1");
    let r = distribute(&mut s, &[a, b, c, d, e], "left");
    assert!(r.get("locked").is_none(), "{r}");
}

#[test]
fn locks_that_hold_all_that_is_left_to_move_fail_in_the_words_of_the_lock() {
    let (mut s, [a, b, c, d, e]) = row();
    for id in [b, c, d] {
        lock(&mut s, id, "LockMoveX", "1");
    }
    let words = refused(&mut s, &json!({"ids": [a, b, c, d, e], "how": "left"}));
    assert!(words.contains("locked against moving") && words.contains("left and right"), "{words}");
}

/// V65 with B locked against moving sideways: `center` leaves B where it is and names it in the words of the lock, and nothing else moves, since A and C are the ends. With B on a locked
/// layer the call is refused too.
#[test]
fn v70_the_locked_middle_shape_is_named_and_nothing_moves_and_a_locked_layer_refuses() {
    let (mut s, [a, b, c]) = v65();
    lock(&mut s, b, "LockMoveX", "1");
    let words = refused(&mut s, &json!({"ids": [a, b, c], "how": "center"}));
    assert!(words.contains(&format!("Rectangle.{b} is locked against moving left and right")), "{words}");
    let (mut s, [a, b, c]) = v65();
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": [b], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    let words = refused(&mut s, &json!({"ids": [a, b, c], "how": "center"}));
    assert!(words.contains("\"Frozen\""), "{words}");
}

#[test]
fn a_shape_on_a_locked_layer_refuses_the_whole_call_as_align_does() {
    let (mut s, [a, b, c, ..]) = row();
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": [b], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    let words = refused(&mut s, &json!({"ids": [a, b, c], "how": "left"}));
    assert!(words.contains("\"Frozen\"") && words.contains("locked"), "{words}");
}

// ---- the parameters ----------------------------------------------------------------------------------------------------------------

#[test]
fn the_parameters_are_checked_before_anything_is_touched() {
    let (mut s, [a, b, c, ..]) = row();
    for params in [
        json!({"ids": [a, b, c]}),
        json!({"ids": [a, b, c], "how": "diagonal"}),
        json!({"ids": [a, b, c], "how": "centre"}),
        json!({"ids": [a, b, c], "how": 3}),
        json!({"ids": [a, b, c], "how": "left", "guides": "yes"}),
        json!({"ids": [a, b, 99], "how": "left"}),
        json!({"ids": [], "how": "left"}),
        json!({"how": "left"}),
    ] {
        refused(&mut s, &params);
    }
}

// ---- the guides ------------------------------------------------------------------------------------------------------------------

fn guides(s: &mut Session) -> Vec<(u32, String, f64)> {
    let r = run(s, "guide.list", json!({"page": 1}));
    r["guides"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| (u32::try_from(g["id"].as_u64().unwrap()).unwrap(), g["orientation"].as_str().unwrap().to_owned(), g["at"].as_f64().unwrap()))
        .collect()
}

/// The rectangles distributed with guides by `how`, with a connector from A to B and one from B to C. → the session, the shapes, the connectors, the answer.
fn guided_v65(how: &str) -> (Session, [u32; 3], [u32; 2], Value) {
    let (mut s, ids) = v65();
    let wires =
        [(ids[0], ids[1]), (ids[1], ids[2])].map(|(from, to)| id_of(&run(&mut s, "connector.add", json!({"from": {"id": from}, "to": {"id": to}}))));
    let r = run(&mut s, "shape.distribute", json!({"ids": ids, "how": how, "guides": true}));
    (s, ids, wires, r)
}

/// Whether the begin of connector `wire` is on the box of shape `from` and its end on that of `to`.
fn glued_ends_on(s: &Session, wire: u32, from: u32, to: u32) -> bool {
    let on = |p: (f64, f64), b: B| p.0 > b.0 - TOL && p.0 < b.2 + TOL && p.1 > b.1 - TOL && p.1 < b.3 + TOL;
    let d = doc(s);
    on((num(d, wire, "BeginX"), num(d, wire, "BeginY")), box_of(s, from)) && on((num(d, wire, "EndX"), num(d, wire, "EndY")), box_of(s, to))
}

/// V65 with `center` and guides: upright guides at 1.5, 4 and 6.5. The last moved to 8.5: the second goes to 5, B's middle to (5, 8.5), C's to (8.5, 7), and a connector glued to B is
/// routed again. One Undo of the first command takes away the three guides and puts B back.
#[test]
fn v68_the_guides_of_center_follow_the_last_and_the_connectors_follow_the_shapes() {
    let (mut s, [a, b, c], wires, r) = guided_v65("center");
    let made = ids_of(&r["guides"]);
    let listed = guides(&mut s);
    assert_eq!(listed.iter().map(|g| (g.0, g.1.as_str())).collect::<Vec<_>>(), made.iter().map(|g| (*g, "vertical")).collect::<Vec<_>>());
    let at: Vec<f64> = listed.iter().map(|g| g.2).collect();
    assert!(at.iter().zip([1.5, 4.0, 6.5]).all(|(g, w)| near(*g, w)), "{at:?}");
    assert_eq!(ids_of(&r["held"]).len(), 3, "{r}");
    assert_eq!(r["loose"], json!([]), "{r}");
    run(&mut s, "guide.move", json!({"id": made[2], "at": 8.5}));
    assert!(near(guides(&mut s)[1].2, 5.0), "the second guide goes to 5: {:?}", guides(&mut s));
    let (mb, mc) = (middle_of(&s, b), middle_of(&s, c));
    assert!(near(mb.0, 5.0) && near(mb.1, 8.5), "B is at {mb:?}");
    assert!(near(mc.0, 8.5) && near(mc.1, 7.0), "C is at {mc:?}");
    assert!(near(middle_of(&s, a).0, 1.5), "A stays");
    for (wire, pair) in wires.iter().zip([[a, b], [b, c]]) {
        assert!(glued_ends_on(&s, *wire, pair[0], pair[1]), "connector {wire} left its shapes");
    }
    // The move of the guide is a step of its own; one more undo takes the guides and the distribution away.
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert!(guides(&mut s).is_empty());
    assert!(near(middle_of(&s, b).0, 3.2), "B is back at {:?}", middle_of(&s, b));
}

/// V65 with `space_across` and guides: guides at the middles, 1.5, 3.5 and 6.5. The last moved to 7.5: the second goes to 4, and the gaps are both 1 in. The second then dragged to
/// 4.5: it stays there when the last is moved again. A build that puts the guides at the left edges, 1, 2.5 and 5, fails.
#[test]
fn v69_the_guides_of_equal_gaps_stand_at_the_middles_and_an_inner_guide_moved_by_hand_leaves_the_set() {
    let (mut s, [a, b, c], _, r) = guided_v65("space_across");
    let made = ids_of(&r["guides"]);
    let at: Vec<f64> = guides(&mut s).iter().map(|g| g.2).collect();
    assert!(at.iter().zip([1.5, 3.5, 6.5]).all(|(g, w)| near(*g, w)), "{at:?}");
    // Each shape is held to the guide through its middle: the cell of the middle across the page, not of an edge.
    let held = |cell: &str| doc(&s).page(1).unwrap().connects.iter().filter(|c| c.from_cell.as_deref() == Some(cell)).count();
    assert_eq!((held("AlignCenter"), held("AlignLeft")), (3, 0));
    run(&mut s, "guide.move", json!({"id": made[2], "at": 7.5}));
    assert!(near(guides(&mut s)[1].2, 4.0), "{:?}", guides(&mut s));
    let (ba, bb, bc) = (box_of(&s, a), box_of(&s, b), box_of(&s, c));
    assert!(near(bb.0 - ba.2, 1.0) && near(bc.0 - bb.2, 1.0), "the gaps are 1: {ba:?} {bb:?} {bc:?}");
    assert!(near(middle_of(&s, c).0, 7.5) && near(middle_of(&s, b).0, 4.0) && near(middle_of(&s, a).0, 1.5), "the middles are on the guides");
    run(&mut s, "guide.move", json!({"id": made[1], "at": 4.5}));
    assert!(near(middle_of(&s, b).0, 4.5), "its shape follows it: {:?}", middle_of(&s, b));
    run(&mut s, "guide.move", json!({"id": made[2], "at": 8.5}));
    assert!(near(middle_of(&s, b).0, 4.5), "it stays where it is when the last moves again: {:?}", box_of(&s, b));
    assert!(near(middle_of(&s, c).0, 8.5));
}

/// The formula of an inner guide takes half the sizes of the boxes: five boxes of unequal sizes, the last guide moved, and the gaps are equal still, each box on its guide.
#[test]
fn equal_gaps_across_hold_the_middles_and_stay_equal_when_the_last_guide_moves() {
    let (mut s, ids) = row();
    let r = run(&mut s, "shape.distribute", json!({"ids": ids, "how": "space_across", "guides": true}));
    assert_eq!(ids_of(&r["held"]).len(), 5, "{r}");
    let made = ids_of(&r["guides"]);
    // The shapes in order across the page: A, B, C, D, E; the guides are through their middles (lefts 1, 2.75, 5.5, 6.75, 9).
    let want = [1.5, 3.75, 5.75, 7.5, 9.5];
    let at: Vec<f64> = guides(&mut s).iter().map(|g| g.2).collect();
    assert!(at.iter().zip(want).all(|(g, w)| near(*g, w)), "{at:?}");
    run(&mut s, "guide.move", json!({"id": made[4], "at": 13.0}));
    let mut by_left: Vec<B> = boxes(&s, &ids);
    by_left.sort_by(|x, y| x.0.total_cmp(&y.0));
    let gaps: Vec<f64> = by_left.windows(2).map(|w| w[1].0 - w[0].2).collect();
    assert!(gaps.iter().all(|g| near(*g, gaps[0])), "the gaps are equal: {gaps:?}");
    assert!(near((by_left[4].0 + by_left[4].2) / 2.0, 13.0), "the last middle is on its guide: {by_left:?}");
    for (guide, shape) in guides(&mut s).iter().zip(&by_left) {
        assert!(near(guide.2, (shape.0 + shape.2) / 2.0), "guide {} at {} is not through the middle of {shape:?}", guide.0, guide.2);
    }
}

#[test]
fn an_outer_guide_deleted_leaves_the_inner_ones_where_they_are_with_numbers() {
    let (mut s, [a, b, c], _, r) = guided_v65("space_across");
    let made = ids_of(&r["guides"]);
    run(&mut s, "guide.delete", json!({"id": made[0]}));
    let kept = (box_of(&s, a), box_of(&s, b), box_of(&s, c));
    assert!(near(guides(&mut s)[0].2, 3.5), "the inner guide stays: {:?}", guides(&mut s));
    run(&mut s, "guide.move", json!({"id": made[2], "at": 7.0}));
    assert_eq!((box_of(&s, a), box_of(&s, b)), (kept.0, kept.1), "the inner guide has a number and no longer follows");
    assert!(near(middle_of(&s, c).0, 7.0));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn down_the_page_the_guides_of_equal_gaps_run_from_the_top_and_hold_the_middles() {
    let (mut s, ids) = row();
    let r = run(&mut s, "shape.distribute", json!({"ids": ids, "how": "space_down", "guides": true}));
    assert_eq!(ids_of(&r["held"]).len(), 5, "{r}");
    let listed = guides(&mut s);
    assert!(listed.iter().all(|g| g.1 == "horizontal"));
    // Top first: C, A, E, B, D, through the middles of their boxes (the tops are 8.5, 6.95, 5.9, 3.85 and 3).
    let at: Vec<f64> = listed.iter().map(|g| g.2).collect();
    assert!(at.iter().zip([7.75, 6.45, 4.9, 3.45, 2.5]).all(|(g, w)| near(*g, w)), "{at:?}");
    let rows = doc(&s).page(1).unwrap().connects.iter().filter(|c| c.from_cell.as_deref() == Some("AlignMiddle")).count();
    assert_eq!(rows, 5);
    // Moving the lowest guide (the last) down spaces the others again: the gaps stay equal.
    let last = ids_of(&r["guides"])[4];
    run(&mut s, "guide.move", json!({"id": last, "at": 1.0}));
    let mut by_top: Vec<B> = boxes(&s, &ids);
    by_top.sort_by(|x, y| y.3.total_cmp(&x.3));
    let gaps: Vec<f64> = by_top.windows(2).map(|w| w[0].1 - w[1].3).collect();
    assert!(gaps.iter().all(|g| near(*g, gaps[0])), "{gaps:?}");
    assert!(near((by_top[4].1 + by_top[4].3) / 2.0, 1.0), "{by_top:?}");
}

#[test]
fn the_edges_and_the_middles_are_held_by_the_edge_or_the_middle() {
    for (how, key) in [("left", 0), ("center", 1), ("right", 2)] {
        let (mut s, ids) = row();
        let r = run(&mut s, "shape.distribute", json!({"ids": ids, "how": how, "guides": true}));
        assert_eq!(ids_of(&r["held"]).len(), 5, "{how}: {r}");
        let made = ids_of(&r["guides"]);
        let line = |b: B| [b.0, (b.0 + b.2) / 2.0, b.2][key];
        // Every shape's edge or middle is on its guide: the guides are in the order of the shapes across the page.
        let mut by_line = ids.to_vec();
        by_line.sort_by(|x, y| line(box_of(&s, *x)).total_cmp(&line(box_of(&s, *y))));
        for (guide, shape) in guides(&mut s).iter().zip(&by_line) {
            assert!(near(guide.2, line(box_of(&s, *shape))), "{how}: guide {} at {} for shape {shape}", guide.0, guide.2);
        }
        // Moving the last guide keeps the shapes' lines at equal steps.
        run(&mut s, "guide.move", json!({"id": made[4], "at": 12.0}));
        let mut lines: Vec<f64> = ids.iter().map(|id| line(box_of(&s, *id))).collect();
        lines.sort_by(f64::total_cmp);
        let step = lines[1] - lines[0];
        assert!(lines.windows(2).all(|w| near(w[1] - w[0], step)) && near(lines[4], 12.0), "{how}: {lines:?}");
    }
}

#[test]
fn the_guides_and_the_distribution_are_one_undo_step() {
    let (mut s, ids) = row();
    let was = boxes(&s, &ids);
    let before = steps(&s);
    run(&mut s, "shape.distribute", json!({"ids": ids, "how": "space_across", "guides": true}));
    assert_eq!(steps(&s), before + 1);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(boxes(&s, &ids), was);
    assert!(guides(&mut s).is_empty());
    assert!(doc(&s).page(1).unwrap().connects.is_empty());
}

#[test]
fn a_shape_that_cannot_be_held_stays_and_is_named_and_its_guide_is_still_made() {
    let (mut s, ids) = row();
    run(&mut s, "shape.rotate", json!({"ids": [ids[3]], "angle": 30}));
    let r = run(&mut s, "shape.distribute", json!({"ids": ids, "how": "left", "guides": true}));
    assert_eq!(ids_of(&r["guides"]).len(), 5, "{r}");
    assert_eq!(r["loose"], json!([ids[3]]), "{r}");
    assert_eq!(ids_of(&r["held"]).len(), 4, "{r}");
}

#[test]
fn a_second_distribution_with_guides_across_the_first_keeps_both_holds() {
    let (mut s, ids) = row();
    let across = run(&mut s, "shape.distribute", json!({"ids": ids, "how": "left", "guides": true}));
    let down = run(&mut s, "shape.distribute", json!({"ids": ids, "how": "bottom", "guides": true}));
    assert_eq!(ids_of(&across["held"]).len(), 5, "{across}");
    assert_eq!(ids_of(&down["held"]).len(), 5, "{down}");
    // Each shape is held to a guide of each direction: a row from its left cell and a row from its bottom cell.
    let rows = |cell: &str| doc(&s).page(1).unwrap().connects.iter().filter(|c| c.from_cell.as_deref() == Some(cell)).count();
    assert_eq!((rows("AlignLeft"), rows("AlignBottom")), (5, 5));
    // Moving the last upright guide still redistributes the shapes across, and the shapes stay on their level guides.
    let (last_across, first_down) = (ids_of(&across["guides"])[4], ids_of(&down["guides"])[0]);
    run(&mut s, "guide.move", json!({"id": last_across, "at": 12.0}));
    let mut lefts: Vec<f64> = ids.iter().map(|id| box_of(&s, *id).0).collect();
    lefts.sort_by(f64::total_cmp);
    let step = lefts[1] - lefts[0];
    assert!(lefts.windows(2).all(|w| near(w[1] - w[0], step)) && near(lefts[4], 12.0), "{lefts:?}");
    run(&mut s, "guide.move", json!({"id": first_down, "at": 9.0}));
    let mut bottoms: Vec<f64> = ids.iter().map(|id| box_of(&s, *id).1).collect();
    bottoms.sort_by(f64::total_cmp);
    let step = bottoms[1] - bottoms[0];
    assert!(bottoms.windows(2).all(|w| near(w[1] - w[0], step)) && near(bottoms[4], 9.0), "{bottoms:?}");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn the_guides_take_the_next_ids_and_no_later_shape_takes_one_of_them() {
    let (mut s, ids, _, r) = guided_v65("center");
    let made = ids_of(&r["guides"]);
    let highest = ids.iter().chain(made.iter()).copied().max().unwrap();
    run(&mut s, "edit.undo", json!({}));
    let next = drop_shape(&mut s, "legacy.rectangle", 3.0, 9.0);
    assert!(next > highest, "the id of a guide that was made and undone is not given again: {next} after {highest}");
}

#[test]
fn a_page_that_cannot_hold_a_guide_for_each_shape_refuses_and_changes_nothing() {
    let (mut s, ids) = row();
    for i in 0..998 {
        run(&mut s, "guide.add", json!({"page": 1, "orientation": "vertical", "at": f64::from(i) * 0.01}));
    }
    let words = refused(&mut s, &json!({"ids": ids, "how": "space_across", "guides": true}));
    assert!(words.contains("at most"), "{words}");
}

/// All the guides of a distribution moved by one offset, as a drag of the selected guides moves them, are still a set: the inner guide goes with the outer two and keeps its formula, so
/// an outer guide moved after it spaces it again. Catches a move that writes a number into the inner guide because it is named before the last one.
#[test]
fn the_guides_of_a_distribution_moved_together_are_still_a_set() {
    let (mut s, [_, b, _], _, r) = guided_v65("center");
    let made = ids_of(&r["guides"]);
    run(&mut s, "guide.move", json!({"page": 1, "ids": made, "dx": 1.0, "dy": 0.0}));
    let at: Vec<f64> = guides(&mut s).iter().map(|g| g.2).collect();
    assert!(at.iter().zip([2.5, 5.0, 7.5]).all(|(g, w)| near(*g, w)), "{at:?}");
    run(&mut s, "guide.move", json!({"id": made[2], "at": 9.5}));
    assert!(near(guides(&mut s)[1].2, 6.0), "the inner guide is halfway between the outer two: {:?}", guides(&mut s));
    assert!(near(middle_of(&s, b).0, 6.0), "and B is on it: {:?}", middle_of(&s, b));
}

/// The `PinX` formula of a guide on the first page, when it has one.
fn inner_pin_formula(s: &Session, id: u32) -> Option<String> {
    doc(s).page(1)?.shapes.iter().find(|sh| sh.id == id)?.sheet.cell("PinX").and_then(|c| c.formula.text().map(str::to_owned))
}

/// The guides of a distribution moved together in every order of the three are a set: the same places, and the same formula on the inner guide.
#[test]
fn the_guides_of_a_distribution_moved_together_keep_their_places_and_formula_in_every_order() {
    let mut seen: Option<(Vec<f64>, Option<String>)> = None;
    for order in [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
        let (mut s, [_, b, _], _, r) = guided_v65("center");
        let made = ids_of(&r["guides"]);
        let ids: Vec<u32> = order.iter().map(|i| made[*i]).collect();
        let before = inner_pin_formula(&s, made[1]);
        assert!(
            before.as_ref().is_some_and(|f| f.contains(&format!("Sheet.{}!", made[0])) && f.contains(&format!("Sheet.{}!", made[2]))),
            "{order:?}: {before:?}"
        );
        run(&mut s, "guide.move", json!({"page": 1, "ids": ids, "dx": 1.0, "dy": 0.0}));
        let at: Vec<f64> = guides(&mut s).iter().map(|g| g.2).collect();
        assert!(at.iter().zip([2.5, 5.0, 7.5]).all(|(g, w)| near(*g, w)), "{order:?}: {at:?}");
        let after = inner_pin_formula(&s, made[1]);
        assert_eq!(after, before, "{order:?}: the inner guide keeps its formula");
        run(&mut s, "guide.move", json!({"id": made[2], "at": 9.5}));
        assert!(near(guides(&mut s)[1].2, 6.0), "{order:?}: the inner guide still follows the outer two: {:?}", guides(&mut s));
        assert!(near(middle_of(&s, b).0, 6.0), "{order:?}: and B is on it: {:?}", middle_of(&s, b));
        let seen_now = (at, after);
        match &seen {
            Some(first) => assert_eq!(first, &seen_now, "{order:?}: the same places and formula as the first order"),
            None => seen = Some(seen_now),
        }
    }
}

/// The inner guide follows both outer guides: moved with the first alone it is written a number, whichever of the pair is named first, and stays where it moved.
#[test]
fn moving_the_first_and_the_inner_guide_without_the_last_writes_the_inner_guide_a_number() {
    for order in [[0, 1], [1, 0]] {
        let (mut s, [_, b, _], _, r) = guided_v65("center");
        let made = ids_of(&r["guides"]);
        let ids: Vec<u32> = order.iter().map(|i| made[*i]).collect();
        run(&mut s, "guide.move", json!({"page": 1, "ids": ids, "dx": 1.0, "dy": 0.0}));
        let at: Vec<f64> = guides(&mut s).iter().map(|g| g.2).collect();
        assert!(at.iter().zip([2.5, 5.0, 6.5]).all(|(g, w)| near(*g, w)), "{order:?}: {at:?}");
        let inner = doc(&s).page(1).unwrap().shapes.iter().find(|sh| sh.id == made[1]).unwrap();
        assert!(
            inner.sheet.cell("PinX").is_some_and(|c| c.formula.text().is_none()),
            "{order:?}: the inner guide has a number: {:?}",
            inner.sheet.cell("PinX")
        );
        run(&mut s, "guide.move", json!({"id": made[2], "at": 9.5}));
        assert!(near(guides(&mut s)[1].2, 5.0), "{order:?}: the inner guide stays where it moved: {:?}", guides(&mut s));
        assert!(near(middle_of(&s, b).0, 5.0), "{order:?}: and B stays on it: {:?}", middle_of(&s, b));
    }
}

/// A guide point and a line guide moved together each go by the offset of its own: both pins of the point, and the line across its own direction only.
#[test]
fn a_guide_point_and_a_line_guide_moved_together_each_go_by_their_own_offset() {
    let mut s = blank_session();
    let point = u32::try_from(run(&mut s, "guide.add", json!({"page": 1, "x": 2.0, "y": 3.0}))["id"].as_u64().unwrap()).unwrap();
    let line = u32::try_from(run(&mut s, "guide.add", json!({"page": 1, "orientation": "vertical", "at": 4.0}))["id"].as_u64().unwrap()).unwrap();
    let moved = run(&mut s, "guide.move", json!({"page": 1, "ids": [line, point], "dx": 1.0, "dy": 2.0}));
    assert_eq!(moved["moved"], json!(true), "{moved}");
    let listed = run(&mut s, "guide.list", json!({"page": 1}));
    assert_eq!(listed["guides"], json!([{"id": line, "orientation": "vertical", "at": 5.0}]), "{listed}");
    assert_eq!(listed["points"], json!([{"id": point, "x": 3.0, "y": 5.0}]), "{listed}");
    assert_eq!(check_session(&s), Ok(()));
}
