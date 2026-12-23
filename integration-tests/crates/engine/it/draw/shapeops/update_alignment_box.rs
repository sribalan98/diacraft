//! Update Alignment Box: `shape.update_alignment_box` through
//! `Session::execute` as the window, the control channel and MCP call it. Numbers are inches on a page of the default scale, where they are the cells' own.
//!
//! Every test that changes a frame compares what the shape draws on the page before and after: the command moves nothing drawn. The picture is read as the
//! renderer builds it, not through the engine's own reader of rows.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellName, Document, Resolver, Row, Section, Shape, ShapeRef, ShapeType, SheetRef, Value};
use diacraft_engine::Session;
use diacraft_engine::draw::Pose;
use diacraft_geom::build_path;
use kurbo::{PathEl, Size};
use serde_json::{Value as Json, json};

use crate::draw::pen::draw_tools::near;
use crate::draw::shapeops::shapeops::{Build, at, doc, num, session_with};
use crate::draw::shapes::edit::{drop_shape, id_of};
use crate::{blank_session, check_session, run, snapshot};

const COMMAND: &str = "shape.update_alignment_box";

// ---- building ---------------------------------------------------------------------------------------------------------------------

fn value(n: f64) -> Cell {
    Cell::constant(Value::from_text(&format!("{n}")))
}

fn length(n: f64) -> Cell {
    value(n).with_unit("IN")
}

fn formula(source: &str, n: f64) -> Cell {
    Cell::with_formula(source, Some(Value::from_text(&format!("{n}")))).with_unit("IN")
}

/// The shape `V30` of the specification: 2 by 1 inch with a centred local pin at (4, 4), whose one path is 3 by 1.5 from the lower left corner of the frame.
fn v30(id: u32) -> Build {
    Build::new(id, 2.0, 1.0).pin(4.0, 4.0).section(&[(0.0, 0.0), (3.0, 0.0), (3.0, 1.5), (0.0, 1.5)], true, false)
}

/// One row of a `Geometry` section with the cells given.
fn row(ix: u32, kind: &str, cells: &[(&str, Cell)]) -> Arc<Row> {
    let mut row = Row { ix: Some(ix), row_type: Some(Arc::from(kind)), ..Row::default() };
    for (name, cell) in cells {
        row.cells.insert(CellName::new(name), cell.clone());
    }
    Arc::new(row)
}

/// The closed rows of a path through `points`, the third point's `X` given as a formula.
fn closed_with(points: [(f64, f64); 4], third_x: Cell) -> Vec<Arc<Row>> {
    let mut rows = Vec::new();
    for (i, (x, y)) in points.iter().chain(points.first()).enumerate() {
        let ix = u32::try_from(i + 1).unwrap();
        let kind = if i == 0 { "MoveTo" } else { "LineTo" };
        let x_cell = if i == 2 { third_x.clone() } else { length(*x) };
        rows.push(row(ix, kind, &[("X", x_cell), ("Y", length(*y))]));
    }
    rows
}

/// A `User` section with one row `w` whose `Value` is `n`.
fn user_w(shape: &mut Shape, n: f64) {
    let mut section = Section::new("User", None);
    let mut row = Row { name: Some(Arc::from("w")), ..Row::default() };
    row.cells.insert(CellName::new("Value"), value(n));
    section.rows.push(Arc::new(row));
    Arc::make_mut(&mut shape.sheet).sections.push(Arc::new(section));
}

/// A `Connection` section with one row for each `(X, Y)` pair of cells.
fn connections(shape: &mut Shape, points: &[(Cell, Cell)]) {
    let mut section = Section::new("Connection", None);
    for (i, (x, y)) in points.iter().enumerate() {
        section.rows.push(row(u32::try_from(i + 1).unwrap(), "Connection", &[("X", x.clone()), ("Y", y.clone())]));
    }
    Arc::make_mut(&mut shape.sheet).sections.push(Arc::new(section));
}

fn group(id: u32, (w, h): (f64, f64), (x, y): (f64, f64), members: Vec<Shape>) -> Shape {
    let mut shape = Build::new(id, w, h).pin(x, y).build();
    shape.kind = ShapeType::Group;
    shape.children = diacraft_doc::ShapeList::from_vec(members.into_iter().map(Arc::new).collect());
    shape
}

