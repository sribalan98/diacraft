//! A move of a container and the move locks of what it holds (`docs/commands/shapes.md`): a
//! member goes along only on the axes its own `LockMoveX` and `LockMoveY` leave free, never farther than the container went, and stays a member wherever it then stands. A group
//! carries its members whole, and a flowchart its own parts. Lengths are inches.

use diacraft_engine::Session;
use diacraft_engine::draw::shape_corners;
use serde_json::{Value as Json, json};

use crate::draw::container::classifier_lists::{dropped, items};
use crate::draw::container::container::{add_container, boxed, members, two_in_a_container};
use crate::draw::container::swimlane::{codes, ids, made};
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::{blank_session, check_session, run, snapshot};

/// The locks of a member, how far its container goes, and how far the member goes with it.
type Case = (&'static [&'static str], (f64, f64), (f64, f64));

// ---- helpers ------------------------------------------------------------------------------------------------------------------------------------------------

fn lock(s: &mut Session, id: u32, cell: &str) {
    run(s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": cell, "formula": "1"}));
}

/// The lower left corner of shape `id` on the page, at any depth.
fn place(s: &Session, id: u32) -> (f64, f64) {
    shape_corners(doc(s), 1, id).unwrap_or_else(|| panic!("no shape {id}"))[0]
}

fn moved(s: &mut Session, id: u32, by: (f64, f64)) -> Json {
    run(s, "shape.move", json!({"ids": [id], "dx": by.0, "dy": by.1, "page": 1}))
}

/// Runs `edit` and checks how far each shape went: `want` gives each its way.
fn goes(s: &mut Session, what: &str, want: &[(u32, (f64, f64))], edit: impl FnOnce(&mut Session)) {
    let was: Vec<(f64, f64)> = want.iter().map(|(id, _)| place(s, *id)).collect();
    edit(s);
    for ((id, by), was) in want.iter().zip(was) {
        let now = place(s, *id);
        let way = (now.0 - was.0, now.1 - was.1);
        assert!((way.0 - by.0).abs() < 1.0e-6 && (way.1 - by.1).abs() < 1.0e-6, "{what}: shape {id} went {way:?}, want {by:?}");
    }
}

// ---- a member -----------------------------------------------------------------------------------------------------------------------------------------------

/// The container goes the whole way, the free member with it, and the locked one as far as its lock lets it.
#[test]
fn a_container_carries_a_locked_member_only_on_the_axes_that_are_free() {
    let cases: [Case; 7] = [
        (&["LockMoveX"], (1.0, 0.0), (0.0, 0.0)),
        (&["LockMoveX"], (0.0, 1.0), (0.0, 1.0)),
        (&["LockMoveX"], (1.0, 0.75), (0.0, 0.75)),
        (&["LockMoveY"], (1.0, 0.0), (1.0, 0.0)),
        (&["LockMoveY"], (0.0, 1.0), (0.0, 0.0)),
        (&["LockMoveY"], (1.0, 0.75), (1.0, 0.0)),
        (&["LockMoveX", "LockMoveY"], (1.0, 0.75), (0.0, 0.0)),
    ];
    for (cells, by, want) in cases {
        let (mut s, a, b, c) = two_in_a_container();
        for cell in cells {
            lock(&mut s, a, cell);
        }
        let (before, size) = (snapshot(&s), boxed(doc(&s), c));
        let what = format!("{cells:?} and a move by {by:?}");
        goes(&mut s, &what, &[(c, by), (b, by), (a, want)], |s| {
            let answer = moved(s, c, by);
            assert_eq!(answer["moved"], 1, "{what}: {answer}");
            assert!(answer.get("locked").is_none(), "{what}: the shape named was not held: {answer}");
        });
        let now = boxed(doc(&s), c);
        assert!((now.2 - now.0 - (size.2 - size.0)).abs() < 1.0e-9 && (now.3 - now.1 - (size.3 - size.1)).abs() < 1.0e-9, "{what}: the size stays");
        assert_eq!(members(&mut s, c), [a, b], "{what}");
        assert_eq!(codes(doc(&s), a).get(&4), Some(&vec![c]), "{what}: the member names its container still");
        assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1, "{what}: one step");
        run(&mut s, "edit.undo", json!({}));
        assert!(s.document().cloned() == before.document, "{what}: one Undo puts all of it back");
    }
}

