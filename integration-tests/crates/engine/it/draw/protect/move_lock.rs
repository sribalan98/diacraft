//! A move a person asks for does
//! not move a shape on an axis its `LockMoveX` or `LockMoveY` holds, and the answer says so in words. The routes: `shape.move` (a drag, an arrow key, a program),
//! `shape.place` (the X and Y of Size & Position) and `shape.align`. A group carries a locked member, and glue and layout still move a locked shape. What a container carries is `container/container_moves.rs`'s.

use diacraft_doc::{CellAddr, CellEdit, Owner, SheetRef, Value as Cell, WriteOrigin};
use diacraft_engine::draw::move_lock::drag_holds;
use diacraft_engine::draw::protect::SizeLocks;
use diacraft_engine::draw::shape_corners;
use diacraft_engine::snap::{Axis, SnapMark, Target};
use diacraft_engine::{EngineError, Session};
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder};
use serde_json::{Value, json};

use crate::draw::protect::protect::line;
use crate::draw::shapes::edit::{doc, drop_shape, num};
use crate::support::native_common::Dir;
use crate::{blank_session, run, snapshot};

const TOL: f64 = 1.0e-9;

/// A master shape that holds `LockMoveY` 1, and an instance of it that holds none of its own.
const MASTER: &str = concat!(
    r#"<Shape ID="5" Type="Shape"><Cell N="PinX" V="0.5"/><Cell N="PinY" V="0.25"/><Cell N="Width" V="1"/><Cell N="Height" V="0.5"/>"#,
    r#"<Cell N="LocPinX" V="0.5" F="Width*0.5"/><Cell N="LocPinY" V="0.25" F="Height*0.5"/><Cell N="LockMoveY" V="1"/></Shape>"#,
);

/// Shape 1 holds `LockMoveX` 1, shape 2 inherits `LockMoveY` from its master, shape 3 holds `LockMoveX` as a formula of its width (on at 3 inches), shape 4 is free.
const SHAPES: &str = concat!(
    r#"<Shape ID="1" Type="Shape"><Cell N="PinX" V="1"/><Cell N="PinY" V="1"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/><Cell N="LockMoveX" V="1"/></Shape>"#,
    r#"<Shape ID="2" Master="2" Type="Shape"><Cell N="PinX" V="3"/><Cell N="PinY" V="1"/></Shape>"#,
    r#"<Shape ID="3" Type="Shape"><Cell N="PinX" V="5"/><Cell N="PinY" V="1"/><Cell N="Width" V="3"/><Cell N="Height" V="1"/>"#,
    r#"<Cell N="LockMoveX" V="4" F="IF(Width&gt;2.37,4,0)"/></Shape>"#,
    r#"<Shape ID="4" Type="Shape"><Cell N="PinX" V="7"/><Cell N="PinY" V="1"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/></Shape>"#,
);