/// A 1 by 1 inch square whose pin is at (`x`, `y`) in its parent.
fn square(id: u32, x: f64, y: f64) -> Shape {
    Build::new(id, 1.0, 1.0).pin(x, y).section(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)], true, false).build()
}

// ---- reading ----------------------------------------------------------------------------------------------------------------------

fn number_of(d: &Document, shape: &ShapeRef, name: &str) -> f64 {
    Resolver::new(d)
        .resolve(&SheetRef::Shape(shape.clone()), &CellAddr::direct(name))
        .and_then(|found| found.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()))
        .unwrap_or(0.0)
}

/// The place of the point `p` of shape `id`'s own frame on the page, through the poses of the groups it is in.
fn on_page(d: &Document, id: u32, p: (f64, f64)) -> (f64, f64) {
    let shape = at(d, id);
    (1..=shape.path.len()).rev().fold(p, |p, depth| {
        let level = ShapeRef { owner: shape.owner, path: shape.path[..depth].to_vec() };
        let pose = Pose {
            pin: (number_of(d, &level, "PinX"), number_of(d, &level, "PinY")),
            loc: (number_of(d, &level, "LocPinX"), number_of(d, &level, "LocPinY")),
            angle: number_of(d, &level, "Angle"),
            flip_x: number_of(d, &level, "FlipX") != 0.0,
            flip_y: number_of(d, &level, "FlipY") != 0.0,
        };
        pose.up(p)
    })
}

/// What shape `id` draws, as the points of every `Geometry` section on the page.
fn picture(d: &Document, id: u32) -> Vec<(f64, f64)> {
    let shape = at(d, id);
    let res = Resolver::new(d);
    let sheet = SheetRef::Shape(shape.clone());
    let size = Size::new(number_of(d, &shape, "Width"), number_of(d, &shape, "Height"));
    let mut out = Vec::new();
    let keys = res.effective_sections_within(&sheet, "Geometry", 64).and_then(std::result::Result::ok).unwrap_or_default();
    for key in keys {
        let Some(rows) = res.effective_rows(&sheet, &key) else { continue };
        let (geom, _) = diacraft_render::geom_rows(&rows);
        let path = build_path(&geom, size).unwrap();
        kurbo::flatten(path.elements().iter().copied(), 1.0e-4, |el| {
            if let PathEl::MoveTo(p) | PathEl::LineTo(p) = el {
                out.push(on_page(d, id, (p.x, p.y)));
            }
        });
    }
    out
}

fn same_picture(before: &[(f64, f64)], after: &[(f64, f64)]) {
    assert_eq!(before.len(), after.len(), "another number of points: {before:?} {after:?}");
    for (a, b) in before.iter().zip(after) {
        assert!(near(a.0, b.0) && near(a.1, b.1), "a point moved on the page: {before:?} {after:?}");
    }
}

fn frame(d: &Document, id: u32) -> (f64, f64, f64, f64) {
    (num(d, id, "Width"), num(d, id, "Height"), num(d, id, "PinX"), num(d, id, "PinY"))
}

#[track_caller]
fn assert_frame(d: &Document, id: u32, want: (f64, f64, f64, f64)) {
    let got = frame(d, id);
    let ok = near(got.0, want.0) && near(got.1, want.1) && near(got.2, want.2) && near(got.3, want.3);
    assert!(ok, "frame (width, height, pin x, pin y) of {id}: got {got:?}, want {want:?}");
}

fn update(s: &mut Session, ids: &[u32]) -> Json {
    run(s, COMMAND, json!({"ids": ids, "page": 1}))
}

/// The words a refused call is given, and nothing changed.
#[track_caller]
fn refused(s: &mut Session, ids: &[u32]) -> String {
    let before = snapshot(s);
    let error = s.execute(COMMAND, &json!({"ids": ids, "page": 1})).expect_err("the call should be refused");
    assert_eq!(snapshot(s), before, "a refusal changes nothing");
    error.to_string()
}

fn undo_label(s: &Session) -> Option<String> {
    s.history().and_then(|h| h.next_undo_label()).map(str::to_owned)
}