/// The member stays a member wherever it stands: the container far off keeps it, takes it along on the free axis, and comes back round it.
#[test]
fn a_member_that_its_container_left_behind_is_a_member_still() {
    let (mut s, a, b, c) = two_in_a_container();
    lock(&mut s, a, "LockMoveX");
    let far = (0.0, 4.0);
    goes(&mut s, "far off", &[(a, (0.0, 4.0))], |s| {
        moved(s, c, (12.0, 0.0));
        assert_eq!(members(s, c), [a, b]);
        moved(s, c, far);
    });
    moved(&mut s, c, (-12.0, 0.0));
    let (inner, outer) = (boxed(doc(&s), a), boxed(doc(&s), c));
    assert!(outer.0 < inner.0 && inner.2 < outer.2 && outer.1 < inner.1 && inner.3 < outer.3, "round it again: {inner:?} in {outer:?}");
    assert_eq!(members(&mut s, c), [a, b]);
    assert_eq!(check_session(&s), Ok(()));
}

/// The lock on the container holds what is in it too, and the answer names the container alone.
#[test]
fn what_a_locked_container_holds_goes_no_farther_than_the_container() {
    for (cell, want) in [("LockMoveX", (0.0, 1.0)), ("LockMoveY", (1.0, 0.0))] {
        let (mut s, a, b, c) = two_in_a_container();
        lock(&mut s, c, cell);
        goes(&mut s, cell, &[(c, want), (a, want), (b, want)], |s| {
            let answer = moved(s, c, (1.0, 1.0));
            assert_eq!(answer["locked"], json!([c]), "{answer}");
        });
        // A member locked the other way goes nowhere.
        lock(&mut s, a, if cell == "LockMoveX" { "LockMoveY" } else { "LockMoveX" });
        goes(&mut s, cell, &[(c, want), (a, (0.0, 0.0)), (b, want)], |s| {
            moved(s, c, (1.0, 1.0));
        });
    }
}

/// A container in a container goes by its own locks, and what it holds goes as far as it went, by its own locks again.
#[test]
fn what_an_inner_container_holds_goes_as_far_as_the_inner_container_went() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 3.0, 5.0);
    let inner = add_container(&mut s, json!({"ids": [a]}));
    let b = drop_shape(&mut s, "rectangle", 6.5, 5.0);
    let outer = add_container(&mut s, json!({"ids": [inner, b]}));
    assert_eq!(members(&mut s, outer), [inner, b]);
    lock(&mut s, inner, "LockMoveX");
    let by = (1.0, 0.5);
    goes(&mut s, "the inner one locked", &[(outer, by), (b, by), (inner, (0.0, 0.5)), (a, (0.0, 0.5))], |s| {
        moved(s, outer, by);
    });
    lock(&mut s, a, "LockMoveY");
    goes(&mut s, "and its member the other way", &[(outer, by), (b, by), (inner, (0.0, 0.5)), (a, (0.0, 0.0))], |s| {
        moved(s, outer, by);
    });
    assert_eq!(members(&mut s, inner), [a]);
}

#[test]
fn an_attached_shape_goes_by_its_own_locks_and_stays_attached() {
    for (cell, want) in [("LockMoveX", (0.0, 1.0)), ("LockMoveY", (1.0, 0.0))] {
        let mut s = blank_session();
        let c = add_container(&mut s, json!({"x": 4.0, "y": 6.0, "width": 4.0, "height": 4.0}));
        run(&mut s, "container.auto_resize", json!({"ids": [c], "mode": "none"}));
        let free = drop_shape(&mut s, "rectangle", 7.5, 1.0);
        let held = drop_shape(&mut s, "rectangle", 1.0, 9.5);
        for (id, edge) in [(held, "left"), (free, "right")] {
            run(&mut s, "container.attach_edge", json!({"id": id, "container": c, "edge": edge}));
        }
        lock(&mut s, held, cell);
        goes(&mut s, cell, &[(c, (1.0, 1.0)), (free, (1.0, 1.0)), (held, want)], |s| {
            moved(s, c, (1.0, 1.0));
        });
        let named = codes(doc(&s), held);
        assert_eq!(named.get(&7), Some(&vec![c]), "{cell}: it is on the left edge still: {named:?}");
    }
}

/// A callout goes with the shape it is tied to: with a member that stays it stays, whatever the container does.
#[test]
fn what_follows_a_locked_member_goes_as_far_as_the_member() {
    let (mut s, a, _, c) = two_in_a_container();
    let callout = id_of(&run(&mut s, "callout.insert", json!({"ids": [a]})));
    assert_eq!(codes(doc(&s), a).get(&3), Some(&vec![callout]));
    let outside = !members(&mut s, c).contains(&callout);
    assert!(outside, "the callout is no member of its own");
    lock(&mut s, a, "LockMoveX");
    goes(&mut s, "the callout", &[(a, (0.0, 1.0)), (callout, (0.0, 1.0))], |s| {
        moved(s, c, (1.0, 1.0));
    });
}

