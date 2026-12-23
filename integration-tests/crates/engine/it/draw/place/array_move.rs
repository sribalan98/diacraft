//! Array Shapes (`shape.array`, vectors) and Move Shapes by distance (`shape.move_by`,
//! vectors).
//!
//! Numbers are paper inches on a page of the default scale, and a shape's pin is the middle of its box, so the vectors read straight off the cells.

use diacraft_doc::{CellAddr, CellEdit, Owner, SheetRef, Value as Cell, WriteOrigin};
use diacraft_engine::{EngineError, Session};
use serde_json::{Value, json};

use crate::draw::connect::connectors::connect_style::page_cell;
use crate::draw::shapes::edit::{doc, drop_shape, id_of, num};
use crate::{blank_session, check_session, run, snapshot};

const TOL: f64 = 1.0e-5;

/// A rectangle 1 by 0.5 in (the vectors' one) with its pin at (`x`, `y`).
fn rect(s: &mut Session, x: f64, y: f64) -> u32 {
    let id = drop_shape(s, "legacy.rectangle", x, y);
    run(s, "shape.resize", json!({"id": id, "x": x - 0.5, "y": y - 0.25, "width": 1, "height": 0.5}));
    id
}

fn one_rect() -> (Session, u32) {
    let mut s = blank_session();
    let id = rect(&mut s, 2.0, 2.0);
    (s, id)
}

fn pin(s: &Session, id: u32) -> (f64, f64) {
    (num(doc(s), id, "PinX"), num(doc(s), id, "PinY"))
}

fn near_pin(s: &Session, id: u32, want: (f64, f64)) {
    let got = pin(s, id);
    assert!((got.0 - want.0).abs() < TOL && (got.1 - want.1).abs() < TOL, "shape {id} is at {got:?}, want {want:?}");
}

fn ids_of(v: &Value) -> Vec<u32> {
    v.as_array().unwrap().iter().map(|id| u32::try_from(id.as_u64().unwrap()).unwrap()).collect()
}

fn page_ids(s: &Session) -> Vec<u32> {
    doc(s).page(1).unwrap().shapes.iter().map(|shape| shape.id).collect()
}