fn undo_steps(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

/// The reason the answer gives for leaving `id`.
#[track_caller]
fn why(answer: &Json, id: u32) -> String {
    let found = answer["skipped"].as_array().and_then(|list| list.iter().find(|e| e["id"].as_u64() == Some(u64::from(id))));
    found.unwrap_or_else(|| panic!("{id} is not in `skipped`: {answer}"))["why"].as_str().unwrap().to_owned()
}

// ----: a shape with paths --------------------------------------------------------------------------------------------

#[test]
fn v30_the_box_becomes_the_box_of_the_paths_and_the_drawing_stays_on_the_page() {
    let mut s = session_with(vec![v30(1).build()]);
    let before = picture(doc(&s), 1);
    let steps = undo_steps(&s);
    let answer = update(&mut s, &[1]);
    assert_eq!((answer["ids"].clone(), answer["skipped"].clone()), (json!([1]), json!([])), "{answer}");
    assert_frame(doc(&s), 1, (3.0, 1.5, 4.5, 4.25));
    // A pin in the middle stays in the middle.
    assert!(near(num(doc(&s), 1, "LocPinX"), 1.5) && near(num(doc(&s), 1, "LocPinY"), 0.75));
    same_picture(&before, &picture(doc(&s), 1));
    assert_eq!(undo_steps(&s), steps + 1);
    assert_eq!(undo_label(&s).as_deref(), Some("Update Alignment Box"));
    assert_eq!(check_session(&s), Ok(()));
    // Run again: the box fits, and there is no step.
    let answer = update(&mut s, &[1]);
    assert_eq!((answer["ids"].clone(), answer["unchanged"].clone()), (json!([]), json!([1])), "{answer}");
    assert_eq!(undo_steps(&s), steps + 1);
    run(&mut s, "edit.undo", json!({}));
    assert_frame(doc(&s), 1, (2.0, 1.0, 4.0, 4.0));
}

#[test]
fn v30_with_a_pin_given_by_formula_the_formula_stays_and_the_pin_in_the_middle_stays_there() {
    let shape = v30(1).cell("LocPinX", formula("Width*0.5", 1.0)).cell("LocPinY", formula("Height*0.5", 0.5)).build();
    let mut s = session_with(vec![shape]);
    update(&mut s, &[1]);
    assert_frame(doc(&s), 1, (3.0, 1.5, 4.5, 4.25));
    let d = doc(&s);
    let held = |name: &str| d.shape(&at(d, 1)).unwrap().sheet.cell(name).and_then(|c| c.formula.text().map(str::to_owned));
    assert_eq!((held("LocPinX").as_deref(), held("LocPinY").as_deref()), (Some("Width*0.5"), Some("Height*0.5")));
}

#[test]
fn v30_with_lock_calc_wh_is_refused_in_words() {
    let mut s = session_with(vec![v30(1).cell("LockCalcWH", value(1.0)).build()]);
    let words = refused(&mut s, &[1]);
    assert!(words.contains("LockCalcWH"), "{words}");
}

#[test]
fn v31_a_turned_shape_keeps_its_angle() {
    let mut s = session_with(vec![v30(1).angle_degrees(30.0).build()]);
    let before = picture(doc(&s), 1);
    update(&mut s, &[1]);
    let d = doc(&s);
    assert!(near(num(d, 1, "Angle").to_degrees(), 30.0));
    assert_frame(d, 1, (3.0, 1.5, 4.308_013, 4.466_506));
    same_picture(&before, &picture(d, 1));
}

#[test]
fn a_flipped_shape_keeps_its_flips_and_its_drawing() {
    let mut s = session_with(vec![v30(1).flip(true, false).angle_degrees(90.0).build()]);
    let before = picture(doc(&s), 1);
    update(&mut s, &[1]);
    assert_eq!((num(doc(&s), 1, "FlipX"), num(doc(&s), 1, "Width")), (1.0, 3.0));
    same_picture(&before, &picture(doc(&s), 1));
}

/// A path that starts left of the frame, a connection point held as numbers and one held by formulas of the box.
fn v32() -> Shape {
    let mut shape = Build::new(1, 2.0, 1.0).pin(4.0, 4.0).section(&[(-1.0, 0.0), (2.0, 0.0), (2.0, 1.0), (-1.0, 1.0)], true, false).build();
    connections(&mut shape, &[(length(1.0), length(0.5)), (formula("Width*1", 2.0), formula("Height*0.5", 0.5))]);
    shape
}

fn point_of(d: &Document, id: u32, row: u32) -> (f64, f64) {
    let res = Resolver::new(d);
    let sheet = SheetRef::Shape(at(d, id));
    let n = |name: &str| {
        let addr = CellAddr::in_row("Connection", None, diacraft_doc::RowKey::Ix(row), name);
        res.resolve(&sheet, &addr).and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number())).unwrap()
    };
    (n("X"), n("Y"))
}