fn steps(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

/// The pin of the top-level shape `id` of page 1.
fn pin(s: &Session, id: u32) -> (f64, f64) {
    (num(doc(s), id, "PinX"), num(doc(s), id, "PinY"))
}

fn near(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() < TOL && (a.1 - b.1).abs() < TOL
}

/// The middle of the box of shape `id` (at any depth) on page 1.
pub(crate) fn middle(s: &Session, id: u32) -> (f64, f64) {
    let c = shape_corners(doc(s), 1, id).unwrap_or_else(|| panic!("no shape {id}"));
    (c.iter().map(|p| p.0).sum::<f64>() / 4.0, c.iter().map(|p| p.1).sum::<f64>() / 4.0)
}

fn set(s: &mut Session, id: u32, cell: &str, formula: &str) {
    run(s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": cell, "formula": formula}));
}

/// Gives shape `id` of page 1 (at any depth) the lock cell `cell` holding `formula`. A shape of a new drawing holds no `Protection` cell, and no batch of the catalogue lists
/// one, so `sheet.set_cell` cannot make it (a file's shape and a master's hold them): the cell is made here holding 0, as a file holds it, and `sheet.set_cell` then writes
/// the formula as the ShapeSheet window does.
pub(crate) fn lock(s: &mut Session, id: u32, cell: &str, formula: &str) {
    s.edit("test: a lock cell", |d| {
        let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap());
        d.write_cell(&sheet, &CellAddr::direct(cell), CellEdit::Value(Cell::from_text("0")), WriteOrigin::Drawing)
            .map(|_| ())
            .map_err(|e| EngineError::Internal { cmd: "test".into(), msg: e.to_string() })
    })
    .unwrap();
    set(s, id, cell, formula);
}

fn says(answer: &Value) -> String {
    answer["says"].as_str().unwrap_or_else(|| panic!("the answer says nothing: {answer}")).to_owned()
}

fn locked(answer: &Value) -> Vec<u64> {
    answer["locked"].as_array().map(|l| l.iter().filter_map(Value::as_u64).collect()).unwrap_or_default()
}

fn moved(s: &mut Session, ids: &[u32], d: (f64, f64)) -> Value {
    run(s, "shape.move", json!({"ids": ids, "dx": d.0, "dy": d.1, "page": 1}))
}

/// A move the locks hold to nothing: it fails in the lock's words, changes nothing and is no undo step. → the words.
fn refused_move(s: &mut Session, ids: &[u32], d: (f64, f64)) -> String {
    let was = snapshot(s);
    let words = s.execute("shape.move", &json!({"ids": ids, "dx": d.0, "dy": d.1, "page": 1})).expect_err("the move was refused").to_string();
    let now = snapshot(s);
    assert_eq!((now.undo_steps, now.revision), (was.undo_steps, was.revision), "no undo step, no revision");
    assert_eq!(now.document, was.document, "nothing changed");
    words
}

/// A shape at (2, 3) with `LockMoveX` 1 dragged to (5, 4) comes to (2, 4), and the answer names it and the axis.
#[test]
fn a_shape_locked_left_and_right_moves_only_up_and_down_and_the_answer_says_so() {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 2.0, 3.0);
    lock(&mut s, id, "LockMoveX", "1");
    let before = steps(&s);
    let answer = moved(&mut s, &[id], (3.0, 1.0));
    assert!(near(pin(&s, id), (2.0, 4.0)), "{:?}", pin(&s, id));
    assert_eq!(answer["moved"], 1, "{answer}");
    assert_eq!(locked(&answer), [u64::from(id)], "{answer}");
    let words = says(&answer);
    assert!(words.contains("is locked against moving left and right") && words.contains("up or down only"), "{words}");
    assert_eq!(steps(&s), before + 1, "one undo step");
}

/// With `LockMoveY` the same drag comes to (5, 3); with `LockMoveX` as well the shape stays at (2, 3), the move is no undo step and changes nothing,
/// and the answer says why.
#[test]
fn a_shape_locked_up_and_down_moves_only_sideways_and_with_both_locks_the_move_is_no_edit() {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 2.0, 3.0);
    lock(&mut s, id, "LockMoveY", "1");
    let answer = moved(&mut s, &[id], (3.0, 1.0));
    assert!(near(pin(&s, id), (5.0, 3.0)), "{:?}", pin(&s, id));
    assert!(says(&answer).contains("is locked against moving up and down"), "{answer}");
    lock(&mut s, id, "LockMoveX", "1");
    let words = refused_move(&mut s, &[id], (-3.0, 1.0));
    assert!(words.contains("is locked against moving") && words.contains("left where it was"), "{words}");
}

/// Of two shapes moved together, the free one moves and the locked one stays and is listed.
#[test]
fn a_move_of_two_shapes_moves_the_free_one_and_lists_the_locked_one() {
    let mut s = blank_session();
    let free = drop_shape(&mut s, "rectangle", 2.0, 3.0);
    let held = drop_shape(&mut s, "ellipse", 5.0, 3.0);
    lock(&mut s, held, "LockMoveX", "1");
    lock(&mut s, held, "LockMoveY", "1");
    let answer = moved(&mut s, &[free, held], (1.0, 0.5));
    assert!(near(pin(&s, free), (3.0, 3.5)), "{:?}", pin(&s, free));
    assert!(near(pin(&s, held), (5.0, 3.0)), "{:?}", pin(&s, held));
    assert_eq!((answer["moved"].as_u64(), locked(&answer)), (Some(1), vec![u64::from(held)]), "{answer}");
}

