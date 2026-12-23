//! **The answer form**: a command a lock refuses whole, so
//! that nothing changed, answers an error in the lock's words and changes nothing; one refused in part, the rest done, answers `Ok` with `locked`; a Cut of shapes `LockDelete`
//! keeps answers `Ok` because it still copies. The locks: the Protection locks, a locked layer and
//! the theme locks.

use diacraft_doc::{CellAddr, CellEdit, CellWrite, Owner, SheetRef, Value as Cell, WriteOrigin};
use diacraft_engine::{EngineError, Session};
use serde_json::{Value, json};

use crate::draw::protect::protect::{lock, set};
use crate::draw::shapes::edit::{doc, drop_shape};
use crate::{blank_session, run, snapshot};

const TAIL: &str = "a lock is cleared in the Protection dialog or the ShapeSheet";

/// Runs `id`, which must be refused: nothing changes and no undo step is made. → the refusal's words.
fn fails(s: &mut Session, id: &str, params: Value) -> String {
    let was = snapshot(s);
    let error = match s.execute(id, &params) {
        Ok(answer) => panic!("{id} {params} answered Ok: {answer}"),
        Err(error) => error,
    };
    assert!(matches!(error, EngineError::Failed { .. } | EngineError::BadParams { .. }), "{id} {params}: {error:?}");
    let now = snapshot(s);
    assert_eq!((now.undo_steps, now.revision), (was.undo_steps, was.revision), "{id}: a refusal makes no undo step");
    assert_eq!(now.document, was.document, "{id}: a refusal changes nothing");
    error.to_string()
}

fn locked(answer: &Value) -> Vec<u64> {
    answer["locked"].as_array().map(|l| l.iter().filter_map(Value::as_u64).collect()).unwrap_or_default()
}

fn box_at(s: &mut Session, x: f64, y: f64) -> u32 {
    let id = drop_shape(s, "rectangle", x, y);
    set(s, id, "Width", "2 in");
    set(s, id, "Height", "1 in");
    id
}

fn move_locked(s: &mut Session, x: f64, y: f64) -> u32 {
    let id = box_at(s, x, y);
    lock(s, id, "LockMoveX", "1");
    lock(s, id, "LockMoveY", "1");
    id
}

fn on_page(s: &Session, id: u32) -> bool {
    doc(s).find_shape(Owner::Page(1), id).is_some()
}

#[test]
fn a_move_a_place_and_an_align_of_only_move_locked_shapes_are_errors() {
    let mut s = blank_session();
    let held = move_locked(&mut s, 5.0, 3.0);
    let free = box_at(&mut s, 2.0, 6.0);
    for (id, params) in [
        ("shape.move", json!({"ids": [held], "dx": 1.0, "dy": 0.5, "page": 1})),
        ("shape.move", json!({"ids": [held], "dx": 1.0, "dy": 0.0, "page": 1, "snap": {"nudge": {"tick": 0.25}}})),
        ("shape.place", json!({"ids": [held], "x": 8.0, "page": 1})),
        // The first shape is the reference and does not move: the locked one alone is left to move.
        ("shape.align", json!({"ids": [free, held], "how": "left", "page": 1})),
    ] {
        let words = fails(&mut s, id, params);
        assert!(words.contains("is locked against moving") && words.contains("left where it was") && words.contains(TAIL), "{id}: {words}");
    }
}

#[test]
fn a_move_a_place_and_an_align_that_move_a_free_shape_too_answer_ok_and_list_the_locked_one() {
    let mut s = blank_session();
    let held = move_locked(&mut s, 5.0, 3.0);
    let free = box_at(&mut s, 2.0, 6.0);
    let other = box_at(&mut s, 7.0, 8.0);
    for (id, params) in [
        ("shape.move", json!({"ids": [free, held], "dx": 0.5, "dy": 0.0, "page": 1})),
        ("shape.place", json!({"ids": [free, held], "x": 9.0, "page": 1})),
        ("shape.align", json!({"ids": [other, free, held], "how": "left", "page": 1})),
    ] {
        let answer = run(&mut s, id, params);
        assert_eq!((answer["moved"].as_u64(), locked(&answer)), (Some(1), vec![u64::from(held)]), "{id}: {answer}");
        assert!(answer["says"].as_str().is_some_and(|w| w.contains("locked against moving")), "{id}: {answer}");
    }
}