#[test]
fn v32_the_rows_are_written_again_and_a_number_moves_with_the_corner_while_a_formula_follows_the_box() {
    let mut s = session_with(vec![v32()]);
    let before = picture(doc(&s), 1);
    let first_point = on_page(doc(&s), 1, point_of(doc(&s), 1, 1));
    update(&mut s, &[1]);
    let d = doc(&s);
    assert_frame(d, 1, (3.0, 1.0, 3.5, 4.0));
    let rows = crate::draw::shapes::edit::geometry(d, 1);
    let xs: Vec<f64> = rows.iter().map(|r| r.1).collect();
    assert!(
        near(xs.iter().copied().fold(f64::INFINITY, f64::min), 0.0) && near(xs.iter().copied().fold(f64::NEG_INFINITY, f64::max), 3.0),
        "{rows:?}"
    );
    same_picture(&before, &picture(d, 1));
    assert!(near(point_of(d, 1, 1).0, 2.0) && near(point_of(d, 1, 1).1, 0.5), "{:?}", point_of(d, 1, 1));
    let now = on_page(d, 1, point_of(d, 1, 1));
    assert!(near(now.0, first_point.0) && near(now.1, first_point.1), "the number's point stays on the page");
    assert!(near(point_of(d, 1, 2).0, 3.0), "the formula's point takes its place on the new right side");
}

#[test]
fn a_text_block_held_as_numbers_stays_and_one_held_by_formulas_follows_the_box() {
    let shape = v30(1).cell("TxtPinX", length(0.5)).cell("TxtPinY", formula("Height*0.5", 0.5)).build();
    let mut s = session_with(vec![shape]);
    update(&mut s, &[1]);
    let d = doc(&s);
    assert!(near(num(d, 1, "TxtPinX"), 0.5), "the corner does not move, so the number stays");
    assert!(near(num(d, 1, "TxtPinY"), 0.75), "Height*0.5 of the new box");
    let mut s = session_with(vec![{
        let mut shape = v32();
        Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("TxtPinX"), length(0.5));
        shape
    }]);
    update(&mut s, &[1]);
    assert!(near(num(doc(&s), 1, "TxtPinX"), 1.5), "the corner moved by -1, so the number moved by +1");
}

