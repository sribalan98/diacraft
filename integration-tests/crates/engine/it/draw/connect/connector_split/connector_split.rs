//! **A shape dropped or moved onto a connector splits it** (and its V4).
//!
//! The drawings are new blank drawings (their page writes `PageShapeSplit` 1) with two rectangles, A on the left and B on the right, joined by a
//! connector from A to B that runs level between them; C is the shape dropped or moved onto it.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, FormulaSlot, Owner, Resolver, Row, Section, SheetRef, Value as Held};
use diacraft_engine::Session;
use diacraft_engine::draw::{EndGlue, connector_info};
use serde_json::{Value, json};

use crate::draw::data::hyperlinks::edit_shape;
use crate::draw::shapes::edit::{doc, id_of};
use crate::draw::shapes::edit_foreign::Dir;
use crate::{check_session, run};

/// Where A and B go (inches): level with each other, six inches apart, so that the connector between them is one level leg at `Y`.
const Y: f64 = 4.0;
const A_X: f64 = 2.0;
const B_X: f64 = 8.0;
/// The middle of the connector, where C is dropped.
const MIDDLE: f64 = 5.0;

/// Where C is let go and where the split leaves it, on the drawing.
const V12: [((f64, f64), (f64, f64)); 4] =
    [((6.2398, 6.49), (6.2398, 6.5)), ((5.25, 6.49), (4.375, 6.5)), ((4.107, 6.49), (4.375, 6.5)), ((6.2398, 6.653), (6.2398, 6.5))];