/// A shape named with its container goes by its own locks once, as before.
#[test]
fn a_locked_member_named_with_its_container_is_held_once_and_the_answer_names_it() {
    let (mut s, a, b, c) = two_in_a_container();
    lock(&mut s, a, "LockMoveX");
    goes(&mut s, "both named", &[(a, (0.0, 1.0)), (b, (1.0, 1.0)), (c, (1.0, 1.0))], |s| {
        let answer = run(s, "shape.move", json!({"ids": [c, a], "dx": 1.0, "dy": 1.0, "page": 1}));
        assert_eq!(answer["locked"], json!([a]), "{answer}");
    });
    assert_eq!(members(&mut s, c), [a, b]);
}

// ---- groups, connectors and cells ---------------------------------------------------------------------------------------------------------------------------

/// A group is one member: a lock on a shape in it holds nothing, and its own lock holds all of it.
#[test]
fn a_group_in_a_container_is_one_member_and_carries_its_own_members_whole() {
    let (mut s, a, b, c) = two_in_a_container();
    let d = drop_shape(&mut s, "rectangle", 4.5, 4.0);
    let group = id_of(&run(&mut s, "shape.group", json!({"ids": [a, d]})));
    assert_eq!(members(&mut s, c), [group, b]);
    lock(&mut s, a, "LockMoveX");
    let by = (1.0, 0.5);
    goes(&mut s, "a lock inside the group", &[(c, by), (group, by), (a, by), (d, by), (b, by)], |s| {
        moved(s, c, by);
    });
    lock(&mut s, group, "LockMoveX");
    let up = (0.0, 0.5);
    goes(&mut s, "a lock on the group", &[(c, by), (group, up), (a, up), (d, up), (b, by)], |s| {
        moved(s, c, by);
    });
}

/// A connector between a member that stays and one that goes keeps both its ends on them.
#[test]
fn a_connector_between_a_locked_member_and_a_free_one_stays_glued_to_both() {
    let (mut s, a, b, c) = two_in_a_container();
    let line = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}})));
    lock(&mut s, a, "LockMoveX");
    let ends = |s: &Session| ["BeginX", "BeginY", "EndX", "EndY"].map(|cell| crate::draw::shapes::edit::num(doc(s), line, cell));
    let was = ends(&s);
    moved(&mut s, c, (1.0, 0.5));
    let now = ends(&s);
    let on = |id: u32, x: f64, y: f64| {
        let b = boxed(doc(&s), id);
        x > b.0 - 1.0e-6 && x < b.2 + 1.0e-6 && y > b.1 - 1.0e-6 && y < b.3 + 1.0e-6
    };
    assert!(on(a, now[0], now[1]) && on(b, now[2], now[3]), "{was:?} to {now:?}");
    assert!((now[0] - was[0]).abs() < 1.0e-6 && (now[2] - was[2] - 1.0).abs() < 1.0e-6, "the end on the free member went along: {was:?} to {now:?}");
    let page = doc(&s).page(1).unwrap();
    assert_eq!(page.connects.iter().filter(|row| row.from_sheet == line).count(), 2, "both ends are glued");
}

/// A cell of a held axis is not written, so its formula stays, and a `GUARD` in it leaves nothing behind that the lock does not.
#[test]
fn the_cell_of_a_held_axis_keeps_its_formula_and_a_guard_in_it_is_no_reason_to_leave_the_member() {
    for formula in ["1 in+2 in", "GUARD(3 in)"] {
        let (mut s, a, _, c) = two_in_a_container();
        run(&mut s, "sheet.set_cell", json!({"id": a, "page": 1, "cell": "PinX", "formula": formula}));
        lock(&mut s, a, "LockMoveX");
        let text = |s: &mut Session| run(s, "sheet.cell", json!({"id": a, "page": 1, "cell": "PinX"}))["formula"].clone();
        let was = text(&mut s);
        goes(&mut s, formula, &[(a, (0.0, 1.0)), (c, (1.0, 1.0))], |s| {
            let answer = moved(s, c, (1.0, 1.0));
            assert!(answer.get("left").is_none() && answer.get("says").is_none(), "{formula}: {answer}");
        });
        assert_eq!(text(&mut s), was, "{formula}");
    }
}

// ---- lists and flowcharts -----------------------------------------------------------------------------------------------------------------------------------

/// The rows of a class are laid out by the class: they go where it goes, and a lock on a row holds nothing.
#[test]
fn a_class_in_a_container_goes_by_its_own_locks_with_all_its_rows() {
    let mut s = blank_session();
    let class = dropped(&mut s, "uml-class.class", 4.0, 6.0);
    let rows = items(&mut s, class);
    let c = add_container(&mut s, json!({"ids": [class]}));
    assert_eq!(rows.len(), 3);
    lock(&mut s, rows[0], "LockMoveX");
    let by = (1.0, 0.5);
    let all = |by| -> Vec<(u32, (f64, f64))> { std::iter::once(class).chain(rows.iter().copied()).map(|id| (id, by)).collect() };
    goes(&mut s, "a lock on a row", &all(by), |s| {
        moved(s, c, by);
    });
    lock(&mut s, class, "LockMoveX");
    goes(&mut s, "a lock on the class", &all((0.0, 0.5)), |s| {
        moved(s, c, by);
    });
    // The class named with its container, which stands behind it: the rows go with the class.
    goes(&mut s, "both named", &all((0.0, 0.5)), |s| {
        run(s, "shape.move", json!({"ids": [c, class], "dx": by.0, "dy": by.1, "page": 1}));
    });
    assert_eq!(items(&mut s, class), rows);
}