#[test]
fn a_glued_connector_stays_on_its_point_and_follows_the_shape() {
    let mut s = blank_session();
    let shape = v32();
    crate::draw::shapeops::shapeops::put(&mut s, vec![shape]);
    let other = drop_shape(&mut s, "rectangle", 9.0, 4.0);
    let wire = id_of(&run(&mut s, "connector.add", json!({"from": {"id": 1, "point": 1}, "to": {"id": other, "point": 1}, "page": 1})));
    let begin = |d: &Document| (num(d, wire, "BeginX"), num(d, wire, "BeginY"));
    let before = begin(doc(&s));
    update(&mut s, &[1]);
    let after = begin(doc(&s));
    assert!(near(before.0, after.0) && near(before.1, after.1), "{before:?} {after:?}");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn hidden_sections_are_left_out_of_the_box_unless_all_are_hidden() {
    let shape = v30(1).section(&[(0.0, 0.0), (8.0, 0.0)], false, true).section_flag(1, "NoShow", true).build();
    let mut s = session_with(vec![shape]);
    update(&mut s, &[1]);
    assert_frame(doc(&s), 1, (3.0, 1.5, 4.5, 4.25));
    // With every section hidden they all give the box.
    let shape = v30(1).section_flag(0, "NoShow", true).build();
    let mut s = session_with(vec![shape]);
    update(&mut s, &[1]);
    assert_frame(doc(&s), 1, (3.0, 1.5, 4.5, 4.25));
}

#[test]
fn a_row_given_by_a_formula_of_the_box_is_written_again_as_a_share_of_the_new_one() {
    let rows = closed_with([(0.0, 0.0), (3.0, 0.0), (3.0, 1.5), (0.0, 1.5)], formula("Width*1.5", 3.0));
    let shape = Build::new(1, 2.0, 1.0).pin(4.0, 4.0).raw_section(rows, false).build();
    let mut s = session_with(vec![shape]);
    let before = picture(doc(&s), 1);
    update(&mut s, &[1]);
    assert_frame(doc(&s), 1, (3.0, 1.5, 4.5, 4.25));
    same_picture(&before, &picture(doc(&s), 1));
}

#[test]
fn a_relative_row_stays_relative() {
    let rows = vec![
        row(1, "RelMoveTo", &[("X", value(0.0)), ("Y", value(0.0))]),
        row(2, "RelLineTo", &[("X", value(1.5)), ("Y", value(0.0))]),
        row(3, "RelLineTo", &[("X", value(1.5)), ("Y", value(1.5))]),
        row(4, "RelLineTo", &[("X", value(0.0)), ("Y", value(0.0))]),
    ];
    let mut s = session_with(vec![Build::new(1, 2.0, 1.0).pin(4.0, 4.0).raw_section(rows, false).build()]);
    let before = picture(doc(&s), 1);
    update(&mut s, &[1]);
    assert_frame(doc(&s), 1, (3.0, 1.5, 4.5, 4.25));
    same_picture(&before, &picture(doc(&s), 1));
    let kinds: Vec<String> = crate::draw::shapes::edit::geometry(doc(&s), 1).into_iter().map(|r| r.0).collect();
    assert_eq!(kinds, ["RelMoveTo", "RelLineTo", "RelLineTo", "RelLineTo"]);
}

// ---- V34: rows with formulas of their own --------------------------------------------------------------------------------------------

#[test]
fn v34_a_row_whose_formula_lands_where_it_must_is_left_and_the_command_goes_on() {
    let rows = closed_with([(0.0, 0.0), (3.0, 0.0), (3.0, 1.5), (0.0, 1.5)], formula("User.w", 3.0));
    let mut shape = Build::new(1, 2.0, 1.0).pin(4.0, 4.0).raw_section(rows, false).build();
    user_w(&mut shape, 3.0);
    let mut s = session_with(vec![shape]);
    let before = picture(doc(&s), 1);
    update(&mut s, &[1]);
    assert_frame(doc(&s), 1, (3.0, 1.5, 4.5, 4.25));
    same_picture(&before, &picture(doc(&s), 1));
    let d = doc(&s);
    let section = d.shape(&at(d, 1)).unwrap().sheet.sections.iter().find(|s| s.name.as_str() == "Geometry").unwrap();
    let third = section.rows.iter().find(|r| r.ix == Some(3)).unwrap();
    assert_eq!(third.cells.get(&CellName::new("X")).and_then(|c| c.formula.text()), Some("User.w"), "the formula is not overwritten");
}

#[test]
fn v34_a_row_whose_formula_would_move_the_point_leaves_the_shape_in_words() {
    let rows = closed_with([(-1.0, 0.0), (2.0, 0.0), (2.0, 1.0), (-1.0, 1.0)], formula("User.w", 2.0));
    let mut shape = Build::new(1, 2.0, 1.0).pin(4.0, 4.0).raw_section(rows, false).build();
    user_w(&mut shape, 2.0);
    let mut s = session_with(vec![shape]);
    let words = refused(&mut s, &[1]);
    assert!(words.contains("formulas"), "{words}");
}

#[test]
fn a_guard_keeps_the_box() {
    let shape = v30(1).cell("Width", Cell::with_formula("GUARD(2 in)", Some(Value::from_text("2"))).with_unit("IN")).build();
    let mut s = session_with(vec![shape]);
    let words = refused(&mut s, &[1]);
    assert!(words.contains("GUARD"), "{words}");
}

// ---- R49: what is left as it is -----------------------------------------------------------------------------------------------------

#[test]
fn a_one_d_shape_a_guide_a_picture_and_a_shape_with_no_path_are_each_left_in_words() {
    let mut s = blank_session();
    let line = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1, 1], [3, 2]]})));
    let mut guide = Build::new(20, 2.0, 1.0).pin(4.0, 4.0).section(&[(0.0, 0.0), (3.0, 1.0)], false, true).build();
    guide.kind = ShapeType::Guide;
    let mut picture = v30(21).build();
    picture.kind = ShapeType::Foreign;
    let bare = Build::new(22, 2.0, 1.0).pin(4.0, 4.0).build();
    crate::draw::shapeops::shapeops::put(&mut s, vec![guide, picture, bare]);
    for (id, word) in [(line, "1-D"), (20, "guide"), (21, "picture"), (22, "no path")] {
        let words = refused(&mut s, &[id]);
        assert!(words.contains(word), "{id}: {words}");
    }
    // Every one named is left: refused in the words of the first.
    let words = refused(&mut s, &[21, 20]);
    assert!(words.contains("picture") && !words.contains("guide"), "{words}");
}