fn steps(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

fn label(s: &Session) -> Option<String> {
    s.history().and_then(|h| h.next_undo_label()).map(str::to_owned)
}

/// The words of a call that is refused, and the proof that it changed nothing and left no undo step.
fn refused(s: &mut Session, command: &str, params: &Value) -> String {
    let before = snapshot(s);
    let words = s.execute(command, params).expect_err("the call is refused").to_string();
    let after = snapshot(s);
    assert_eq!(after.document, before.document, "{words}: nothing changed");
    assert_eq!((after.undo_steps, after.revision), (before.undo_steps, before.revision), "{words}: no undo step");
    words
}

/// `shape.array` of `ids` with the spacings and places given, between centres or edges.
fn array_params(ids: &[u32], rows: (u32, f64), columns: (u32, f64), between: &str, match_rotation: bool) -> Value {
    json!({"ids": ids, "rows": rows.0, "row_spacing": rows.1, "columns": columns.0, "column_spacing": columns.1, "between": between, "match_rotation": match_rotation})
}

fn array(s: &mut Session, ids: &[u32], rows: (u32, f64), columns: (u32, f64), between: &str) -> Value {
    run(s, "shape.array", array_params(ids, rows, columns, between, false))
}

/// The shape `original` and then the copies an answer names, row by row: every place of the grid.
fn places(original: u32, answer: &Value) -> Vec<u32> {
    [vec![original], ids_of(&answer["ids"])].concat()
}

/// The pins of `ids`, in their order.
fn pins(s: &Session, ids: &[u32]) -> Vec<(f64, f64)> {
    ids.iter().map(|id| pin(s, *id)).collect()
}

fn near_pins(got: &[(f64, f64)], want: &[(f64, f64)]) {
    assert_eq!(got.len(), want.len(), "{got:?}");
    for (g, w) in got.iter().zip(want) {
        assert!((g.0 - w.0).abs() < TOL && (g.1 - w.1).abs() < TOL, "{got:?}, want {want:?}");
    }
}

// ---- Array Shapes --------------------------------------------------------------------------------------------------------------------

/// 2 rows at 1 and 3 columns at 1.5 between centres: the original stays, five copies stand to its right and above it in front of it, row by row; the five copies alone are selected; one
/// step, "Arraying Selection".
#[test]
fn v48_between_centres_the_grid_runs_right_and_up_from_the_original() {
    let (mut s, a) = one_rect();
    let before = steps(&s);
    let r = array(&mut s, &[a], (2, 1.0), (3, 1.5), "centers");
    assert_eq!(steps(&s), before + 1, "one undo step");
    assert_eq!(label(&s).as_deref(), Some("Arraying Selection"));
    let copies = ids_of(&r["ids"]);
    assert_eq!(ids_of(&r["selected"]), copies, "the copies alone are selected, the original not");
    assert_eq!((r["page"].as_u64(), r["created"].as_u64()), (Some(1), Some(5)), "{r}");
    // Front is the end of the drawing order: the copies stand after the original, row by row.
    assert_eq!(page_ids(&s), [vec![a], copies.clone()].concat());
    near_pins(&pins(&s, &places(a, &r)), &[(2.0, 2.0), (3.5, 2.0), (5.0, 2.0), (2.0, 3.0), (3.5, 3.0), (5.0, 3.0)]);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(page_ids(&s), [a], "one undo takes all five copies");
    check_session(&s).unwrap();
}

/// V48 between edges: the step is the box's size along the axis plus the spacing.
#[test]
fn v48_between_edges_the_step_adds_the_size_of_the_box() {
    let (mut s, a) = one_rect();
    let r = array(&mut s, &[a], (2, 1.0), (3, 1.5), "edges");
    near_pins(&pins(&s, &places(a, &r)), &[(2.0, 2.0), (4.5, 2.0), (7.0, 2.0), (2.0, 3.5), (4.5, 3.5), (7.0, 3.5)]);
}

/// A negative spacing goes down (and left), with the size of the number as the distance, between edges as between centres.
#[test]
fn v49_a_negative_spacing_goes_down_and_left() {
    for (between, y) in [("centers", 1.0), ("edges", 0.5)] {
        let (mut s, a) = one_rect();
        let r = array(&mut s, &[a], (2, -1.0), (1, 0.0), between);
        near_pins(&pins(&s, &places(a, &r)), &[(2.0, 2.0), (2.0, y)]);
    }
    let (mut s, a) = one_rect();
    let r = array(&mut s, &[a], (1, 0.0), (2, -1.0), "edges");
    near_pins(&pins(&s, &places(a, &r)), &[(2.0, 2.0), (0.0, 2.0)]);
}

/// A rectangle turned 30 degrees. Without Match primary shape's rotation the box is the upright box of the turned shape; with it, the array runs along the shape's own axes and the
/// box is measured in them. The copies keep their angle.
#[test]
fn v50_match_rotation_runs_the_array_along_the_primary_shapes_axes() {
    for (matching, want) in [(false, (4.116_025, 2.0)), (true, (3.732_051, 3.0))] {
        let (mut s, a) = one_rect();
        run(&mut s, "shape.rotate", json!({"ids": [a], "angle": 30}));
        let r = run(&mut s, "shape.array", array_params(&[a], (1, 0.0), (2, 1.0), "edges", matching));
        let copy = ids_of(&r["ids"])[0];
        near_pin(&s, copy, want);
        for id in [a, copy] {
            assert!((num(doc(&s), id, "Angle") - 30_f64.to_radians()).abs() < TOL, "the copy keeps its angle");
        }
    }
}

/// The primary shape is the first selected; turned a quarter, its x axis points up and its y axis left, so columns go up and rows go left.
#[test]
fn matching_a_quarter_turn_columns_go_up_and_rows_go_left() {
    let mut s = blank_session();
    let a = rect(&mut s, 3.0, 3.0);
    let other = rect(&mut s, 5.0, 3.0);
    run(&mut s, "shape.rotate", json!({"ids": [a], "angle": 90}));
    let r = run(&mut s, "shape.array", array_params(&[a, other], (2, 3.0), (2, 3.0), "centers", true));
    let copies = ids_of(&r["ids"]);
    // Column 1 row 0 (up 3), then column 0 row 1 (left 3), then both, and each place holds the two shapes selected.
    near_pins(&pins(&s, &copies), &[(3.0, 6.0), (5.0, 6.0), (0.0, 3.0), (2.0, 3.0), (0.0, 6.0), (2.0, 6.0)]);
}

/// Two rectangles and the connector between them, all selected, are one unit: each copy is the three of them joined as they were, and the first connector is as it was.
#[test]
fn v51_a_connector_with_both_shapes_is_copied_with_them_and_glued_in_each_copy() {
    let mut s = blank_session();
    let a = rect(&mut s, 2.0, 2.0);
    let b = rect(&mut s, 4.0, 2.0);
    let wire = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}})));
    let glue_of = |s: &Session, of: u32| {
        let mut to: Vec<u32> = doc(s).page(1).unwrap().connects.iter().filter(|c| c.from_sheet == of).map(|c| c.to_sheet).collect();
        to.sort_unstable();
        to
    };
    let first = (num(doc(&s), wire, "BeginX"), num(doc(&s), wire, "EndX"), glue_of(&s, wire));
    let r = array(&mut s, &[a, b, wire], (1, 0.0), (2, 1.0), "edges");
    let copies = ids_of(&r["ids"]);
    assert_eq!(copies.len(), 3, "{r}");
    near_pin(&s, copies[0], (6.0, 2.0));
    near_pin(&s, copies[1], (8.0, 2.0));
    let mut ends = vec![copies[0], copies[1]];
    ends.sort_unstable();
    assert_eq!(glue_of(&s, copies[2]), ends, "the copy of the connector is glued to the copies");
    assert_eq!((num(doc(&s), wire, "BeginX"), num(doc(&s), wire, "EndX"), glue_of(&s, wire)), first, "the first connector as it was");
}