/// A flowchart moved by its frame stays whole, whatever the locks of its lists, lanes and phases, and a shape in a lane is a member like any other.
#[test]
fn a_flowchart_moves_whole_and_a_locked_shape_in_a_lane_is_held() {
    let (mut s, r) = made("horizontal");
    let one = |key: &str| u32::try_from(r[key].as_u64().unwrap()).unwrap();
    let (frame, lists) = (one("frame"), [one("lane_list"), one("phase_list")]);
    let (lanes, phases) = (ids(&r["lanes"]), ids(&r["phases"]));
    let free = drop_shape(&mut s, "rectangle", 3.0, 7.25);
    let held = drop_shape(&mut s, "rectangle", 5.5, 7.25);
    assert_eq!(members(&mut s, lanes[0]), [free, held]);
    for id in lists.iter().chain(&lanes).chain(&phases).chain([&held]) {
        lock(&mut s, *id, "LockMoveX");
    }
    let by = (0.5, -1.0);
    let mut want: Vec<(u32, (f64, f64))> = lists.iter().chain(&lanes).chain(&phases).chain([&frame, &free]).map(|id| (*id, by)).collect();
    want.push((held, (0.0, -1.0)));
    goes(&mut s, "the frame moved", &want, |s| {
        moved(s, frame, by);
    });
    assert_eq!(members(&mut s, lanes[0]), [free, held]);
    assert_eq!(check_session(&s), Ok(()));
}

/// A lane that is moved is put in its place by its flowchart, with what it holds, locked or not.
#[test]
fn a_lane_that_is_moved_takes_a_locked_shape_along_as_its_flowchart_lays_it_out() {
    let (mut s, r) = made("horizontal");
    let lanes = ids(&r["lanes"]);
    let held = drop_shape(&mut s, "rectangle", 4.0, 5.75);
    assert_eq!(members(&mut s, lanes[1]), [held]);
    for cell in ["LockMoveX", "LockMoveY"] {
        lock(&mut s, held, cell);
    }
    goes(&mut s, "sideways and put back", &[(lanes[1], (0.0, 0.0)), (held, (0.0, 0.0))], |s| {
        moved(s, lanes[1], (2.0, 0.0));
    });
    goes(&mut s, "up past the other lane", &[(lanes[1], (0.0, 1.5)), (held, (0.0, 1.5))], |s| {
        moved(s, lanes[1], (0.0, 1.6));
    });
    assert_eq!(members(&mut s, lanes[1]), [held]);
}

// ---- the other moves ----------------------------------------------------------------------------------------------------------------------------------------

/// The X and Y of Size & Position, Align, Distribute and the commands of the Position menu move a container as a drag does.
#[test]
fn every_move_of_a_container_holds_its_locked_member() {
    for command in ["shape.place", "shape.align", "shape.distribute", "shape.autospace"] {
        let mut s = blank_session();
        let first = drop_shape(&mut s, "rectangle", 1.0, 9.0);
        let a = drop_shape(&mut s, "rectangle", 4.0, 5.0);
        let b = drop_shape(&mut s, "rectangle", 4.0, 6.5);
        let c = add_container(&mut s, json!({"ids": [a, b]}));
        let last = drop_shape(&mut s, "rectangle", 7.5, 1.0);
        lock(&mut s, a, "LockMoveX");
        let (was, held, free) = (place(&s, c), place(&s, a), place(&s, b));
        let params = match command {
            "shape.place" => json!({"ids": [c], "x": 5.0, "page": 1}),
            "shape.align" => json!({"ids": [first, c], "how": "left", "page": 1}),
            "shape.distribute" => json!({"ids": [first, c, last], "how": "space_across", "page": 1}),
            _ => json!({"ids": [first, c, last], "horizontal": 0.25, "page": 1}),
        };
        run(&mut s, command, params);
        let by = place(&s, c).0 - was.0;
        assert!(by.abs() > 0.01, "{command}: the container moved across, by {by}");
        assert!((place(&s, b).0 - free.0 - by).abs() < 1.0e-6, "{command}: the free member went along");
        assert!((place(&s, a).0 - held.0).abs() < 1.0e-9, "{command}: the locked member stayed: {held:?} to {:?}", place(&s, a));
        assert_eq!(members(&mut s, c), [a, b], "{command}");
    }
}