#[test]
fn a_command_that_changes_nothing_and_that_no_lock_passed_over_is_no_refusal() {
    let mut s = blank_session();
    let held = move_locked(&mut s, 5.0, 3.0);
    let free = box_at(&mut s, 2.0, 6.0);
    let twin = box_at(&mut s, 2.0, 8.0);
    // The shape is at the place already, locked or not: nothing to do is no refusal.
    for (ids, x) in [(vec![free], 2.0), (vec![held], 5.0)] {
        let answer = run(&mut s, "shape.place", json!({"ids": ids, "x": x, "page": 1}));
        assert_eq!((answer["moved"].as_u64(), answer.get("locked")), (Some(0), None), "{answer}");
    }
    let answer = run(&mut s, "shape.move", json!({"ids": [held], "dx": 0.0, "dy": 0.0, "page": 1}));
    assert_eq!((answer["moved"].as_u64(), answer.get("locked")), (Some(0), None), "{answer}");
    let answer = run(&mut s, "shape.align", json!({"ids": [free, twin], "how": "left", "page": 1}));
    assert_eq!(answer["moved"].as_u64(), Some(0), "{answer}");
}

#[test]
fn a_delete_of_only_shapes_locked_against_deletion_is_an_error_and_a_cut_of_them_answers_ok() {
    let mut s = blank_session();
    let held = box_at(&mut s, 3.0, 6.0);
    lock(&mut s, held, "LockDelete", "1");
    let words = fails(&mut s, "shape.delete", json!({"ids": [held], "page": 1}));
    assert!(words.contains("is locked against deletion, so it was not deleted") && words.contains(TAIL), "{words}");
    let before = snapshot(&s);
    let answer = run(&mut s, "edit.cut", json!({"ids": [held], "page": 1}));
    assert_eq!((answer["cut"].as_u64(), answer["copied"].as_u64(), locked(&answer)), (Some(0), Some(1), vec![u64::from(held)]), "{answer}");
    assert!(answer["says"].as_str().is_some_and(|w| w.contains("so it was not removed")), "{answer}");
    assert_eq!(s.clipboard().map(diacraft_engine::draw::Clipboard::len), Some(1), "the locked shape is copied");
    assert_eq!((snapshot(&s).undo_steps, snapshot(&s).document), (before.undo_steps, before.document), "nothing goes");
    // A member of a group that keeps its members is refused too, in the group's words.
    let (a, b) = (box_at(&mut s, 6.0, 6.0), box_at(&mut s, 8.0, 6.0));
    let group = u32::try_from(run(&mut s, "shape.group", json!({"ids": [a, b], "page": 1}))["id"].as_u64().unwrap()).unwrap();
    lock(&mut s, group, "LockGroup", "1");
    let words = fails(&mut s, "shape.delete", json!({"ids": [a], "page": 1}));
    assert!(words.contains("which is locked against changes to its members"), "{words}");
    // With a free shape as well the free one goes and the locked one is listed.
    let free = box_at(&mut s, 3.0, 2.0);
    let answer = run(&mut s, "shape.delete", json!({"ids": [held, free], "page": 1}));
    assert_eq!((answer["deleted"].as_u64(), locked(&answer)), (Some(1), vec![u64::from(held)]), "{answer}");
    assert!(on_page(&s, held) && !on_page(&s, free));
}

#[test]
fn a_size_and_a_resize_of_only_size_locked_shapes_are_errors_and_with_a_free_one_answer_ok_with_the_words() {
    let mut s = blank_session();
    let ids = [box_at(&mut s, 3.0, 6.0), box_at(&mut s, 6.0, 6.0)];
    for id in ids {
        lock(&mut s, id, "LockWidth", "1");
        lock(&mut s, id, "LockHeight", "1");
    }
    let words = fails(&mut s, "shape.size", json!({"ids": ids, "width": 3.0, "page": 1}));
    assert!(words.contains("locked"), "{words}");
    let words = fails(&mut s, "shape.resize", json!({"ids": ids, "x": 1.0, "y": 5.0, "width": 9.0, "height": 2.0, "page": 1}));
    assert!(words.contains("locked against sizing"), "{words}");
    let free = box_at(&mut s, 9.0, 3.0);
    let answer = run(&mut s, "shape.size", json!({"ids": [ids[0], free], "width": 3.0, "page": 1}));
    assert_eq!((answer["sized"].as_u64(), locked(&answer)), (Some(1), vec![u64::from(ids[0])]), "{answer}");
    let answer = run(&mut s, "shape.resize", json!({"ids": [ids[0], free], "x": 1.0, "y": 2.0, "width": 12.0, "height": 6.0, "page": 1}));
    assert_eq!((answer["resized"].as_u64(), locked(&answer)), (Some(1), vec![u64::from(ids[0])]), "{answer}");
    let words = answer["says"].as_str().unwrap_or_else(|| panic!("the partial answer says nothing: {answer}"));
    assert!(words.contains("is locked against") && words.contains("so it was not sized"), "{words}");
}