/// A new blank US drawing with A, B and the connector from A to B → (session, A, B, the connector).
fn drawing() -> (Session, u32, u32, u32) {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": "us" }));
    let a = id_of(&run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": A_X, "y": Y })));
    let b = id_of(&run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": B_X, "y": Y })));
    let x = id_of(&run(&mut s, "connector.add", json!({ "from": { "id": a }, "to": { "id": b } })));
    (s, a, b, x)
}

/// The shapes the two ends of connector `id` are glued to.
fn ends(s: &Session, id: u32) -> (Option<u32>, Option<u32>) {
    let info = connector_info(doc(s), 1, id);
    (info.begin.map(EndGlue::shape), info.end.map(EndGlue::shape))
}

/// Every pair of shapes some connector of page 1 joins, as (begin, end), with the connector.
fn joined(s: &Session) -> Vec<(u32, u32, u32)> {
    let d = doc(s);
    let ids: Vec<u32> = d.page(1).unwrap().shapes.iter().map(|shape| shape.id).collect();
    ids.into_iter()
        .filter_map(|id| {
            let info = connector_info(d, 1, id);
            Some((info.begin?.shape(), info.end?.shape(), id))
        })
        .collect()
}

fn number(s: &Session, id: u32, cell: &str) -> f64 {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    Resolver::new(d).resolve(&SheetRef::Shape(at), &CellAddr::direct(cell)).unwrap().value.cell.unwrap().value.as_ref().unwrap().number().unwrap()
}

fn undo_steps(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

/// The connector a split added, from the answer's `split`.
fn added(answer: &Value) -> u32 {
    u32::try_from(answer["split"]["added"].as_u64().unwrap_or_else(|| panic!("no split in {answer}"))).unwrap()
}

/// Given a connector from A to B with splitting on at all three levels, when a 2-D shape C is dropped on it, expect connectors A to C and C to B and none from A to B, in the
/// drop's one undo step; C, let go 1.5 in from A (its own length), stays where it fell; undo leaves the one connector from A to B.
#[test]
fn v4_a_shape_dropped_on_a_connector_splits_it_into_a_to_c_and_c_to_b_in_one_undo_step() {
    let (mut s, a, b, x) = drawing();
    let before = doc(&s).clone();
    let steps = undo_steps(&s);
    let answer = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": MIDDLE, "y": Y }));
    let c = id_of(&answer);
    assert_eq!(answer["split"]["cut"], x, "{answer}");
    let y = added(&answer);
    assert_eq!(ends(&s, x), (Some(a), Some(c)), "the first part keeps its begin glue and ends at C");
    assert_eq!(ends(&s, y), (Some(c), Some(b)), "the second part begins at C and keeps the end glue");
    let pairs: Vec<(u32, u32)> = joined(&s).into_iter().map(|(from, to, _)| (from, to)).collect();
    assert!(!pairs.contains(&(a, b)), "no connector from A to B is left: {pairs:?}");
    assert_eq!(pairs.iter().filter(|p| **p == (a, c)).count(), 1, "{pairs:?}");
    assert_eq!(pairs.iter().filter(|p| **p == (c, b)).count(), 1, "{pairs:?}");
    assert_eq!(undo_steps(&s), steps + 1, "one undo step");
    // C is no nearer A than its own length, and its middle is on the line: the split does not move it.
    assert!((number(&s, c, "PinX") - MIDDLE).abs() < 1e-9 && (number(&s, c, "PinY") - Y).abs() < 1e-9);
    // The second part is the first's kind: the same master (none here) and its arrowhead at B.
    let d = doc(&s);
    let (first, second) = (d.find_shape(Owner::Page(1), x).unwrap(), d.find_shape(Owner::Page(1), y).unwrap());
    assert_eq!(d.shape(&first).unwrap().master, d.shape(&second).unwrap().master);
    assert_eq!(number(&s, y, "EndArrow"), number(&s, x, "EndArrow"));
    assert_eq!(check_session(&s), Ok(()));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s).pages, before.pages, "undo leaves the one connector from A to B");
    assert_eq!(ends(&s, x), (Some(a), Some(b)));
}

/// The page's switch off (`PageShapeSplit` 0) splits nothing, whatever the two shapes say.
#[test]
fn the_page_switch_off_splits_nothing() {
    let (mut s, a, b, x) = drawing();
    run(&mut s, "page.set_routing", json!({ "split": false }));
    let answer = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": MIDDLE, "y": Y }));
    assert!(answer.get("split").is_none(), "{answer}");
    assert_eq!(ends(&s, x), (Some(a), Some(b)));
    assert_eq!(joined(&s).len(), 1);
}

/// The connector's switch off (`ShapeSplittable` 0 on the connector) splits nothing.
#[test]
fn a_connector_that_is_not_splittable_is_not_split() {
    let (mut s, a, b, x) = drawing();
    run(&mut s, "sheet.set_cell", json!({ "id": x, "page": 1, "cell": "ShapeSplittable", "formula": "0" }));
    let answer = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": MIDDLE, "y": Y }));
    assert!(answer.get("split").is_none(), "{answer}");
    assert_eq!(ends(&s, x), (Some(a), Some(b)));
}

/// The dropped shape's switch off (`ShapeSplit` 0) splits nothing: C, dropped away from the connector and given `ShapeSplit` 0, is moved onto it.
#[test]
fn a_shape_that_does_not_split_leaves_the_connector_whole() {
    let (mut s, a, b, x) = drawing();
    let c = id_of(&run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": MIDDLE, "y": 1.0 })));
    run(&mut s, "sheet.set_cell", json!({ "id": c, "page": 1, "cell": "ShapeSplit", "formula": "0" }));
    let answer = run(&mut s, "shape.move", json!({ "ids": [c], "dx": 0.0, "dy": Y - 1.0 }));
    assert!(answer.get("split").is_none(), "{answer}");
    assert_eq!(ends(&s, x), (Some(a), Some(b)));
    // The same shape with `ShapeSplit` 1 splits it when it is moved off and back on.
    run(&mut s, "sheet.set_cell", json!({ "id": c, "page": 1, "cell": "ShapeSplit", "formula": "1" }));
    run(&mut s, "shape.move", json!({ "ids": [c], "dx": 0.0, "dy": -3.0 }));
    let answer = run(&mut s, "shape.move", json!({ "ids": [c], "dx": 0.0, "dy": 3.0 }));
    assert_eq!(answer["split"]["cut"], x, "{answer}");
    assert_eq!(ends(&s, x), (Some(a), Some(c)));
}

/// A shape moved onto a connector splits it as a drop does, in the move's one undo step, and stays where the move put it.
#[test]
fn a_shape_moved_onto_a_connector_splits_it_in_the_moves_one_undo_step() {
    let (mut s, a, b, x) = drawing();
    let c = id_of(&run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": MIDDLE, "y": 1.0 })));
    let before = doc(&s).clone();
    let steps = undo_steps(&s);
    let answer = run(&mut s, "shape.move", json!({ "ids": [c], "dx": 0.0, "dy": Y - 1.0 }));
    assert_eq!(answer["split"]["cut"], x, "{answer}");
    let y = added(&answer);
    assert_eq!(ends(&s, x), (Some(a), Some(c)));
    assert_eq!(ends(&s, y), (Some(c), Some(b)));
    assert_eq!(undo_steps(&s), steps + 1, "one undo step");
    assert!((number(&s, c, "PinX") - MIDDLE).abs() < 1e-9 && (number(&s, c, "PinY") - Y).abs() < 1e-9);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s).pages, before.pages);
}

/// Drops and moves that split nothing: a one-dimensional shape dropped on the connector, a shape dropped away from it, and several shapes moved onto it together.
#[test]
fn a_one_dimensional_shape_a_drop_elsewhere_and_a_move_of_several_split_nothing() {
    let (mut s, a, b, x) = drawing();
    let line = run(&mut s, "shape.drop", json!({ "master": "connectors.dynamic-connector", "page": 1, "x": MIDDLE, "y": Y }));
    assert!(line.get("split").is_none(), "a 1-D shape splits nothing: {line}");
    let away = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": MIDDLE, "y": 1.0 }));
    assert!(away.get("split").is_none(), "{away}");
    let c = id_of(&away);
    let d = id_of(&run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": MIDDLE + 2.0, "y": 7.0 })));
    let both = run(&mut s, "shape.move", json!({ "ids": [c, d], "dx": 0.0, "dy": Y - 1.0 }));
    assert!(both.get("split").is_none(), "a move of several shapes splits nothing: {both}");
    assert_eq!(ends(&s, x), (Some(a), Some(b)));
}

/// The two parts of a split come back from a VSDX save glued as they were: A to C and C to B, and none from A to B.
#[test]
fn a_split_comes_back_from_a_vsdx_save_glued_as_it_was() {
    let dir = Dir::new();
    let (mut s, a, b, x) = drawing();
    let answer = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": MIDDLE, "y": Y }));
    let (c, y) = (id_of(&answer), added(&answer));
    let path = dir.path("split.vsdx");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": path }));
    assert_eq!(ends(&back, x), (Some(a), Some(c)));
    assert_eq!(ends(&back, y), (Some(c), Some(b)));
    let pairs: Vec<(u32, u32)> = joined(&back).into_iter().map(|(from, to, _)| (from, to)).collect();
    assert!(!pairs.contains(&(a, b)), "{pairs:?}");
    assert_eq!(check_session(&back), Ok(()));
}

/// A cell held anywhere decides. A `ShapeSplit` of 0 on the master's shape (as a file's master may hold it, where the root holds 0) keeps its instances from splitting.
#[test]
fn a_switch_held_by_the_master_decides_for_its_instances() {
    let (mut s, a, b, x) = drawing();
    // The drop's answer names the master in the drawing.
    let master = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": MIDDLE, "y": 1.0 }))["master"].as_u64().unwrap();
    run(&mut s, "sheet.set_cell", json!({ "master": master, "id": 5, "cell": "ShapeSplit", "formula": "0" }));
    let answer = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": MIDDLE, "y": Y }));
    assert!(answer.get("split").is_none(), "the master's 0 decides: {answer}");
    assert_eq!(ends(&s, x), (Some(a), Some(b)));
}

/// The cell a sheet holds itself, as a number: `None` when it holds none.
fn own(sheet: &diacraft_doc::Sheet, name: &str) -> Option<f64> {
    sheet.cell(name).and_then(|c| c.value.as_ref()?.number())
}

/// A built-in 2-D master holds `ShapeSplit` 1, a connector master and a connector DiaCraft makes hold `ShapeSplittable` 1, as the
/// reference's masters do, so that a file DiaCraft saves splits elsewhere too; a VSDX save and reopen keeps them.
#[test]
fn built_in_masters_and_the_connectors_diacraft_makes_hold_the_split_cells_and_a_vsdx_save_keeps_them() {
    let dir = Dir::new();
    let (mut s, _, _, x) = drawing();
    let line = run(&mut s, "shape.drop", json!({ "master": "connectors.dynamic-connector", "page": 1, "x": MIDDLE, "y": 7.0 }));
    let rectangle_master = {
        let d = doc(&s);
        d.shape(&d.find_shape(Owner::Page(1), 1).unwrap()).unwrap().master.unwrap()
    };
    let line_master = u32::try_from(line["master"].as_u64().unwrap()).unwrap();
    let check = |s: &Session, words: &str| {
        let d = doc(s);
        let master_shape = |m: u32| d.master(m).unwrap().shapes.iter().next().unwrap().sheet.clone();
        assert_eq!(own(&master_shape(rectangle_master), "ShapeSplit"), Some(1.0), "{words}: a 2-D master splits");
        assert_eq!(own(&master_shape(rectangle_master), "ShapeSplittable"), None, "{words}: and is no splittable line");
        assert_eq!(own(&master_shape(line_master), "ShapeSplittable"), Some(1.0), "{words}: a connector master may be split");
        assert_eq!(own(&master_shape(line_master), "ShapeSplit"), None, "{words}");
        let made = d.shape(&d.find_shape(Owner::Page(1), x).unwrap()).unwrap().sheet.clone();
        assert_eq!(own(&made, "ShapeSplittable"), Some(1.0), "{words}: a connector connector.add makes may be split");
    };
    check(&s, "made");
    let path = dir.path("cells.vsdx");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": path }));
    check(&back, "after a VSDX save and reopen");
}

/// A shape whose box reaches both ends of a connector (it fills the gap between the two shapes the connector joins) splits nothing: each part would have no length.
#[test]
fn a_shape_that_fills_the_gap_between_the_ends_splits_nothing() {
    let (mut s, a, _, x) = drawing();
    let c = id_of(&run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": MIDDLE, "y": Y })));
    assert_eq!(ends(&s, x), (Some(a), Some(c)), "V4 first");
    // A is 1.5 wide at 2 (its right side at 2.75) and C at 5 (its left side at 4.25): a rectangle 1.5 wide at 3.5 reaches both ends of the connector from A to C.
    let filler = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": 3.5, "y": Y }));
    assert!(filler.get("split").is_none(), "{filler}");
    assert_eq!(ends(&s, x), (Some(a), Some(c)));
}

/// The drawing: boxes A and B, 2 by 1 in at (2.25, 6.5) and (6.25, 6.5), and one connector straight from (3.25, 6.5) to (5.25, 6.5), glued to A's right and B's left connection
/// points, or, `whole`, to the whole of A and of B (they then hold no connection point to glue to) → (session, A, B, the connector).
fn census_drawing(whole: bool) -> (Session, u32, u32, u32) {
    pair(whole, 6.25)
}

/// [`census_drawing`] with B's middle at (`b_x`, 6.5): the connector runs from (3.25, 6.5) to (`b_x` − 1, 6.5).
fn pair(whole: bool, b_x: f64) -> (Session, u32, u32, u32) {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": "us" }));
    let [a, b] = [2.25, b_x].map(|x| {
        let id = id_of(&run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": x, "y": 6.5 })));
        run(&mut s, "sheet.set_cell", json!({ "id": id, "page": 1, "cell": "Width", "formula": "2 in" }));
        for row in (1..=5).filter(|_| whole) {
            run(&mut s, "sheet.delete_row", json!({ "id": id, "page": 1, "section": "Connection", "row": row }));
        }
        id
    });
    let (from, to) = if whole { (json!({ "id": a }), json!({ "id": b })) } else { (json!({ "id": a, "point": 1 }), json!({ "id": b, "point": 3 })) };
    let x = id_of(&run(&mut s, "connector.add", json!({ "from": from, "to": to })));
    let info = connector_info(doc(&s), 1, x);
    assert!(matches!((info.begin, info.end), (Some(EndGlue::Whole { .. }), Some(EndGlue::Whole { .. }))) == whole, "the glue asked for");
    assert_leg(&s, x, (3.25, 6.5), (b_x - 1.0, 6.5));
    (s, a, b, x)
}

/// Connector `id` runs from `begin` to `end` (page inches).
fn assert_leg(s: &Session, id: u32, begin: (f64, f64), end: (f64, f64)) {
    let ends = [(number(s, id, "BeginX"), number(s, id, "BeginY")), (number(s, id, "EndX"), number(s, id, "EndY"))];
    let near = |p: (f64, f64), q: (f64, f64)| (p.0 - q.0).hypot(p.1 - q.1) < 1.0e-6;
    assert!(near(ends[0], begin) && near(ends[1], end), "connector {id} runs {ends:?}, not {begin:?} to {end:?}");
}

/// Drops Rectangle C (1.5 by 1 in) with its middle at (`x`, `y`), or, `moved_from` a place, drops it there first and moves it up to (`x`, `y`) → the answer of the last command.
fn arrive(s: &mut Session, (x, y): (f64, f64), moved_from: Option<f64>) -> Value {
    let Some(from) = moved_from else {
        return run(s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": x, "y": y }));
    };
    let c = id_of(&run(s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": x, "y": from })));
    run(s, "shape.move", json!({ "ids": [c], "dx": 0.0, "dy": y - from }))
}

/// And the near case: C on the line, or a tenth or 0.24 of its shorter side off it, splits the connector: the first part ends at C's left side and the second
/// begins at its right side, with the whole glue on A and B and with glue to their connection points (where C leaves gaps of 0.375 and 0.125 in).
#[test]
fn v4_and_v5_a_shape_on_the_line_or_under_a_quarter_off_it_splits_it() {
    // Every case is tried before any is reported, so a failure names them all.
    let mut wrong = Vec::new();
    for whole in [true, false] {
        for (y, moved_from) in [(6.5, None), (6.5, Some(3.0)), (6.6, None), (6.74, None)] {
            let (mut s, a, b, x) = census_drawing(whole);
            let answer = arrive(&mut s, (4.375, y), moved_from);
            assert_eq!(answer["split"]["cut"], x, "C at {y}: {answer}");
            let second = added(&answer);
            assert_eq!((ends(&s, x).0, ends(&s, second).1), (Some(a), Some(b)), "C at {y}");
            let (first, last) = (connector_info(doc(&s), 1, x).end, connector_info(doc(&s), 1, second).begin);
            assert!(matches!((first, last), (Some(EndGlue::Whole { .. }), Some(EndGlue::Whole { .. }))), "C at {y}: {first:?} {last:?}");
            let sides = (number(&s, x, "EndX"), number(&s, second, "BeginX"));
            if (sides.0 - 3.625).abs() >= 1.0e-6 || (sides.1 - 5.125).abs() >= 1.0e-6 {
                wrong.push(format!(
                    "whole {whole}, C at {y}, moved from {moved_from:?}: the first ends at x {}, the second begins at x {}",
                    sides.0, sides.1
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "each part ends at the near side of C:\n{}", wrong.join("\n"));
}

/// A split puts the first part's begin on A where a connector drawn in one step from A to the dropped shape begins, when A and the dropped shape are
/// both glued by the whole of them.
#[test]
fn a_split_puts_the_first_parts_whole_glued_begin_where_a_connector_made_in_one_step_does() {
    let whole_box = |s: &mut Session, at: (f64, f64)| -> u32 {
        let id = id_of(&run(s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": at.0, "y": at.1 })));
        run(s, "sheet.set_cell", json!({ "id": id, "page": 1, "cell": "Width", "formula": "2 in" }));
        for row in 1..=5 {
            run(s, "sheet.delete_row", json!({ "id": id, "page": 1, "section": "Connection", "row": row }));
        }
        id
    };
    // A and B on a slant, and C dropped on the middle of the straight connector between them, so that A to C bends the begin to the other place on A.
    let (a_at, b_at, c_at) = ((2.25, 3.0), (7.25, 5.4), (4.25, 4.45));
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": "us" }));
    let a = whole_box(&mut s, a_at);
    let b = whole_box(&mut s, b_at);
    let x = id_of(&run(&mut s, "connector.add", json!({ "from": { "id": a }, "to": { "id": b } })));
    run(&mut s, "connector.style", json!({ "style": "straight", "ids": [x] }));
    let answer = run(&mut s, "shape.drop", json!({ "master": "chen.entity", "stencil": "chen", "page": 1, "x": c_at.0, "y": c_at.1 }));
    assert_eq!(answer["split"]["cut"], x, "{answer}");
    let first = (number(&s, x, "BeginX"), number(&s, x, "BeginY"));

    let mut t = Session::isolated();
    run(&mut t, "file.new", json!({ "units": "us" }));
    run(&mut t, "connector.style", json!({ "style": "straight" }));
    let a_t = whole_box(&mut t, a_at);
    let c_t = id_of(&run(&mut t, "shape.drop", json!({ "master": "chen.entity", "stencil": "chen", "page": 1, "x": c_at.0, "y": c_at.1 })));
    let made = id_of(&run(&mut t, "connector.add", json!({ "from": { "id": a_t }, "to": { "id": c_t } })));
    let want = (number(&t, made, "BeginX"), number(&t, made, "BeginY"));
    assert!((first.0 - want.0).abs() < 1e-6 && (first.1 - want.1).abs() < 1e-6, "the first part begins at {first:?}, not {want:?}");
}

/// A connector glued to connection points, with room on both sides of C (B an inch further off): each part ends at the near side of C.
#[test]
fn a_split_of_a_point_glued_connector_with_room_ends_each_part_at_the_near_side() {
    let (mut s, _, b, x) = census_drawing(false);
    run(&mut s, "shape.move", json!({ "ids": [b], "dx": 1.0, "dy": 0.0 }));
    let second = added(&arrive(&mut s, (4.5, 6.5), None));
    // C, let go 0.5 in from A, is put 0.375 in from it: its sides stand at 3.625 and 5.125.
    assert_leg(&s, x, (3.25, 6.5), (3.625, 6.5));
    assert_leg(&s, second, (5.125, 6.5), (6.25, 6.5));
}

/// A quarter of the shorter side: C whose middle is 0.26, 0.375, 0.3974 or 0.5 times its shorter side off the line is not split, dropped or moved there, whether
/// the connector is glued to connection points or to the whole of A and B. The connector stays as it was.
#[test]
fn v5_a_shape_whose_middle_is_over_a_quarter_of_its_side_off_the_line_splits_nothing() {
    let cases = [
        (false, (4.125, 6.76), None),
        (false, (4.125, 6.875), None),
        (false, (4.125, 7.0), None),
        (false, (4.125, 6.875), Some(3.0)),
        (false, (4.25, 6.875), None),
        (true, (4.25, 6.8974), None),
        (true, (4.25, 6.8974), Some(3.0)),
    ];
    // Every case is tried before any is reported, so a failure names them all.
    let mut wrong = Vec::new();
    for (whole, place, moved_from) in cases {
        let (mut s, a, b, x) = census_drawing(whole);
        let shape_of = |s: &Session| doc(s).shape(&doc(s).find_shape(Owner::Page(1), x).unwrap()).unwrap().clone();
        let before = shape_of(&s);
        let answer = arrive(&mut s, place, moved_from);
        if answer.get("split").is_some() || joined(&s) != vec![(a, b, x)] || shape_of(&s) != before {
            wrong.push(format!("whole {whole}, C at {place:?}, moved from {moved_from:?}: split {:?}", answer.get("split")));
        }
    }
    assert!(wrong.is_empty(), "the connector must stay as it was:\n{}", wrong.join("\n"));
}

/// The formula shape `id` of page 1 holds in its own cell `name`, or nothing.
fn formula(s: &Session, id: u32, name: &str) -> String {
    let d = doc(s);
    let shape = d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap();
    match shape.sheet.cell(name).map(|cell| &cell.formula) {
        Some(FormulaSlot::Local(f)) => f.source.to_string(),
        _ => String::new(),
    }
}

/// Both parts of a split connector are glued to the whole of C, not to a connection point of it, and the first part keeps its cells.
#[test]
fn v9_both_parts_are_glued_to_the_whole_of_the_dropped_shape() {
    let (mut s, a, b, x) = census_drawing(true);
    let cells = |s: &Session| {
        let d = doc(s);
        let sheet = d.shape(&d.find_shape(Owner::Page(1), x).unwrap()).unwrap().sheet.clone();
        ["ConFixedCode", "ObjType", "ShapeSplittable"].map(|name| own(&sheet, name))
    };
    let before = cells(&s);
    let answer = arrive(&mut s, (4.25, 6.5), None);
    let c = id_of(&answer);
    let y = added(&answer);
    let (first, second) = (connector_info(doc(&s), 1, x), connector_info(doc(&s), 1, y));
    assert_eq!((first.begin.map(EndGlue::shape), second.end.map(EndGlue::shape)), (Some(a), Some(b)));
    assert_eq!((first.end, second.begin), (Some(EndGlue::Whole { shape: c }), Some(EndGlue::Whole { shape: c })), "the whole of C");
    // C, let go 0.25 in from A, is put 0.375 in from it: its sides stand at 3.625 and 5.125.
    assert_leg(&s, x, (3.25, 6.5), (3.625, 6.5));
    assert_leg(&s, y, (5.125, 6.5), (5.25, 6.5));
    for (id, cell) in [(x, "EndX"), (x, "EndY"), (y, "BeginX"), (y, "BeginY")] {
        assert!(formula(&s, id, cell).starts_with("_WALKGLUE("), "{cell} of {id}: {}", formula(&s, id, cell));
    }
    let at_c: Vec<(u32, Option<u32>)> =
        doc(&s).page(1).unwrap().connects.iter().filter(|r| r.to_sheet == c).map(|r| (r.from_sheet, r.to_part)).collect();
    assert_eq!(at_c.len(), 2, "{at_c:?}");
    assert!(at_c.iter().all(|(_, part)| *part == Some(3)), "ToPart 3: {at_c:?}");
    assert_eq!(cells(&s), before, "the first part keeps ConFixedCode, ObjType and ShapeSplittable");
    assert_eq!(check_session(&s), Ok(()));
}

/// Where the page point `p` is in the frame of shape `id`, a top-level shape that is not flipped: turned back about its pin by its angle, from its local pin. A cell the shape does not
/// hold reads 0.
fn local_of(s: &Session, id: u32, p: (f64, f64)) -> (f64, f64) {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    let res = Resolver::new(d);
    let held = |name: &str| {
        res.resolve(&SheetRef::Shape(at.clone()), &CellAddr::direct(name)).and_then(|f| f.value.cell?.value.as_ref()?.number()).unwrap_or(0.0)
    };
    assert_eq!((held("FlipX"), held("FlipY")), (0.0, 0.0), "not flipped");
    let (dx, dy) = (p.0 - held("PinX"), p.1 - held("PinY"));
    let (sin, cos) = held("Angle").sin_cos();
    (held("LocPinX") + dx * cos + dy * sin, held("LocPinY") - dx * sin + dy * cos)
}

/// Gives shape `id` a `Geometry` section of a `MoveTo` and one `PolylineTo` row, in the shape's own frame: the pen starts at `from`, goes to `via` in turn and ends at `to` (all page
/// inches).
fn polyline_route(s: &mut Session, id: u32, from: (f64, f64), via: &[(f64, f64)], to: (f64, f64)) {
    let held = |v: f64| Cell::constant(Held::from_text(&v.to_string())).with_unit("IN");
    let mut vertices = String::from("POLYLINE(1,1");
    for p in via {
        let p = local_of(s, id, *p);
        vertices.push_str(&format!(",{},{}", p.0, p.1));
    }
    vertices.push(')');
    let row = |ix: u32, kind: &str, at: (f64, f64), a: Option<Cell>| {
        let mut row = Row { ix: Some(ix), row_type: Some(Arc::from(kind)), ..Row::default() };
        row.cells.insert("X".into(), held(at.0));
        row.cells.insert("Y".into(), held(at.1));
        if let Some(a) = a {
            row.cells.insert("A".into(), a);
        }
        Arc::new(row)
    };
    let constructor = Cell::constant(Held::from_text(&vertices)).with_unit("POLYLINE");
    let (first, last) = (local_of(s, id, from), local_of(s, id, to));
    edit_shape(s, id, |shape| {
        let sheet = Arc::make_mut(&mut shape.sheet);
        sheet.sections.retain(|section| section.name.as_str() != "Geometry");
        let mut geometry = Section::new("Geometry", Some(0));
        geometry.rows.push(row(1, "MoveTo", first, None));
        geometry.rows.push(row(2, "PolylineTo", last, Some(constructor)));
        sheet.sections.push(Arc::new(geometry));
    });
}

/// A connector's path is every vertex of its rows, not the line from the begin to the end of a `PolylineTo` row. A shape dropped on that chord,
/// away from the path, splits nothing; a shape dropped on the path splits it.
#[test]
fn a_polyline_route_is_split_on_its_path_and_not_on_the_chord_between_its_ends() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": "us" }));
    let x = id_of(&run(&mut s, "connector.add", json!({ "from": { "x": 1.0, "y": 2.0 }, "to": { "x": 7.0, "y": 2.0 } })));
    polyline_route(&mut s, x, (1.0, 2.0), &[(1.0, 6.0), (7.0, 6.0)], (7.0, 2.0));
    let on_the_chord = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": 4.0, "y": 2.0 }));
    assert!(on_the_chord.get("split").is_none(), "the path passes four inches above: {on_the_chord}");
    let on_the_path = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": 4.0, "y": 6.0 }));
    assert_eq!(on_the_path["split"]["cut"], x, "the top of the path: {on_the_path}");
}

/// A shape that names the connector in a formula of a `Geometry` row (not only in a cell of its own) is held by it and never splits it.
#[test]
fn a_shape_whose_geometry_row_names_the_connector_does_not_split_it() {
    let (mut s, a, b, x) = drawing();
    let c = id_of(&run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": MIDDLE, "y": 1.0 })));
    let formula = format!("Width*1+Sheet.{x}!Width*0");
    run(&mut s, "sheet.set_cell", json!({ "id": c, "page": 1, "cell": "Geometry1.X2", "formula": formula }));
    let answer = run(&mut s, "shape.move", json!({ "ids": [c], "dx": 0.0, "dy": Y - 1.0 }));
    assert!(answer.get("split").is_none(), "the shape depends on the connector: {answer}");
    assert_eq!(ends(&s, x), (Some(a), Some(b)));
    assert_eq!(joined(&s).len(), 1);
}

/// The drawing: a US page 12 by 12 in, boxes A and B, 2 by 1 in at (2.25, 6.5) and (10.25, 6.5), and one connector glued to the whole of each, straight from (3.25, 6.5) to
/// (9.25, 6.5) → (session, A, B, the connector).
fn wide_drawing() -> (Session, u32, u32, u32) {
    let (mut s, a, b, x) = pair(true, 10.25);
    run(&mut s, "page.size", json!({ "width": 12.0, "height": 12.0 }));
    assert_leg(&s, x, (3.25, 6.5), (9.25, 6.5));
    (s, a, b, x)
}

/// [`wide_drawing`] with the connector drawn from B to A instead → (session, A, B, the connector).
fn wide_drawing_back() -> (Session, u32, u32, u32) {
    let (mut s, a, b, x) = wide_drawing();
    run(&mut s, "shape.delete", json!({ "ids": [x] }));
    let back = id_of(&run(&mut s, "connector.add", json!({ "from": { "id": b }, "to": { "id": a } })));
    assert_leg(&s, back, (9.25, 6.5), (3.25, 6.5));
    (s, a, b, back)
}

/// The place of the middle of shape `id` (its pin, for the Rectangle).
fn pin(s: &Session, id: u32) -> (f64, f64) {
    (number(s, id, "PinX"), number(s, id, "PinY"))
}

/// Whether connector `id` runs from `begin` to `end` (page inches).
fn runs(s: &Session, id: u32, begin: (f64, f64), end: (f64, f64)) -> bool {
    let ends = [(number(s, id, "BeginX"), number(s, id, "BeginY")), (number(s, id, "EndX"), number(s, id, "EndY"))];
    let near = |p: (f64, f64), q: (f64, f64)| (p.0 - q.0).hypot(p.1 - q.1) < 1.0e-6;
    near(ends[0], begin) && near(ends[1], end)
}

/// Whether the middle of shape `id` is at `want`, to a millionth of an inch.
fn stands_at(s: &Session, id: u32, want: (f64, f64)) -> bool {
    let at = pin(s, id);
    (at.0 - want.0).abs() < 1.0e-6 && (at.1 - want.1).abs() < 1.0e-6
}

/// The gesture of and the tests after it: C dropped with its middle at `at`, or dropped at the same x and `from` and moved to `at` → (C, the answer, the document and the undo
/// steps before the gesture that split).
fn gesture(s: &mut Session, at: (f64, f64), from: Option<f64>) -> (u32, Value, diacraft_doc::Document, usize) {
    let Some(from) = from else {
        let (before, steps) = (doc(s).clone(), undo_steps(s));
        let answer = run(s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": at.0, "y": at.1 }));
        return (id_of(&answer), answer, before, steps);
    };
    let c = id_of(&run(s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": at.0, "y": from })));
    let (before, steps) = (doc(s).clone(), undo_steps(s));
    let answer = run(s, "shape.move", json!({ "ids": [c], "dx": 0.0, "dy": at.1 - from }));
    (c, answer, before, steps)
}

/// A split puts C's middle on the line, and keeps C where it was let go along it unless it is let go nearer A than its own length, then 0.375 in from A. Dropped or dragged
/// onto the line, in the one undo step the gesture is.
#[test]
fn v12_a_split_puts_the_shape_on_the_line_and_clear_of_the_first_shape_when_it_stands_near_it() {
    // Every case is tried before any is reported, so a failure names them all.
    let mut wrong = Vec::new();
    for (from, step) in [(None, "Drop On Page"), (Some(3.0), "Move Object")] {
        for (dropped, wanted) in V12 {
            let words = format!("C let go at {dropped:?} (moved from {from:?})");
            let (mut s, a, b, x) = wide_drawing();
            let (c, answer, before, steps) = gesture(&mut s, dropped, from);
            if answer["split"]["cut"] != x {
                wrong.push(format!("{words}: no split: {answer}"));
                continue;
            }
            let second = added(&answer);
            if !stands_at(&s, c, wanted) {
                wrong.push(format!("{words}: C stands at {:?}, not {wanted:?}", pin(&s, c)));
            }
            if !runs(&s, x, (3.25, 6.5), (wanted.0 - 0.75, 6.5)) || !runs(&s, second, (wanted.0 + 0.75, 6.5), (9.25, 6.5)) {
                wrong.push(format!("{words}: the parts do not run from A to C's left side and from C's right side to B"));
            }
            if (ends(&s, x), ends(&s, second)) != ((Some(a), Some(c)), (Some(c), Some(b))) {
                wrong.push(format!("{words}: the parts are not glued A to C and C to B"));
            }
            let label = s.history().and_then(|h| h.next_undo_label()).map(str::to_owned);
            if undo_steps(&s) != steps + 1 || label.as_deref() != Some(step) {
                wrong.push(format!("{words}: not one undo step named {step}: {label:?}, {} steps for {steps}", undo_steps(&s)));
            }
            run(&mut s, "edit.undo", json!({}));
            if doc(&s).pages != before.pages || joined(&s) != vec![(a, b, x)] {
                wrong.push(format!("{words}: one Undo does not give back A, B and the one connector"));
            }
        }
    }
    assert!(wrong.is_empty(), "C is put on the line:\n{}", wrong.join("\n"));
}

/// Item 2: the gap at the release against C's own length (1.5 in): a gap under it is made 0.375 in, a gap of it or over it is kept. The readings put the bound
/// between 1.25 and 2.24 in. A's right side is at 3.25 and C's left side at its middle less 0.75.
#[test]
fn a_shape_is_moved_only_when_its_gap_to_the_first_shape_is_less_than_its_own_length() {
    let mut wrong = Vec::new();
    for (middle, kept) in [(4.107, false), (4.3, false), (5.25, false), (5.49, false), (5.5, true), (5.75, true), (6.2398, true)] {
        let (mut s, ..) = wide_drawing();
        let (c, answer, ..) = gesture(&mut s, (middle, 6.5), None);
        let want = (if kept { middle } else { 4.375 }, 6.5);
        if answer.get("split").is_none() || !stands_at(&s, c, want) {
            wrong.push(format!("C let go at {middle} (a gap of {}) stands at {:?}, not {want:?}: {answer}", middle - 4.0, pin(&s, c)));
        }
    }
    assert!(wrong.is_empty(), "the gap is kept from 1.5 in:\n{}", wrong.join("\n"));
}

/// The first shape is the one the connector begins at, not the nearer: a connector drawn from B to A measures from B, and a shape let go near A (the far end) stays there.
#[test]
fn the_gap_is_measured_from_the_shape_the_connector_begins_at() {
    // Let go 1.0 in from B (its right side at 8.25, B's left side at 9.25): it is put 0.375 in from B, its middle at 8.125.
    let (mut s, _, _, back) = wide_drawing_back();
    let (c, answer, ..) = gesture(&mut s, (7.5, 6.49), None);
    assert_eq!(answer["split"]["cut"], back, "{answer}");
    assert!(stands_at(&s, c, (8.125, 6.5)), "{:?}", pin(&s, c));
    // Let go 0.107 in from A, the far end: it stays there, on the line.
    let (mut s, _, _, back) = wide_drawing_back();
    let (c, answer, ..) = gesture(&mut s, (4.107, 6.49), None);
    assert_eq!(answer["split"]["cut"], back, "{answer}");
    assert!(stands_at(&s, c, (4.107, 6.5)), "{:?}", pin(&s, c));
}

/// The gap is the page's `AvenueSizeX`, not 0.375 in when the page holds another.
#[test]
fn the_gap_is_the_pages_avenue_size() {
    let (mut s, ..) = wide_drawing();
    run(&mut s, "page.spacing", json!({ "horizontal": 0.5 }));
    let (c, answer, ..) = gesture(&mut s, (4.107, 6.49), None);
    assert!(answer.get("split").is_some(), "{answer}");
    // A's right side at 3.25, a gap of 0.5, C's middle 0.75 further.
    assert!(stands_at(&s, c, (4.5, 6.5)), "{:?}", pin(&s, c));
}

/// Item 3: a lock on an axis keeps C there.
#[test]
fn a_shape_locked_against_a_move_is_not_moved_on_that_axis() {
    // LockMoveX: C goes onto the line, 1.25 in from A, and stays at its x.
    let (mut s, ..) = wide_drawing();
    let c = id_of(&run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": 5.25, "y": 3.0 })));
    run(&mut s, "sheet.set_cell", json!({ "id": c, "page": 1, "cell": "LockMoveX", "formula": "1" }));
    let answer = run(&mut s, "shape.move", json!({ "ids": [c], "dx": 0.0, "dy": 3.49 }));
    assert!(answer.get("split").is_some(), "{answer}");
    assert!(stands_at(&s, c, (5.25, 6.5)), "{:?}", pin(&s, c));
    // LockMoveY: C goes clear of A and stays at its y. Splitting is off while C is dropped, so that the drop splits nothing.
    let (mut s, ..) = wide_drawing();
    run(&mut s, "page.set_routing", json!({ "split": false }));
    let c = id_of(&run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": 5.25, "y": 6.49 })));
    run(&mut s, "sheet.set_cell", json!({ "id": c, "page": 1, "cell": "LockMoveY", "formula": "1" }));
    run(&mut s, "page.set_routing", json!({ "split": true }));
    let answer = run(&mut s, "shape.move", json!({ "ids": [c], "dx": 0.001, "dy": 0.0 }));
    assert!(answer.get("split").is_some(), "{answer}");
    assert!(stands_at(&s, c, (4.375, 6.49)), "{:?}", pin(&s, c));
}

/// The drawing turned upright: boxes A above B, 2 by 1 in at (6, 10) and (6, 2), and one connector glued to the whole of each, straight down from (6, 9.5) to (6, 2.5).
fn upright_drawing() -> (Session, u32) {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": "us" }));
    run(&mut s, "page.size", json!({ "width": 12.0, "height": 12.0 }));
    let [a, b] = [10.0, 2.0].map(|y| {
        let id = id_of(&run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": 6.0, "y": y })));
        run(&mut s, "sheet.set_cell", json!({ "id": id, "page": 1, "cell": "Width", "formula": "2 in" }));
        for row in 1..=5 {
            run(&mut s, "sheet.delete_row", json!({ "id": id, "page": 1, "section": "Connection", "row": row }));
        }
        id
    });
    let x = id_of(&run(&mut s, "connector.add", json!({ "from": { "id": a }, "to": { "id": b } })));
    assert!(runs(&s, x, (6.0, 9.5), (6.0, 2.5)), "the connector runs down from A's bottom to B's top");
    (s, x)
}

/// Item 2: an upright connector puts C's middle on its x and gives the gap along y, the page's `AvenueSizeY`, from the shape it begins at (A, above).
#[test]
fn an_upright_connector_puts_the_shape_on_its_x_and_the_gap_below_the_shape_above() {
    // C is 1 in tall: let go 0.2 in under A (its top at 9.3, A's bottom at 9.5) and 0.1 in off the line, it is put 0.375 in under A and on the line.
    let (mut s, x) = upright_drawing();
    let (c, answer, ..) = gesture(&mut s, (6.1, 8.8), None);
    assert_eq!(answer["split"]["cut"], x, "{answer}");
    assert!(stands_at(&s, c, (6.0, 8.625)), "{:?}", pin(&s, c));
    // Let go 4 in under A, it stays at its y.
    let (mut s, x) = upright_drawing();
    let (c, answer, ..) = gesture(&mut s, (5.9, 5.0), None);
    assert_eq!(answer["split"]["cut"], x, "{answer}");
    assert!(stands_at(&s, c, (6.0, 5.0)), "{:?}", pin(&s, c));
}

/// Item 3: a move that would carry C up to the far shape's box is not made. B stands 1.75 in from A, C is 1.5 in long: put 0.375 in from A, its far side would stand
/// 0.125 in inside B's box.
#[test]
fn a_move_that_would_carry_the_shape_to_the_far_shape_is_not_made() {
    let (mut s, _, _, x) = pair(true, 6.0);
    assert_leg(&s, x, (3.25, 6.5), (5.0, 6.5));
    let (c, answer, ..) = gesture(&mut s, (4.1, 6.49), None);
    assert_eq!(answer["split"]["cut"], x, "{answer}");
    // It goes onto the line and no further: its place along the line is where it was let go.
    assert!(stands_at(&s, c, (4.1, 6.5)), "{:?}", pin(&s, c));
}

/// A connector whose begin is glued to nothing has no first shape to measure from: C goes onto the line and stays where it was let go along it.
#[test]
fn a_connector_that_begins_at_no_shape_leaves_the_shape_where_it_was_let_go_along_the_line() {
    let (mut s, ..) = wide_drawing();
    let loose = id_of(&run(&mut s, "connector.add", json!({ "from": { "x": 3.25, "y": 9.5 }, "to": { "x": 9.25, "y": 9.5 } })));
    let (c, answer, ..) = gesture(&mut s, (4.5, 9.45), None);
    assert_eq!(answer["split"]["cut"], loose, "{answer}");
    assert!(stands_at(&s, c, (4.5, 9.5)), "{:?}", pin(&s, c));
}

/// A line with bends is not read: C let go on a leg of a path with bends stays where it was let go, off the leg or not.
#[test]
fn a_path_with_bends_leaves_the_shape_where_it_was_let_go() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": "us" }));
    let x = id_of(&run(&mut s, "connector.add", json!({ "from": { "x": 1.0, "y": 2.0 }, "to": { "x": 7.0, "y": 2.0 } })));
    polyline_route(&mut s, x, (1.0, 2.0), &[(1.0, 6.0), (7.0, 6.0)], (7.0, 2.0));
    let (c, answer, ..) = gesture(&mut s, (4.0, 6.1), None);
    assert_eq!(answer["split"]["cut"], x, "the top of the path: {answer}");
    assert!(stands_at(&s, c, (4.0, 6.1)), "C stays: {:?}", pin(&s, c));
}