/// A connector selected without its shapes is copied as it is, with the end that was glued to a shape left a plain point.
#[test]
fn a_connector_alone_is_copied_without_its_glue() {
    let mut s = blank_session();
    let a = rect(&mut s, 2.0, 2.0);
    let b = rect(&mut s, 4.0, 2.0);
    let wire = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}})));
    let r = array(&mut s, &[wire], (2, 2.0), (1, 0.0), "centers");
    let copy = ids_of(&r["ids"])[0];
    assert!(doc(&s).page(1).unwrap().connects.iter().all(|c| c.from_sheet != copy), "no glue");
    assert!((num(doc(&s), copy, "BeginY") - num(doc(&s), wire, "BeginY") - 2.0).abs() < TOL);
}

/// A spacing of 0 between centres along an axis of more than one place is refused in words; between edges it is right, the shapes touch. An axis of one place takes any spacing.
#[test]
fn v52_zero_between_centres_is_refused_and_zero_between_edges_touches() {
    let (mut s, a) = one_rect();
    for params in [array_params(&[a], (1, 1.0), (2, 0.0), "centers", false), array_params(&[a], (2, 0.0), (1, 1.0), "centers", false)] {
        let words = refused(&mut s, "shape.array", &params);
        assert!(words.contains("on top of each other"), "{words}");
    }
    let r = array(&mut s, &[a], (1, 0.0), (2, 0.0), "edges");
    near_pin(&s, ids_of(&r["ids"])[0], (3.0, 2.0));
}

/// The copies take what Duplicate's copies take: the layer of the original, and a name of their own.
#[test]
fn the_copies_keep_the_layers_of_their_originals_and_take_their_own_names() {
    let (mut s, a) = one_rect();
    run(&mut s, "layer.add", json!({"name": "Plan"}));
    run(&mut s, "layer.assign", json!({"ids": [a], "layers": ["Plan"]}));
    let r = array(&mut s, &[a], (1, 0.0), (3, 2.0), "centers");
    let member = |id: u32| {
        let d = doc(&s);
        let at = d.find_shape(Owner::Page(1), id).unwrap();
        d.shape(&at).unwrap().sheet.cell("LayerMember").and_then(|c| c.value.clone())
    };
    let was = member(a);
    assert!(was.is_some(), "the original is on the layer");
    let mut names = Vec::new();
    for id in ids_of(&r["ids"]) {
        assert_eq!(member(id), was, "shape {id}");
    }
    for id in places(a, &r) {
        let d = doc(&s);
        names.push(d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap().name.clone());
    }
    let mut unique = names.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), names.len(), "{names:?}");
}

/// A group is one shape of the selection and each place gets a copy of it.
#[test]
fn a_group_is_copied_whole_into_each_place() {
    let mut s = blank_session();
    let a = rect(&mut s, 2.0, 2.0);
    let b = rect(&mut s, 3.5, 2.0);
    let group = id_of(&run(&mut s, "shape.group", json!({"ids": [a, b]})));
    let r = array(&mut s, &[group], (2, 2.0), (1, 0.0), "centers");
    assert_eq!(r["created"].as_u64(), Some(3), "the group and its two members: {r}");
    let copy = ids_of(&r["ids"])[0];
    near_pin(&s, copy, (num(doc(&s), group, "PinX"), num(doc(&s), group, "PinY") + 2.0));
}