/// A locked shape and a connector whose two ends are glued, resized as one: the locked one is passed over and the connector has no end to move, so nothing changes.
#[test]
fn a_resize_that_changes_nothing_because_a_lock_passed_a_shape_over_is_an_error() {
    let mut s = blank_session();
    let (a, b) = (box_at(&mut s, 2.0, 4.0), box_at(&mut s, 8.0, 4.0));
    let made = run(&mut s, "connector.add", json!({"from": {"id": a, "point": 1}, "to": {"id": b, "point": 3}}));
    let line = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    let held = box_at(&mut s, 5.0, 8.0);
    lock(&mut s, held, "LockWidth", "1");
    lock(&mut s, held, "LockHeight", "1");
    let words = fails(&mut s, "shape.resize", json!({"ids": [held, line], "x": 1.0, "y": 1.0, "width": 9.0, "height": 9.0, "page": 1}));
    assert!(words.contains("is locked against") && words.contains(TAIL), "{words}");
}

/// Rotate, flip, format and ungroup refused whole answer an error already.
#[test]
fn a_turn_a_flip_a_format_and_an_ungroup_refused_whole_are_errors() {
    let mut s = blank_session();
    let a = box_at(&mut s, 3.0, 6.0);
    lock(&mut s, a, "LockRotate", "1");
    lock(&mut s, a, "LockFormat", "1");
    let (b, c) = (box_at(&mut s, 6.0, 6.0), box_at(&mut s, 8.0, 6.0));
    let group = u32::try_from(run(&mut s, "shape.group", json!({"ids": [b, c], "page": 1}))["id"].as_u64().unwrap()).unwrap();
    lock(&mut s, group, "LockGroup", "1");
    fails(&mut s, "shape.rotate", json!({"ids": [a], "by": 45.0, "page": 1}));
    fails(&mut s, "shape.flip", json!({"ids": [a], "axis": "horizontal", "page": 1}));
    fails(&mut s, "shape.format", json!({"ids": [a], "fill": "#ff0000", "page": 1}));
    fails(&mut s, "shape.ungroup", json!({"ids": [group], "page": 1}));
}

// ---------- A locked layer: Replace, the layouts, the themes, a container's fit ----------

fn freeze(s: &mut Session, ids: &[u32]) {
    run(s, "layer.add", json!({"name": "Frozen"}));
    run(s, "layer.assign", json!({"ids": ids, "layers": ["Frozen"]}));
    run(s, "layer.set", json!({"layer": "Frozen", "lock": true}));
}

#[test]
fn replace_all_whose_every_match_is_on_a_locked_layer_is_an_error() {
    let mut s = blank_session();
    let (a, b) = (box_at(&mut s, 3.0, 6.0), box_at(&mut s, 6.0, 6.0));
    for id in [a, b] {
        run(&mut s, "shape.set_text", json!({"id": id, "text": "Alpha", "page": 1}));
    }
    freeze(&mut s, &[a, b]);
    let words = fails(&mut s, "edit.replace", json!({"what": "Alpha", "with": "Omega", "scope": "page", "page": 1}));
    assert!(words.contains("2 matches") && words.contains("on a locked layer") && words.contains("nothing was replaced"), "{words}");
    // One match elsewhere: Ok, and the others counted.
    let c = box_at(&mut s, 3.0, 2.0);
    run(&mut s, "shape.set_text", json!({"id": c, "text": "Alpha", "page": 1}));
    let answer = run(&mut s, "edit.replace", json!({"what": "Alpha", "with": "Omega", "scope": "page", "page": 1}));
    assert_eq!((answer["replaced"].as_u64(), answer["locked"].as_u64()), (Some(1), Some(2)), "{answer}");
    // Nothing found anywhere is no refusal.
    let answer = run(&mut s, "edit.replace", json!({"what": "Nowhere", "with": "x", "scope": "page", "page": 1}));
    assert_eq!((answer["replaced"].as_u64(), answer["locked"].as_u64()), (Some(0), Some(0)), "{answer}");
}

/// Three rectangles in a row joined by two connectors, all of them on the locked layer.
fn frozen_chain(s: &mut Session) -> Vec<u32> {
    let shapes: Vec<u32> = (0..3).map(|n| box_at(s, 1.5 + 2.5 * f64::from(n), 4.0 + 0.5 * f64::from(n))).collect();
    let mut all = shapes.clone();
    for pair in shapes.windows(2) {
        let made = run(s, "connector.add", json!({"from": {"id": pair[0], "point": 1}, "to": {"id": pair[1], "point": 3}}));
        all.push(u32::try_from(made["id"].as_u64().unwrap()).unwrap());
    }
    freeze(s, &all);
    shapes
}