/// Two shapes selected, the and a drawn line.
#[test]
fn v37_the_first_is_fitted_the_line_is_left_and_named_in_one_step() {
    let mut s = blank_session();
    crate::draw::shapeops::shapeops::put(&mut s, vec![v30(1).build()]);
    let line = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1, 1], [3, 2]]})));
    let before_line = frame(doc(&s), line);
    let steps = undo_steps(&s);
    let answer = update(&mut s, &[1, line]);
    assert_eq!(answer["ids"], json!([1]), "{answer}");
    assert!(why(&answer, line).contains("1-D"), "{answer}");
    assert_frame(doc(&s), 1, (3.0, 1.5, 4.5, 4.25));
    assert_eq!(frame(doc(&s), line), before_line);
    assert_eq!(undo_steps(&s), steps + 1);
}

#[test]
fn a_shape_on_a_locked_layer_is_passed_over_and_one_in_a_locked_group_is_left() {
    let mut s = blank_session();
    crate::draw::shapeops::shapeops::put(&mut s, vec![v30(1).build(), v30(2).pin(9.0, 4.0).build()]);
    run(&mut s, "layer.add", json!({"name": "Fixed"}));
    run(&mut s, "layer.assign", json!({"ids": [2], "layers": [0]}));
    run(&mut s, "layer.set", json!({"layer": 0, "lock": true}));
    let answer = update(&mut s, &[1, 2]);
    assert_eq!(answer["ids"], json!([1]), "{answer}");
    assert!(why(&answer, 2).contains("Fixed"), "{answer}");
    let words = refused(&mut s, &[2]);
    assert!(words.contains("Fixed") && words.contains("locked"), "{words}");

    let mut outer = group(5, (4.0, 2.0), (4.0, 4.0), vec![v30(6).pin(1.0, 0.5).build()]);
    Arc::make_mut(&mut outer.sheet).cells.insert(CellName::new("LockGroup"), value(1.0));
    let mut s = session_with(vec![outer]);
    let words = refused(&mut s, &[6]);
    assert!(words.contains("locked"), "{words}");
}

#[test]
fn a_bad_call_names_the_fault() {
    let mut s = session_with(vec![v30(1).build()]);
    assert!(s.execute(COMMAND, &json!({"ids": [9]})).is_err());
    assert!(s.execute(COMMAND, &json!({})).is_err());
    assert!(s.execute(COMMAND, &json!({"ids": [1], "page": 9})).is_err());
}

// ----: a group ------------------------------------------------------------------------------------------------------------

/// A group 4 by 1 inch with its pin at (4, 4) and members at (0.5, 0.5) and (5.5, 1.5) in the group.
fn v33() -> Shape {
    group(1, (4.0, 1.0), (4.0, 4.0), vec![square(2, 0.5, 0.5), square(3, 5.5, 1.5)])
}