/// A lock is the value of its formula, any number but 0 being on: `IF(Width>2.37 in,4,0)` holds a shape 3 inches wide and frees one 2 inches wide.
#[test]
fn a_lock_given_by_a_formula_holds_by_its_value() {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 2.0, 3.0);
    set(&mut s, id, "Width", "3 in");
    lock(&mut s, id, "LockMoveY", "IF(Width>2.37 in,4,0)");
    moved(&mut s, &[id], (1.0, 1.0));
    assert!(near(pin(&s, id), (3.0, 3.0)), "3 in wide: locked up and down, {:?}", pin(&s, id));
    set(&mut s, id, "Width", "2 in");
    moved(&mut s, &[id], (1.0, 1.0));
    assert!(near(pin(&s, id), (4.0, 4.0)), "2 in wide: free, {:?}", pin(&s, id));
}

/// An arrow key is `shape.move` with `snap.nudge`: a press along a locked axis moves nothing and is no undo step; a press along the free axis moves the shape.
#[test]
fn an_arrow_key_along_a_locked_axis_does_nothing_and_along_the_free_axis_moves() {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 2.0, 3.0);
    lock(&mut s, id, "LockMoveX", "1");
    let (before, was) = (steps(&s), pin(&s, id));
    let press = |s: &mut Session, dx: f64, dy: f64| {
        s.execute("shape.move", &json!({"ids": [id], "dx": dx, "dy": dy, "page": 1, "snap": {"nudge": {"tick": 0.25}}}))
    };
    let words = press(&mut s, 1.0, 0.0).expect_err("a press along the locked axis is refused").to_string();
    assert_eq!((steps(&s), pin(&s, id)), (before, was), "a press to the right: {words}");
    assert!(words.contains("locked against moving left and right"), "{words}");
    press(&mut s, 0.0, 1.0).unwrap();
    let now = pin(&s, id);
    assert!((now.0 - was.0).abs() < TOL && now.1 > was.1 + 0.01, "a press up moves it up: {now:?}, was {was:?}");
    assert_eq!(steps(&s), before + 1);
}

/// Size & Position's X and Y (`shape.place`): X on a shape locked left and right leaves it and says so, with no undo step; Y moves it; both at once move it on Y only.
#[test]
fn size_and_position_x_leaves_a_shape_locked_left_and_right_and_y_moves_it() {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 2.0, 3.0);
    lock(&mut s, id, "LockMoveX", "1");
    let before = steps(&s);
    let words = s.execute("shape.place", &json!({"ids": [id], "x": 5.0, "page": 1})).expect_err("X is refused").to_string();
    assert_eq!(steps(&s), before, "{words}");
    assert!(words.contains("is locked against moving left and right"), "{words}");
    assert!(near(pin(&s, id), (2.0, 3.0)));
    run(&mut s, "shape.place", json!({"ids": [id], "y": 6.0, "page": 1}));
    assert!(near(pin(&s, id), (2.0, 6.0)), "{:?}", pin(&s, id));
    let answer = run(&mut s, "shape.place", json!({"ids": [id], "x": 7.0, "y": 1.0, "page": 1}));
    assert!(near(pin(&s, id), (2.0, 1.0)), "{:?}", pin(&s, id));
    assert_eq!(locked(&answer), [u64::from(id)], "{answer}");
}

/// A group carries its locked member: the member's own move is held, the group's move takes it along (`observed`).
#[test]
fn a_group_carries_its_locked_member_and_a_move_of_the_member_alone_is_no_edit() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 2.0, 3.0);
    let b = drop_shape(&mut s, "ellipse", 4.0, 3.0);
    let group = u32::try_from(run(&mut s, "shape.group", json!({"ids": [a, b]}))["id"].as_u64().unwrap()).unwrap();
    lock(&mut s, b, "LockMoveX", "1");
    lock(&mut s, b, "LockMoveY", "1");
    let (before, was) = (steps(&s), middle(&s, b));
    let words = refused_move(&mut s, &[b], (0.5, 0.25));
    assert_eq!((steps(&s), middle(&s, b)), (before, was), "the member alone stays: {words}");
    moved(&mut s, &[group], (1.0, -0.5));
    let now = middle(&s, b);
    assert!(near(now, (was.0 + 1.0, was.1 - 0.5)), "the group took its member along: {now:?}, was {was:?}");
}