#[test]
fn a_layout_whose_every_shape_is_on_a_locked_layer_is_an_error() {
    let mut s = blank_session();
    frozen_chain(&mut s);
    for (id, params, done) in [
        ("page.relayout", json!({}), "laid out"),
        ("shape.autospace", json!({}), "spaced"),
        ("shape.autoalign", json!({}), "lined up"),
        ("shape.autoalign_space", json!({}), "lined up and spaced"),
        ("shape.move_off_page_breaks", json!({}), "moved"),
    ] {
        let words = fails(&mut s, id, params);
        assert!(words.contains("on a locked layer") && words.contains(&format!("nothing was {done}")), "{id}: {words}");
    }
}

#[test]
fn an_org_chart_layout_whose_every_position_is_on_a_locked_layer_is_an_error() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    let drop_at = |s: &mut Session, master: &str, at: (f64, f64)| {
        u32::try_from(run(s, "shape.drop", json!({"master": master, "page": 1, "x": at.0, "y": at.1}))["id"].as_u64().unwrap()).unwrap()
    };
    let boss = drop_at(&mut s, "orgchart.executive", (4.25, 9.5));
    let other = drop_at(&mut s, "orgchart.manager", (2.0, 4.0));
    // The first layout writes the page's layout cells and moves the positions: after it nothing is left for a second to change.
    run(&mut s, "orgchart.relayout", json!({}));
    freeze(&mut s, &[boss, other]);
    let words = fails(&mut s, "orgchart.relayout", json!({}));
    assert!(words.contains("on a locked layer") && words.contains("nothing was laid out"), "{words}");
}

/// The page has a colour set already; a shape holds a colour scheme number of its own, which applying the set again would rewrite.
fn themed_with_own_number(cells: &[(&str, &str)]) -> (Session, u32) {
    let mut s = blank_session();
    let id = box_at(&mut s, 3.0, 6.0);
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    if cells.is_empty() {
        return (s, id);
    }
    s.edit("Test setup", |d| {
        let writes: Vec<(SheetRef, CellWrite)> = cells
            .iter()
            .map(|(name, value)| {
                let at = d.find_shape(Owner::Page(1), id).unwrap();
                (
                    SheetRef::Shape(at),
                    CellWrite { addr: CellAddr::direct(name), edit: CellEdit::Value(Cell::from_text(value)), origin: WriteOrigin::Drawing },
                )
            })
            .collect();
        d.write_batch(writes).unwrap();
        Ok(())
    })
    .unwrap();
    (s, id)
}

#[test]
fn a_theme_command_that_only_a_theme_lock_or_a_locked_layer_refused_is_an_error() {
    let (mut s, _) = themed_with_own_number(&[("ColorSchemeIndex", "40"), ("LockThemeColors", "1")]);
    let words = fails(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    assert!(words.contains("1 shape") && words.contains("theme locks") && words.contains(TAIL), "{words}");
    let (mut s, _) = themed_with_own_number(&[("VariationColorIndex", "1"), ("LockVariation", "1")]);
    fails(&mut s, "theme.variant", json!({"variant": 0}));
    let (mut s, id) = themed_with_own_number(&[("ColorSchemeIndex", "40")]);
    freeze(&mut s, &[id]);
    let words = fails(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    assert!(words.contains("on a locked layer"), "{words}");
    // Something else changes (the page takes another theme): Ok, and the locked shape is counted.
    let (mut s, _) = themed_with_own_number(&[("ColorSchemeIndex", "40"), ("LockThemeColors", "1")]);
    let answer = run(&mut s, "theme.apply", json!({"theme": "fernwood"}));
    assert_eq!(answer["locked"], 1, "a shape a theme lock held is counted: {answer}");
    // A theme the page has and every shape follows is no refusal.
    let (mut s, _) = themed_with_own_number(&[]);
    let answer = run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    assert_eq!((answer["locked"].as_u64(), answer["changed_pages"].as_array().map(Vec::len)), (Some(0), Some(0)), "{answer}");
}

/// A container `inner` of one rectangle, a member of a container `outer` on a locked layer, moved out of the outer one's box: the outer one is not resized.
#[test]
fn a_container_command_that_changes_nothing_because_a_container_on_a_locked_layer_was_passed_over_is_an_error() {
    let mut s = blank_session();
    let a = box_at(&mut s, 3.0, 8.0);
    let id = |answer: Value| u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    let inner = id(run(&mut s, "container.add", json!({"ids": [a]})));
    let outer = id(run(&mut s, "container.add", json!({"ids": [inner]})));
    freeze(&mut s, &[outer]);
    run(&mut s, "shape.move", json!({"ids": [inner], "dx": 0.0, "dy": -6.0}));
    let words = fails(&mut s, "container.fit", json!({"ids": [inner]}));
    assert!(words.contains(&format!("container {outer} is on layer")) && words.contains("left as it was"), "{words}");
}