#[test]
fn v33_a_group_takes_the_box_of_its_members_and_they_stay_on_the_page() {
    let mut s = session_with(vec![v33()]);
    let before: Vec<_> = [2, 3].map(|id| picture(doc(&s), id)).into();
    let steps = undo_steps(&s);
    update(&mut s, &[1]);
    assert_frame(doc(&s), 1, (6.0, 2.0, 5.0, 4.5));
    for (id, before) in [2, 3].into_iter().zip(&before) {
        same_picture(before, &picture(doc(&s), id));
    }
    assert_eq!(undo_steps(&s), steps + 1);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn v33_a_group_with_lock_calc_wh_is_refused() {
    let mut outer = v33();
    Arc::make_mut(&mut outer.sheet).cells.insert(CellName::new("LockCalcWH"), value(1.0));
    let mut s = session_with(vec![outer]);
    assert!(refused(&mut s, &[1]).contains("LockCalcWH"));
}

/// A group whose frame is its members' box already but whose own path sticks out: the box of both, which the refit of a group must not take back.
#[test]
fn a_group_whose_own_path_sticks_out_of_its_members_takes_the_box_of_both_and_keeps_it() {
    let mut outer = group(1, (2.0, 1.0), (4.0, 4.0), vec![square(2, 0.5, 0.5), square(3, 1.5, 0.5)]);
    let own = Build::new(1, 2.0, 1.0).section(&[(-1.0, 0.0), (2.0, 0.0), (2.0, 1.0), (-1.0, 1.0)], true, false).build();
    Arc::make_mut(&mut outer.sheet).sections = own.sheet.sections.clone();
    let mut s = session_with(vec![outer]);
    let before: Vec<_> = [2, 3].map(|id| picture(doc(&s), id)).into();
    let own_before = picture(doc(&s), 1);
    update(&mut s, &[1]);
    assert_frame(doc(&s), 1, (3.0, 1.0, 3.5, 4.0));
    for (id, before) in [2, 3].into_iter().zip(&before) {
        same_picture(before, &picture(doc(&s), id));
    }
    same_picture(&own_before, &picture(doc(&s), 1));
    let answer = update(&mut s, &[1]);
    assert_eq!(answer["unchanged"], json!([1]), "{answer}");
}

/// Members tied to the group's size keep their ties and their places. One member is untied first, so that a wider group scales the
/// other alone and the frame is left wider than what the two draw.
#[test]
fn a_group_made_by_the_command_whose_frame_a_person_set_is_fitted_and_its_members_keep_their_ties() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    let b = drop_shape(&mut s, "rectangle", 5.0, 3.0);
    let g = id_of(&run(&mut s, "shape.group", json!({"ids": [a, b]})));
    let fitted = frame(doc(&s), g);
    let numbers: Vec<Json> =
        ["PinX", "PinY", "Width", "Height"].map(|cell| json!({"cell": cell, "formula": format!("{}", num(doc(&s), b, cell))})).into();
    run(&mut s, "sheet.set_cells", json!({"id": b, "writes": numbers}));
    run(&mut s, "sheet.set_cells", json!({"id": g, "writes": [{"cell": "LocPinX", "formula": "1 in"}]}));
    run(&mut s, "sheet.set_cells", json!({"id": g, "writes": [{"cell": "Width", "formula": format!("{}", fitted.0 + 2.0)}]}));
    assert!(near(frame(doc(&s), g).0, fitted.0 + 2.0), "the width set is kept: {:?}", frame(doc(&s), g));
    let before: Vec<_> = [a, b].map(|id| picture(doc(&s), id)).into();
    update(&mut s, &[g]);
    for (id, before) in [a, b].into_iter().zip(&before) {
        same_picture(before, &picture(doc(&s), id));
    }
    let after = frame(doc(&s), g);
    assert!(near(after.0, fitted.0), "the width is the members' again: {after:?}");
    let d = doc(&s);
    let held = |name: &str| d.shape(&at(d, a)).unwrap().sheet.cell(name).and_then(|c| c.formula.text().map(str::to_owned));
    for name in ["PinX", "Width"] {
        assert!(held(name).is_some_and(|f| f.starts_with(&format!("Sheet.{g}!Width"))), "{name}: {:?}", held(name));
    }
    assert_eq!(check_session(&s), Ok(()));
}