/// `shape.align` is a move a person asks for: a shape locked left and right is not aligned left, and is aligned to the top.
#[test]
fn align_leaves_a_shape_on_the_axis_it_is_locked_on() {
    let mut s = blank_session();
    let first = drop_shape(&mut s, "rectangle", 2.0, 3.0);
    let other = drop_shape(&mut s, "rectangle", 5.0, 5.0);
    lock(&mut s, other, "LockMoveX", "1");
    let before = steps(&s);
    let words = s.execute("shape.align", &json!({"ids": [first, other], "how": "left", "page": 1})).expect_err("left is refused").to_string();
    assert_eq!(steps(&s), before, "{words}");
    assert!(words.contains("is locked against moving left and right"), "{words}");
    run(&mut s, "shape.align", json!({"ids": [first, other], "how": "top", "page": 1}));
    assert!(near(pin(&s, other), (5.0, 3.0)), "{:?}", pin(&s, other));
}

/// Glue is not a person's move: a connector locked both ways still follows the shape its end is glued to.
#[test]
fn a_locked_connector_glued_to_a_shape_follows_it() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 2.0, 3.0);
    let b = drop_shape(&mut s, "rectangle", 6.0, 3.0);
    let line = u32::try_from(run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}}))["id"].as_u64().unwrap()).unwrap();
    lock(&mut s, line, "LockMoveX", "1");
    lock(&mut s, line, "LockMoveY", "1");
    let was = (num(doc(&s), line, "EndX"), num(doc(&s), line, "EndY"));
    moved(&mut s, &[b], (0.0, 2.0));
    let now = (num(doc(&s), line, "EndX"), num(doc(&s), line, "EndY"));
    assert!(now.1 > was.1 + 1.0, "the glued end followed its shape up: {now:?}, was {was:?}");
}

/// Layout is not a person's move: the org chart's layout places a position whose group is locked both ways.
#[test]
fn the_org_chart_layout_places_a_locked_position() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    let drop_at = |s: &mut Session, master: &str, at: (f64, f64)| {
        u32::try_from(run(s, "shape.drop", json!({"master": master, "page": 1, "x": at.0, "y": at.1}))["id"].as_u64().unwrap()).unwrap()
    };
    let boss = drop_at(&mut s, "orgchart.executive", (4.25, 9.5));
    let under = middle(&s, boss);
    let report = drop_at(&mut s, "orgchart.manager", under);
    lock(&mut s, report, "LockMoveX", "1");
    lock(&mut s, report, "LockMoveY", "1");
    let was = middle(&s, report);
    run(&mut s, "orgchart.layout", json!({"layout": "left_to_right"}));
    let now = middle(&s, report);
    assert!((now.0 - was.0).abs() > 0.1 || (now.1 - was.1).abs() > 0.1, "the layout moved the locked position: {now:?}, was {was:?}");
}

/// A VSDX file of our own whose shapes hold move locks (a local value, one from the master, one by formula): opened, each is held on its locked axis.
#[test]
fn a_vsdx_file_whose_shapes_hold_move_locks_opens_with_them_honoured() {
    let bytes = VsdxBuilder::new().master(MasterSpec::new(2, "Box").shapes(MASTER)).page(PageSpec::new(1, "P").shapes(SHAPES)).build();
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": dir.write("locks.vsdx", &bytes)}));
    let answer = moved(&mut s, &[1, 2, 3, 4], (1.0, 2.0));
    assert!(near(pin(&s, 1), (1.0, 3.0)), "LockMoveX held: {:?}", pin(&s, 1));
    assert!(near(pin(&s, 2), (4.0, 1.0)), "LockMoveY from the master held: {:?}", pin(&s, 2));
    assert!(near(pin(&s, 3), (5.0, 3.0)), "LockMoveX by formula held: {:?}", pin(&s, 3));
    assert!(near(pin(&s, 4), (8.0, 3.0)), "the free shape moved: {:?}", pin(&s, 4));
    assert_eq!(locked(&answer), [1, 2, 3], "{answer}");
    // The formula is worked out again: 2 inches wide, shape 3 is free.
    set(&mut s, 3, "Width", "2 in");
    moved(&mut s, &[3], (1.0, 0.0));
    assert!(near(pin(&s, 3), (6.0, 3.0)), "{:?}", pin(&s, 3));
}

// ---- What the window reads to show a drag where the release puts it ---------------------------------------------------------------------------------