/// A page with Auto Size on grows once to take the far copies in, in the same step.
#[test]
fn the_page_grows_to_take_the_array_in_the_same_step() {
    let (mut s, a) = one_rect();
    run(&mut s, "page.auto_size", json!({"page": 1, "on": true}));
    let width = |s: &Session| num_of_page(s, "PageWidth");
    let (was, before) = (width(&s), steps(&s));
    array(&mut s, &[a], (1, 0.0), (4, 5.0), "centers");
    assert!(width(&s) > was, "{} to {}", was, width(&s));
    assert_eq!(steps(&s), before + 1);
    run(&mut s, "edit.undo", json!({}));
    assert!((width(&s) - was).abs() < TOL);
}

fn num_of_page(s: &Session, cell: &str) -> f64 {
    page_cell(doc(s), cell).unwrap()
}

#[test]
fn an_array_past_what_a_page_may_hold_is_refused() {
    let (mut s, a) = one_rect();
    let words = refused(&mut s, "shape.array", &array_params(&[a], (1, 0.0), (2, 1.0e7), "centers", false));
    assert!(words.contains("past what a page may hold"), "{words}");
    // More shapes than one paste may make: 100,000 places of one shape.
    let words = refused(&mut s, "shape.array", &array_params(&[a], (1000, 1.0), (100, 1.0), "centers", false));
    assert!(words.contains("more shapes than one paste may make"), "{words}");
    let words = refused(&mut s, "shape.array", &array_params(&[a], (u32::MAX, 1.0), (u32::MAX, 1.0), "centers", false));
    assert!(words.contains("more shapes than one paste may make"), "{words}");
}

#[test]
fn a_shape_on_a_locked_layer_refuses_the_array_as_it_refuses_duplicate() {
    let (mut s, a) = one_rect();
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": [a], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    let words = refused(&mut s, "shape.array", &array_params(&[a], (2, 1.0), (1, 1.0), "centers", false));
    assert!(words.contains("\"Frozen\""), "{words}");
}

#[test]
fn the_array_parameters_are_checked_before_anything_is_touched() {
    let (mut s, a) = one_rect();
    let good = array_params(&[a], (2, 1.0), (2, 1.0), "centers", false);
    for (key, value) in [
        ("rows", json!(0)),
        ("rows", json!(1.5)),
        ("rows", json!(-2)),
        ("columns", json!(0)),
        ("row_spacing", json!("one")),
        ("row_spacing", Value::Null),
        ("column_spacing", Value::Null),
        ("between", json!("centres")),
        ("between", Value::Null),
        ("match_rotation", json!("yes")),
        ("ids", json!([])),
        ("ids", json!([99])),
        ("page", json!(7)),
    ] {
        let mut params = good.clone();
        params[key] = value;
        refused(&mut s, "shape.array", &params);
    }
    // One place is no array.
    let words = refused(&mut s, "shape.array", &array_params(&[a], (1, 1.0), (1, 1.0), "centers", false));
    assert!(words.contains("two places or more"), "{words}");
    // A missing key is missing.
    for key in ["ids", "rows", "row_spacing", "columns", "column_spacing", "between", "match_rotation"] {
        let mut params = good.clone();
        params.as_object_mut().unwrap().remove(key);
        refused(&mut s, "shape.array", &params);
    }
}

// ---- Move Shapes by distance ----------------------------------------------------------------------------------------------------------

/// 2 in at 30 degrees, and 1 across with 0.5 down, each one step "Moving Selection".
#[test]
fn v53_a_distance_and_angle_or_a_step_across_and_up() {
    let (mut s, a) = one_rect();
    let before = steps(&s);
    let r = run(&mut s, "shape.move_by", json!({"ids": [a], "distance": 2, "angle": 30}));
    assert_eq!(r["moved"].as_u64(), Some(1), "{r}");
    near_pin(&s, a, (3.732_051, 3.0));
    assert_eq!((steps(&s), label(&s).as_deref()), (before + 1, Some("Moving Selection")));
    let (mut s, a) = one_rect();
    run(&mut s, "shape.move_by", json!({"ids": [a], "dx": 1, "dy": -0.5}));
    near_pin(&s, a, (3.0, 1.5));
    assert_eq!(label(&s).as_deref(), Some("Moving Selection"));
}

#[test]
fn several_shapes_move_as_one_step_and_a_negative_distance_goes_the_other_way() {
    let mut s = blank_session();
    let a = rect(&mut s, 2.0, 2.0);
    let b = rect(&mut s, 4.0, 3.0);
    let before = steps(&s);
    run(&mut s, "shape.move_by", json!({"ids": [a, b], "distance": -2, "angle": 0}));
    near_pins(&pins(&s, &[a, b]), &[(0.0, 2.0), (2.0, 3.0)]);
    assert_eq!((steps(&s), label(&s).as_deref()), (before + 1, Some("Moving Selection")));
    run(&mut s, "shape.move_by", json!({"ids": [a], "distance": 1, "angle": 90}));
    near_pin(&s, a, (0.0, 3.0));
}