/// A member is fitted on its own, and the group round it, which was the box of its members, fits them again.
#[test]
fn a_member_is_fitted_and_its_group_follows() {
    let member = v30(2).pin(1.0, 0.5).build();
    let outer = group(1, (2.0, 1.0), (4.0, 4.0), vec![member]);
    let mut s = session_with(vec![outer]);
    let before = picture(doc(&s), 2);
    update(&mut s, &[2]);
    assert!(near(num(doc(&s), 2, "Width"), 3.0) && near(num(doc(&s), 2, "Height"), 1.5));
    same_picture(&before, &picture(doc(&s), 2));
    assert!(near(num(doc(&s), 1, "Width"), 3.0) && near(num(doc(&s), 1, "Height"), 1.5), "the group is the box of its member");
    same_picture(&before, &picture(doc(&s), 2));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_group_and_its_member_named_together_fit_the_member_first_in_one_step() {
    let outer = group(1, (4.0, 3.0), (4.0, 4.0), vec![v30(2).pin(1.0, 0.5).build()]);
    let mut s = session_with(vec![outer]);
    let before = picture(doc(&s), 2);
    let steps = undo_steps(&s);
    let answer = update(&mut s, &[1, 2]);
    assert_eq!(answer["ids"], json!([1, 2]), "{answer}");
    assert_eq!(undo_steps(&s), steps + 1);
    same_picture(&before, &picture(doc(&s), 2));
    assert!(near(num(doc(&s), 1, "Width"), 3.0), "{}", num(doc(&s), 1, "Width"));
}

/// A path the control handle of the shape drags: the `UpdateAlignBox`.
fn v35(update_box: bool) -> (Session, u32) {
    let rows = vec![
        row(1, "MoveTo", &[("X", length(0.0)), ("Y", length(0.0))]),
        row(2, "LineTo", &[("X", formula("Width*1", 2.0)), ("Y", length(0.0))]),
        row(3, "LineTo", &[("X", length(2.0)), ("Y", length(1.0))]),
        row(4, "LineTo", &[("X", length(0.0)), ("Y", formula("Height*1", 1.0))]),
        row(5, "LineTo", &[("X", length(0.0)), ("Y", length(0.0))]),
    ];
    let shape = Build::new(1, 2.0, 1.0).pin(4.0, 4.0).raw_section(rows, false).build();
    let mut s = session_with(vec![shape]);
    run(&mut s, "sheet.add_section", json!({"id": 1, "section": "Controls"}));
    run(
        &mut s,
        "sheet.set_cells",
        json!({"id": 1, "writes": [
            {"cell": "Controls.Row_1.X", "formula": "2 in"},
            {"cell": "Controls.Row_1.Y", "formula": "1 in"},
            {"cell": "Geometry1.X3", "formula": "Controls.Row_1"},
            {"cell": "Geometry1.Y3", "formula": "Controls.Row_1.Y"},
            {"cell": "UpdateAlignBox", "formula": if update_box { "1" } else { "0" }},
        ]}),
    );
    (s, 1)
}

#[test]
fn v35_with_update_align_box_the_frame_is_fitted_when_the_handle_is_let_go_in_one_step() {
    let (mut s, id) = v35(true);
    let steps = undo_steps(&s);
    let handle = on_page(doc(&s), id, (3.0, 1.5));
    run(&mut s, "shape.move_control", json!({"id": id, "row": "Row_1", "dx": 1.0, "dy": 0.5}));
    let d = doc(&s);
    assert!(near(num(d, id, "Width"), 3.0) && near(num(d, id, "Height"), 1.5), "{:?}", frame(d, id));
    let rows = crate::draw::shapes::edit::geometry(d, id);
    assert!(near(rows[1].1, 2.0), "the corner that was at Width*1 is still 2 inches from the left: {rows:?}");
    let listed = run(&mut s, "shape.controls", json!({"id": id}));
    let at = (listed["handles"][0]["x"].as_f64().unwrap(), listed["handles"][0]["y"].as_f64().unwrap());
    assert!(near(at.0, handle.0) && near(at.1, handle.1), "the handle stays where it was let go: {at:?} {handle:?}");
    assert_eq!(undo_steps(&s), steps + 1);
    run(&mut s, "edit.undo", json!({}));
    let d = doc(&s);
    assert!(near(num(d, id, "Width"), 2.0) && near(num(d, id, "Height"), 1.0));
    assert!(near(crate::draw::shapes::edit::geometry(d, id)[2].1, 2.0), "the handle's old place");
}

#[test]
fn v35_without_update_align_box_the_frame_stays() {
    let (mut s, id) = v35(false);
    run(&mut s, "shape.move_control", json!({"id": id, "row": "Row_1", "dx": 1.0, "dy": 0.5}));
    assert!(near(num(doc(&s), id, "Width"), 2.0) && near(num(doc(&s), id, "Height"), 1.0));
}

#[test]
fn update_align_box_leaves_a_shape_the_command_would_leave_and_says_nothing() {
    let (mut s, id) = v35(true);
    run(&mut s, "sheet.set_cells", json!({"id": id, "writes": [{"cell": "LockCalcWH", "formula": "1"}]}));
    let answer = run(&mut s, "shape.move_control", json!({"id": id, "row": "Row_1", "dx": 1.0, "dy": 0.5}));
    assert_eq!(answer["changed"], json!(true), "{answer}");
    assert!(near(num(doc(&s), id, "Width"), 2.0));
    assert_eq!(check_session(&s), Ok(()));
}