/// A drag's holds say where each shape goes, as the move then does it: a free shape the whole distance, a locked one along its free axis, one locked both ways nowhere; and a
/// member of a turned group by its lock in the group's own frame.
#[test]
fn the_holds_of_a_drag_give_each_shape_the_distance_the_move_gives_it() {
    let mut s = blank_session();
    let free = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    let sideways = drop_shape(&mut s, "rectangle", 4.0, 2.0);
    let held = drop_shape(&mut s, "rectangle", 6.0, 2.0);
    lock(&mut s, sideways, "LockMoveY", "1");
    lock(&mut s, held, "LockMoveX", "1");
    lock(&mut s, held, "LockMoveY", "1");
    let a = drop_shape(&mut s, "rectangle", 2.0, 6.0);
    let b = drop_shape(&mut s, "rectangle", 4.0, 6.0);
    let made = run(&mut s, "shape.group", json!({"ids": [a, b], "page": 1}));
    let group = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    run(&mut s, "shape.rotate", json!({"ids": [group], "angle": 30.0, "page": 1}));
    lock(&mut s, a, "LockMoveX", "1");
    let ids = [free, sideways, held, a];
    // Well off the turned group's own x, so that something of the distance is left when its x is held.
    let delta = (0.4, 0.7);
    let holds = drag_holds(doc(&s), 1, &ids).unwrap();
    let was: Vec<(f64, f64)> = ids.iter().map(|id| middle(&s, *id)).collect();
    moved(&mut s, &ids, delta);
    for (id, was) in ids.iter().zip(was) {
        let now = middle(&s, *id);
        let gone = holds.gone(*id, delta);
        assert!(
            (now.0 - was.0 - gone.0).abs() < 1.0e-6 && (now.1 - was.1 - gone.1).abs() < 1.0e-6,
            "shape {id}: said {gone:?}, went from {was:?} to {now:?}"
        );
    }
    assert_eq!(holds.gone(free, delta), delta);
    assert_eq!(holds.gone(sideways, delta), (0.4, 0.0));
    assert_eq!(holds.gone(held, delta), (0.0, 0.0));
    let turned = holds.gone(a, delta);
    assert!(turned.0.abs() > 0.05 && turned.1.abs() > 0.05, "the member's lock is along the turned group's x: {turned:?}");
}

/// The marks a snap gives are drawn only where a ghost bears them out: not a line or a gap of an axis every shape holds, and none when no shape moves.
#[test]
fn the_marks_of_an_axis_no_ghost_moves_on_are_not_drawn() {
    let line = |axis| SnapMark::Line {
        axis,
        normal: None,
        at: 1.0,
        from: (0.0, 0.0),
        to: (1.0, 0.0),
        targets: Vec::new(),
        shape: None,
        count: 1,
        hit: true,
    };
    let place = SnapMark::Place { at: (1.0, 1.0), target: Target::Grid, shape: None, point: None, hit: true };
    let marks = vec![line(Axis::X), line(Axis::Y), place.clone()];
    let mut s = blank_session();
    let free = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    let upright = drop_shape(&mut s, "rectangle", 4.0, 2.0);
    let held = drop_shape(&mut s, "rectangle", 6.0, 2.0);
    lock(&mut s, upright, "LockMoveX", "1");
    lock(&mut s, held, "LockMoveX", "1");
    lock(&mut s, held, "LockMoveY", "1");
    let drawn = |ids: &[u32]| drag_holds(doc(&s), 1, ids).unwrap().marks(marks.clone());
    assert_eq!(drawn(&[free, upright]), marks, "one shape goes along x: every mark");
    assert_eq!(drawn(&[upright, held]), [line(Axis::Y), place.clone()], "none goes along x");
    assert_eq!(drawn(&[held]), [], "none goes");
    assert_eq!(drawn(&[]), marks);
}

/// Which sizing handles the size locks leave nothing to change by: a side along a locked axis, a corner with both axes locked, and all of them where the size is
/// kept whole (both size locks, or either with `LockAspect`).
#[test]
fn a_size_lock_bars_the_handles_it_leaves_nothing_to_change_by() {
    let locks = |width, height, aspect| SizeLocks { width, height, aspect };
    let barred = |l: SizeLocks| [(true, false), (false, true), (true, true)].map(|(x, y)| l.bars_handle(x, y));
    // [side that moves the width, side that moves the height, corner]
    assert_eq!(barred(locks(false, false, false)), [false, false, false]);
    assert_eq!(barred(locks(true, false, false)), [true, false, false]);
    assert_eq!(barred(locks(false, true, false)), [false, true, false]);
    assert_eq!(barred(locks(true, true, false)), [true, true, true]);
    assert_eq!(barred(locks(false, false, true)), [false, false, false]);
    assert_eq!(barred(locks(true, false, true)), [true, true, true]);
    assert_eq!(barred(locks(false, true, true)), [true, true, true]);
}