/// A duplicate leaves the original and copies at the offset, and the copy is what the answer names.
#[test]
fn v54_duplicate_moves_a_copy_and_leaves_the_original() {
    let (mut s, a) = one_rect();
    let r = run(&mut s, "shape.move_by", json!({"ids": [a], "distance": 2, "angle": 30, "duplicate": true}));
    let copy = ids_of(&r["ids"])[0];
    near_pin(&s, a, (2.0, 2.0));
    near_pin(&s, copy, (3.732_051, 3.0));
    assert_eq!(label(&s).as_deref(), Some("Moving Selection"));
}

/// Locked against moving and not duplicating, the words are the words of `shape.move`.
#[test]
fn v54_a_locked_shape_refuses_the_move_in_the_words_of_shape_move() {
    let (mut s, a) = one_rect();
    s.edit("test: a lock cell", |d| {
        let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), a).unwrap());
        d.write_cell(&sheet, &CellAddr::direct("LockMoveX"), CellEdit::Value(Cell::from_text("0")), WriteOrigin::Drawing)
            .map(|_| ())
            .map_err(|e| EngineError::Internal { cmd: "test".into(), msg: e.to_string() })
    })
    .unwrap();
    run(&mut s, "sheet.set_cell", json!({"id": a, "page": 1, "cell": "LockMoveX", "formula": "1"}));
    let words = refused(&mut s, "shape.move_by", &json!({"ids": [a], "dx": 1, "dy": 0}));
    let theirs = refused(&mut s, "shape.move", &json!({"ids": [a], "dx": 1, "dy": 0}));
    assert_eq!(words.split_once(": ").map(|w| w.1), theirs.split_once(": ").map(|w| w.1), "{words} / {theirs}");
}

/// A move of 0 is no step, and a duplicate at 0 is refused in words since it would hide the original.
#[test]
fn a_move_of_nothing_is_no_step_and_a_duplicate_of_nothing_is_refused() {
    let (mut s, a) = one_rect();
    let before = steps(&s);
    for params in [json!({"ids": [a], "dx": 0, "dy": 0}), json!({"ids": [a], "distance": 0, "angle": 45})] {
        run(&mut s, "shape.move_by", params);
        assert_eq!(steps(&s), before);
    }
    let words = refused(&mut s, "shape.move_by", &json!({"ids": [a], "dx": 0, "dy": 0, "duplicate": true}));
    assert!(words.contains("hide the original"), "{words}");
}

#[test]
fn the_move_parameters_are_one_form_or_the_other() {
    let (mut s, a) = one_rect();
    // Either form alone is taken, so the refusals below are of the parameters and not of the command.
    run(&mut s, "shape.move_by", json!({"ids": [a], "dx": 0, "dy": 0}));
    run(&mut s, "shape.move_by", json!({"ids": [a], "distance": 0, "angle": 0}));
    for params in [
        json!({"ids": [a]}),
        json!({"ids": [a], "dx": 1}),
        json!({"ids": [a], "dy": 1}),
        json!({"ids": [a], "distance": 1}),
        json!({"ids": [a], "angle": 1}),
        json!({"ids": [a], "dx": 1, "dy": 1, "distance": 1, "angle": 1}),
        json!({"ids": [a], "dx": 1, "dy": 1, "angle": 1}),
        json!({"ids": [a], "dx": "1", "dy": 1}),
        json!({"ids": [a], "distance": 1, "angle": 1.0e9}),
        json!({"ids": [a], "distance": 1.0e12, "angle": 0}),
        json!({"ids": [a], "dx": 1, "dy": 1, "duplicate": "yes"}),
        json!({"ids": [], "dx": 1, "dy": 1}),
        json!({"dx": 1, "dy": 1}),
    ] {
        refused(&mut s, "shape.move_by", &params);
    }
}

/// A batch holds either command in its one step: neither opens a second group inside it.
#[test]
fn both_commands_run_inside_a_batch() {
    let (mut s, a) = one_rect();
    let before = steps(&s);
    run(
        &mut s,
        "command.batch",
        json!({"label": "Both", "commands": [
            {"command": "shape.move_by", "params": {"ids": [a], "dx": 1, "dy": 0}},
            {"command": "shape.array", "params": array_params(&[a], (1, 0.0), (2, 2.0), "centers", false)},
        ]}),
    );
    assert_eq!((steps(&s), label(&s).as_deref()), (before + 1, Some("Both")));
    assert_eq!(page_ids(&s).len(), 2);
}