/// `DragHolds::locked` lists the shapes a lock holds in this drag, each with how far it goes, by their `ID`s: a shape with a lock on an axis the drag does not go
/// along is not held by it, and a copy-drag holds none.
#[test]
fn the_shapes_a_lock_holds_in_a_drag_are_listed_with_how_far_they_go() {
    let mut s = blank_session();
    let free = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    let upright = drop_shape(&mut s, "rectangle", 4.0, 2.0);
    let held = drop_shape(&mut s, "rectangle", 6.0, 2.0);
    lock(&mut s, upright, "LockMoveX", "1");
    lock(&mut s, held, "LockMoveX", "1");
    lock(&mut s, held, "LockMoveY", "1");
    let holds = drag_holds(doc(&s), 1, &[free, upright, held]).unwrap();
    assert_eq!(holds.locked((0.4, 0.7)), [(upright, (0.0, 0.7)), (held, (0.0, 0.0))]);
    // Along y alone the lock on x holds nothing of `upright`, and the shape locked both ways is still held.
    assert_eq!(holds.locked((0.0, 0.7)), [(held, (0.0, 0.0))]);
    assert_eq!(holds.locked((0.0, 0.0)), []);
    assert_eq!(drag_holds(doc(&s), 1, &[free]).unwrap().locked((0.4, 0.7)), []);
}

/// A line whose `LockWidth` is set "keeps its length and its direction". On a one-dimensional shape the lock "also stops the shape turning, which `LockRotate` does not".
#[test]
fn a_line_locked_in_width_is_not_turned_and_not_flipped() {
    for (command, key, value) in [("shape.rotate", "by", json!(30.0)), ("shape.flip", "axis", json!("horizontal"))] {
        let mut s = blank_session();
        let id = line(&mut s, (1.0, 1.0), (4.0, 2.0));
        lock(&mut s, id, "LockWidth", "1");
        let answer = s.execute(command, &json!({"ids": [id], key: value}));
        let ends = [("BeginX", "BeginY"), ("EndX", "EndY")].map(|(x, y)| (num(doc(&s), id, x), num(doc(&s), id, y)));
        assert!(near(ends[0], (1.0, 1.0)) && near(ends[1], (4.0, 2.0)), "{command} moved the ends to {ends:?}: {answer:?}");
    }
}

/// A turn and a flip pass over a line an end lock or `LockWidth` holds as they pass over one with `LockRotate`, name it by its own lock, and act on the rest.
#[test]
fn a_turn_and_a_flip_pass_over_a_held_line_and_act_on_the_rest() {
    for (cell, why) in [("LockBegin", "moving its begin point"), ("LockEnd", "moving its end point"), ("LockWidth", "changes to its width")] {
        for (command, key, value, done) in [("shape.rotate", "by", json!(30.0), "turned"), ("shape.flip", "axis", json!("horizontal"), "flipped")] {
            let mut s = blank_session();
            let [held, free] = [1.0, 4.0]
                .map(|y| run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1.0, y], [4.0, y + 1.0]]}))["id"].as_u64().unwrap())
                .map(|id| u32::try_from(id).unwrap());
            lock(&mut s, held, cell, "1");
            let ends = |s: &Session, id: u32| [("BeginX", "BeginY"), ("EndX", "EndY")].map(|(x, y)| (num(doc(s), id, x), num(doc(s), id, y)));
            let (held_before, free_before) = (ends(&s, held), ends(&s, free));
            let answer = run(&mut s, command, json!({"ids": [held, free], key: value}));
            assert_eq!(locked(&answer), [u64::from(held)], "{command} {cell}: {answer}");
            assert!(says(&answer).contains(why) && says(&answer).ends_with(&format!("so it was not {done}")), "{command} {cell}: {answer}");
            assert_eq!(ends(&s, held), held_before, "{command} {cell}");
            assert_ne!(ends(&s, free), free_before, "{command} {cell}: the free line was {done}");
            let was = snapshot(&s);
            let words = s.execute(command, &json!({"ids": [held], key: value})).expect_err("nothing was left to turn").to_string();
            assert!(words.contains(why) && words.contains(done), "{command} {cell}: {words}");
            assert_eq!(snapshot(&s), was, "{command} {cell}: a refusal changes nothing");
        }
    }
}
