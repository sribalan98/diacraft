//! The shared editing of a shape's `Control` rows, its control handles.
//! `shape.controls` lists the handles of one shape and `shape.move_control` is the drag
//! of one, in one undo step. The fixtures are the Embellishments rows (Silt Chain's Length, Pebble Sill's Depth, Drift Knot's hidden Corner and the
//! four frames' Thickness) and synthetic shapes made with the ShapeSheet commands.
//!
//! **Observed and designed are kept apart.** (Silt Chain, the native Greek border construction) and (Pebble Sill, the native Button ornament construction) are
//! measured effects: the tests hold the height and the positive X movement the trials saw. Everything else a drag does here (the axis a behaviour locks, the formula a drag
//! writes so that the behaviour holds through a resize, the guard kept, the hidden handle refused) is DiaCraft's design on the clean rules, and the tests say so.

use diacraft_doc::{CellAddr, Owner, Resolver, RowKey, SectionKey, ShapeRef, SheetRef};
use diacraft_engine::draw::shape_frame;
use diacraft_engine::{EngineError, Session};
use serde_json::{Value, json};

use crate::{run, snapshot};

/// A millimetre in inches.
const MM: f64 = 1.0 / 25.4;

fn drawing() -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    s
}

/// The first page in millimetres at 1:1, as a metric stencil's drop wants it.
fn metric(s: &mut Session) {
    run(s, "page.scale", json!({"page": 1, "paper": 1, "paper_unit": "mm", "drawing": 1, "drawing_unit": "mm"}));
}

fn drop(s: &mut Session, master: &str, x: f64, y: f64) -> u32 {
    let answer = run(s, "shape.drop", json!({"master": master, "page": 1, "x": x, "y": y}));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

fn rectangle(s: &mut Session, x: f64, y: f64) -> u32 {
    drop(s, "rectangle", x, y)
}

fn at(s: &Session, id: u32) -> ShapeRef {
    s.document().unwrap().find_shape(Owner::Page(1), id).unwrap()
}

/// The number a cell of shape `id` holds, in the model's units (inches for a length).
fn number(s: &Session, id: u32, addr: &CellAddr) -> f64 {
    let doc = s.document().unwrap();
    let res = Resolver::new(doc);
    res.resolve(&SheetRef::Shape(at(s, id)), addr).unwrap().value.cell.unwrap().value.as_ref().unwrap().number().unwrap()
}

fn control(s: &Session, id: u32, row: &str, cell: &str) -> f64 {
    number(s, id, &CellAddr::in_row("Control", None, RowKey::name(row), cell))
}

fn cell(s: &Session, id: u32, name: &str) -> f64 {
    number(s, id, &CellAddr::direct(name))
}

fn formula(s: &mut Session, id: u32, reference: &str) -> String {
    run(s, "sheet.cell", json!({"id": id, "page": 1, "cell": reference}))["formula"].as_str().unwrap().to_owned()
}

fn listing(s: &mut Session, id: u32) -> Value {
    run(s, "shape.controls", json!({"id": id}))
}

/// The handle of row `row` (its name) in a listing.
fn handle<'a>(list: &'a Value, row: &str) -> &'a Value {
    list["handles"].as_array().unwrap().iter().find(|h| h["row"] == row).unwrap_or_else(|| panic!("no row {row} in {list}"))
}

fn page_at(h: &Value) -> (f64, f64) {
    (h["x"].as_f64().unwrap(), h["y"].as_f64().unwrap())
}

fn undo_steps(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

fn refused(s: &mut Session, command: &str, params: Value) -> String {
    match s.execute(command, &params).expect_err("the call is refused") {
        EngineError::BadParams { msg, .. } | EngineError::Failed { msg, .. } => msg,
        other => panic!("expected a refusal in words, got {other:?}"),
    }
}

/// Every number of every `Geometry` row of the shape `id` and of its members (two levels down), as the resolver gives them: what a reshape changes and an undo
/// puts back.
fn geometry(s: &Session, id: u32) -> Vec<f64> {
    fn of(doc: &diacraft_doc::Document, res: &Resolver<'_>, at: &ShapeRef, depth: usize, out: &mut Vec<f64>) {
        let sheet = SheetRef::Shape(at.clone());
        for ix in 0..16 {
            let Some(rows) = res.effective_rows(&sheet, &SectionKey::new("Geometry", Some(ix))) else { continue };
            for row in rows {
                for (_, found) in &row.cells {
                    if let Some(n) = found.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number) {
                        out.push(n);
                    }
                }
            }
        }
        if depth < 2
            && let Some(shape) = doc.shape(at)
        {
            for k in 0..shape.children.len() {
                of(doc, res, &at.child(u32::try_from(k).unwrap()), depth + 1, out);
            }
        }
    }
    let doc = s.document().unwrap();
    let res = Resolver::new(doc);
    let mut out = Vec::new();
    of(doc, &res, &at(s, id), 0, &mut out);
    out
}

/// A rectangle 2 inches wide and 1 high at (4, 4) with one control row `Row_1` at local (`x`, `y`) and the behaviours `xcon`, `ycon`. → the shape.
fn with_control(s: &mut Session, (x, y): (f64, f64), (xcon, ycon): (u32, u32)) -> u32 {
    let id = rectangle(s, 4.0, 4.0);
    run(s, "shape.resize", json!({"id": id, "x": 3.0, "y": 3.5, "width": 2.0, "height": 1.0}));
    let added = run(s, "sheet.add_section", json!({"id": id, "section": "Controls"}));
    assert!(added["rows"].to_string().contains("Row_1"), "the new section's row is Row_1: {added}");
    run(
        s,
        "sheet.set_cells",
        json!({"id": id, "writes": [
            {"cell": "Controls.Row_1.X", "formula": format!("{x} in")},
            {"cell": "Controls.Row_1.Y", "formula": format!("{y} in")},
            {"cell": "Controls.Row_1.XCon", "formula": xcon.to_string()},
            {"cell": "Controls.Row_1.YCon", "formula": ycon.to_string()},
            {"cell": "Controls.Row_1.CanGlue", "formula": "1"},
            {"cell": "Controls.Row_1.Prompt", "formula": "Pull here"},
        ]}),
    );
    id
}

// ---- the listing ----------------------------------------------------------------------------------------------------------------------------

#[test]
#[expect(clippy::cast_precision_loss, reason = "the seven ornament rows are indexed below seven, exact in f64")]
fn the_listing_gives_each_ornament_row_its_place_axes_glue_tip_and_visibility() {
    let mut s = drawing();
    metric(&mut s);
    // (master, row, tip, visible): the table read on the rows (XCon 2; YCon 1, or 6 for the hidden Corner).
    let rows = [
        ("embellishments.silt-chain", "Length", "Border length", true),
        ("embellishments.pebble-sill", "Depth", "Plinth depth", true),
        ("embellishments.drift-knot", "Corner", "Corner size", false),
        ("embellishments.dune-keystone", "Thickness", "Frame thickness", true),
        ("embellishments.vellum-turn", "Thickness", "Frame thickness", true),
        ("embellishments.frost-panes", "Thickness", "Frame thickness", true),
        ("embellishments.ink-comb", "Thickness", "Frame thickness", true),
    ];
    for (k, (master, row, tip, visible)) in rows.into_iter().enumerate() {
        let id = drop(&mut s, master, 60.0 + 10.0 * k as f64, 60.0 + 10.0 * k as f64);
        let list = listing(&mut s, id);
        assert_eq!(list["shown"], true, "{master}: NoCtlHandles is 0");
        let handles = list["handles"].as_array().unwrap();
        assert_eq!(handles.len(), 1, "{master}: one control row: {list}");
        let h = handle(&list, row);
        assert_eq!(h["index"], 0);
        assert_eq!(h["visible"], visible, "{master}: {h}");
        assert_eq!(h["x_behavior"], 2, "{master}");
        assert_eq!(h["y_behavior"], if visible { 1 } else { 6 }, "{master}");
        // XCon 2 drags along x; YCon 1 (and 6, which is 1 hidden) holds y.
        assert_eq!((h["drag_x"].as_bool(), h["drag_y"].as_bool()), (Some(true), Some(false)), "{master}");
        assert_eq!(h["can_glue"], true, "{master}");
        assert_eq!(h["tip"], tip, "{master}");
        // The handle is on the bottom edge of the shape's box, at its X from the left (the shape is not turned): its page place is the frame's corner plus X.
        let frame = shape_frame(s.document().unwrap(), 1, id).unwrap();
        let x = control(&s, id, row, "X");
        let (px, py) = page_at(h);
        assert!((px - (frame.x + x)).abs() < 1e-9 && (py - frame.y).abs() < 1e-9, "{master}: {h} against {frame:?} and X {x}");
        assert!((h["local_x"].as_f64().unwrap() - x).abs() < 1e-12);
    }
    // A plain rectangle has no control rows.
    let plain = rectangle(&mut s, 30.0, 30.0);
    assert_eq!(listing(&mut s, plain)["handles"], json!([]));
}

#[test]
fn ctrl_v3_a_hidden_behaviour_lists_the_handle_as_hidden_and_eleven_reads_as_nought() {
    let mut s = drawing();
    for (code, visible, drag_x) in [
        (0, true, true),
        (1, true, false),
        (2, true, true),
        (4, true, true),
        (5, false, true),
        (6, false, false),
        (7, false, true),
        (9, false, true),
        (11, true, true),
    ] {
        let id = with_control(&mut s, (0.5, 0.25), (code, 0));
        let h = listing(&mut s, id)["handles"][0].clone();
        assert_eq!(h["visible"], visible, "XCon {code}: {h}");
        assert_eq!(h["drag_x"], drag_x, "XCon {code}: {h}");
        assert_eq!(h["x_behavior"], code, "XCon {code} is told as it is held");
        assert_eq!(h["tip"], "Pull here");
    }
}

#[test]
fn x_controls_v2_a_handle_far_past_any_page_is_listed_hidden_and_not_dragged() {
    let mut s = drawing();
    let id = with_control(&mut s, (0.5, 0.25), (0, 0));
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "Controls.Row_1.X", "formula": "1E295"}));
    let h = listing(&mut s, id)["handles"][0].clone();
    assert_eq!(h["visible"], false, "{h}");
    let words = refused(&mut s, "shape.move_control", json!({"id": id, "row": "Row_1", "dx": 0.1, "dy": 0}));
    assert!(words.contains("Row_1"), "{words}");
}

/// The cell is put in a copy of the drawing, as a file would hold it, and the engine's own functions are asked: the ones the commands and the window go through.
#[test]
fn noctlhandles_v1_a_shape_that_hides_its_handles_shows_none_and_refuses_a_drag() {
    use diacraft_doc::{CellEdit, WriteOrigin};
    use diacraft_engine::draw::controls::{RowAsk, To, controls_of, move_control};
    let mut s = drawing();
    let id = with_control(&mut s, (0.5, 0.25), (0, 0));
    let mut doc = s.document().unwrap().clone();
    assert!(controls_of(&doc, 1, id).unwrap().shown);
    let sheet = SheetRef::Shape(at(&s, id));
    doc.write_cell(&sheet, &CellAddr::direct("NoCtlHandles"), CellEdit::Value(diacraft_doc::Value::from_text("1")), WriteOrigin::Automation).unwrap();
    assert!(!controls_of(&doc, 1, id).unwrap().shown);
    let before = doc.clone();
    let problem = move_control(&mut doc, 1, id, &RowAsk::Name("Row_1".into()), To::By((0.1, 0.1))).expect_err("refused");
    assert!(problem.message.contains("NoCtlHandles"), "{}", problem.message);
    assert_eq!(doc, before, "a refusal changes nothing");
}

// ---- the measured effects (observed) ---------------------------------------------------------------------------------------------------------

/// Observed, the metric Greek border trial; Silt Chain is DiaCraft's native construction of that master: a drag of top H1 by the request (+0.213, +0.142) inches
/// raises the outer height from 17.5 to about 24.1 mm though the ordinary resize keeps the height, moves local H1 X and widens member 1 by about 0.064 inch. The other
/// instance is untouched, and one undo puts the shape back. This goes through the drag (`shape.move_control`), apart from the direct edit of the Length cell below.
#[test]
fn ch_v7_dragging_silt_chain_length_raises_its_height_in_one_undo_step() {
    let mut s = drawing();
    metric(&mut s);
    let dragged = drop(&mut s, "embellishments.silt-chain", 80.0, 80.0);
    let untouched = drop(&mut s, "embellishments.silt-chain", 80.0, 140.0);
    let readings = |s: &Session, id: u32| {
        let doc = s.document().unwrap();
        let member = at(s, id).child(0);
        let width = Resolver::new(doc)
            .resolve(&SheetRef::Shape(member), &CellAddr::direct("Width"))
            .unwrap()
            .value
            .cell
            .unwrap()
            .value
            .as_ref()
            .unwrap()
            .number()
            .unwrap();
        (shape_frame(doc, 1, id).unwrap().height, width, control(s, id, "Length", "X"))
    };
    let before = readings(&s, dragged);
    assert!((before.0 / MM - 17.5).abs() < 1e-6, "{before:?}");
    assert_eq!(readings(&s, untouched), before);
    let document = s.document().cloned();
    let steps = undo_steps(&s);
    let answer = run(&mut s, "shape.move_control", json!({"id": dragged, "row": "Length", "dx": 0.213, "dy": 0.142}));
    assert_eq!(answer["changed"], true, "{answer}");
    assert_eq!(answer["law"], "embellishments.silt-chain", "the master's own construction answers the drag: {answer}");
    let after = readings(&s, dragged);
    assert!((after.0 / MM - 24.1).abs() < 0.2, "height {} mm", after.0 / MM);
    assert!(after.2 > before.2, "H1 X moves: {before:?} -> {after:?}");
    assert!((after.1 - before.1 - 0.064).abs() < 0.003, "member 1 is wider by about 0.064 in: {before:?} -> {after:?}");
    assert_eq!(readings(&s, untouched), before, "the other instance is untouched");
    assert_eq!(undo_steps(&s), steps + 1, "one undo step");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(s.document().cloned(), document, "one undo puts the drawing back");
}

/// The direct edit of the Length cell is another operation: a typed X changes the run and asks no change of height (the model, kept apart).
#[test]
fn a_typed_silt_chain_length_changes_no_height() {
    let mut s = drawing();
    metric(&mut s);
    let id = drop(&mut s, "embellishments.silt-chain", 80.0, 80.0);
    let height = shape_frame(s.document().unwrap(), 1, id).unwrap().height;
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "Controls.Length.X", "formula": "20 mm"}));
    assert!((control(&s, id, "Length", "X") / MM - 20.0).abs() < 1e-6);
    assert!((shape_frame(s.document().unwrap(), 1, id).unwrap().height - height).abs() < 1e-12);
}

/// Observed for the Button ornament; Pebble Sill is its native construction: a small positive-x, positive-y request moves top H1 X up from 1.0 mm. The
/// visual relief is not asserted (it was not measured). DiaCraft's drag moves X by the request's local x and holds y (YCon 1): design.
#[test]
fn ch_v8_a_positive_drag_of_pebble_sill_depth_moves_h1_x_up_from_one_millimetre() {
    let mut s = drawing();
    metric(&mut s);
    let id = drop(&mut s, "embellishments.pebble-sill", 50.0, 50.0);
    assert!((control(&s, id, "Depth", "X") / MM - 1.0).abs() < 1e-6);
    let y = control(&s, id, "Depth", "Y");
    run(&mut s, "shape.move_control", json!({"id": id, "row": "Depth", "dx": 0.4 * MM, "dy": 0.27 * MM}));
    let x = control(&s, id, "Depth", "X") / MM;
    assert!(x > 1.0, "positive H1 X movement: {x} mm");
    assert!((x - 1.4).abs() < 1e-6, "designed: X takes the request's local x exactly: {x} mm");
    assert!((control(&s, id, "Depth", "Y") - y).abs() < 1e-12, "YCon 1 holds y");
}

// ---- the designed effects on the fixtures --------------------------------------------------------------------------------------------------

/// Pebble Sill's Depth set to 0.07 W (0.7 mm) makes the plinth shallower. Here the drag makes the edit (one undo step), the second instance
/// is untouched, and one undo puts every geometry row back.
#[test]
fn a_drag_of_pebble_sill_depth_reshapes_it_in_one_undo_step_and_undo_puts_it_back() {
    let mut s = drawing();
    metric(&mut s);
    let id = drop(&mut s, "embellishments.pebble-sill", 50.0, 50.0);
    let other = drop(&mut s, "embellishments.pebble-sill", 80.0, 50.0);
    let (shape, untouched) = (geometry(&s, id), geometry(&s, other));
    let document = s.document().cloned();
    let steps = undo_steps(&s);
    let h = handle(&listing(&mut s, id), "Depth").clone();
    let (px, py) = page_at(&h);
    // To 0.7 mm along x, and a little up, which YCon 1 holds.
    let answer = run(&mut s, "shape.move_control", json!({"id": id, "row": 0, "x": px - 0.3 * MM, "y": py + 0.2 * MM}));
    assert_eq!(answer["law"], Value::Null, "Pebble Sill has no law of its own: the generic drag");
    assert!((control(&s, id, "Depth", "X") / MM - 0.7).abs() < 1e-6);
    assert_eq!(control(&s, id, "Depth", "Y"), 0.0);
    assert_ne!(geometry(&s, id), shape, "the plinth is reshaped");
    assert_eq!(geometry(&s, other), untouched, "the other instance is untouched");
    assert_eq!(undo_steps(&s), steps + 1);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(geometry(&s, id), shape);
    assert_eq!(s.document().cloned(), document);
}

/// The four frames with a Thickness row (owner-approved composition: no thickness law was measured): a drag moves X along x by the request, holds y, changes
/// the frame, and is one undo step.
#[test]
fn the_four_thickness_handles_drag_along_x_and_change_the_frame() {
    for master in ["embellishments.dune-keystone", "embellishments.vellum-turn", "embellishments.frost-panes", "embellishments.ink-comb"] {
        let mut s = drawing();
        metric(&mut s);
        let id = drop(&mut s, master, 120.0, 150.0);
        let (x, y, shape) = (control(&s, id, "Thickness", "X"), control(&s, id, "Thickness", "Y"), geometry(&s, id));
        let steps = undo_steps(&s);
        run(&mut s, "shape.move_control", json!({"id": id, "row": "Thickness", "dx": 2.0 * MM, "dy": 1.0 * MM}));
        assert!((control(&s, id, "Thickness", "X") - x - 2.0 * MM).abs() < 1e-9, "{master}");
        assert_eq!(control(&s, id, "Thickness", "Y"), y, "{master}");
        assert_ne!(geometry(&s, id), shape, "{master}: the border changes");
        assert_eq!(undo_steps(&s), steps + 1, "{master}");
    }
}

/// Drift Knot's Corner is hidden (YCon 6): no drag reaches it, in words, and nothing changes. The typed edit of the sheet still turns the knot.
#[test]
fn the_hidden_drift_knot_corner_is_refused_and_changes_nothing() {
    let mut s = drawing();
    metric(&mut s);
    let id = drop(&mut s, "embellishments.drift-knot", 50.0, 50.0);
    let before = snapshot(&s);
    let words = refused(&mut s, "shape.move_control", json!({"id": id, "row": "Corner", "dx": 1.0 * MM, "dy": 0}));
    assert!(words.contains("hidden"), "{words}");
    assert_eq!(snapshot(&s), before);
}

// ---- on synthetic rows (designed) ---------------------------------------------------------------------------------------------------------

/// After a drag: the drag writes the place so that the row's behaviour holds when the shape is resized. Proportional (0) is a share of the width, 2 a distance from
/// the left, 3 from the middle and 4 from the right; a resize from 2 to 4 inches wide then gives 1, 0.5, 2.5 and 3.5 for a handle dragged to 0.5, 0.5, 1.5 and 1.5.
#[test]
fn ctrl_v2_a_dragged_handle_keeps_its_behaviour_through_a_resize() {
    for (xcon, to, want_formula, after) in
        [(0, 0.5, "Width*0.25", 1.0), (2, 0.5, "0.5 in", 0.5), (3, 1.5, "Width*0.5+0.5 in", 2.5), (4, 1.5, "Width-0.5 in", 3.5)]
    {
        let mut s = drawing();
        let id = with_control(&mut s, (0.2, 0.25), (xcon, 1));
        let (px, py) = page_at(&listing(&mut s, id)["handles"][0]);
        run(&mut s, "shape.move_control", json!({"id": id, "row": "Row_1", "x": px + (to - 0.2), "y": py}));
        assert!((control(&s, id, "Row_1", "X") - to).abs() < 1e-9, "XCon {xcon}");
        assert_eq!(formula(&mut s, id, "Controls.Row_1.X"), want_formula, "XCon {xcon}");
        run(&mut s, "shape.resize", json!({"id": id, "x": 3.0, "y": 3.5, "width": 4.0, "height": 1.0}));
        assert!((control(&s, id, "Row_1", "X") - after).abs() < 1e-9, "XCon {xcon}: {}", control(&s, id, "Row_1", "X"));
    }
}

/// The same table for y against the bottom and the top: a proportional y is a share of the height.
#[test]
fn ctrl_r3_a_dragged_y_is_written_by_its_own_behaviour() {
    let mut s = drawing();
    let id = with_control(&mut s, (0.5, 0.25), (1, 0));
    run(&mut s, "shape.move_control", json!({"id": id, "row": "Row_1", "dx": 0.3, "dy": 0.5}));
    assert!((control(&s, id, "Row_1", "X") - 0.5).abs() < 1e-12, "XCon 1 holds x");
    assert!((control(&s, id, "Row_1", "Y") - 0.75).abs() < 1e-9);
    assert_eq!(formula(&mut s, id, "Controls.Row_1.Y"), "Height*0.75");
}

/// A handle whose two axes are locked (1 and 1) is shown and moves nowhere: the drag changes nothing and makes no undo step.
#[test]
fn a_handle_locked_on_both_axes_moves_nowhere_and_makes_no_step() {
    let mut s = drawing();
    let id = with_control(&mut s, (0.5, 0.25), (1, 1));
    let (document, steps, revision) = (s.document().cloned(), undo_steps(&s), s.revision());
    let answer = run(&mut s, "shape.move_control", json!({"id": id, "row": "Row_1", "dx": 0.3, "dy": 0.2}));
    assert_eq!(answer["changed"], false, "{answer}");
    assert_eq!((s.document().cloned(), undo_steps(&s), s.revision()), (document, steps, revision), "no change, no undo step, no new revision");
}

/// A guarded X stays (a drag is a drawing write, which a guard stops); the free y still moves, and the answer names the guarded cell.
#[test]
fn a_guarded_axis_stays_and_the_other_moves() {
    let mut s = drawing();
    let id = with_control(&mut s, (0.5, 0.25), (0, 0));
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "Controls.Row_1.X", "formula": "GUARD(0.5 in)"}));
    let answer = run(&mut s, "shape.move_control", json!({"id": id, "row": "Row_1", "dx": 0.3, "dy": 0.25}));
    assert_eq!(answer["guarded"], json!(["X"]), "{answer}");
    assert!((control(&s, id, "Row_1", "X") - 0.5).abs() < 1e-12);
    assert_eq!(formula(&mut s, id, "Controls.Row_1.X"), "GUARD(0.5 in)");
    assert!((control(&s, id, "Row_1", "Y") - 0.5).abs() < 1e-9);
}

/// A formula that `BOUND` keeps is kept, and only its value is written: the drag past the bound stops at it.
#[test]
fn a_bound_x_keeps_its_bound_and_stops_at_it() {
    let mut s = drawing();
    let id = with_control(&mut s, (0.5, 0.25), (2, 1));
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "Controls.Row_1.X", "formula": "BOUND(0.5 in,0,FALSE,0.25 in,1 in)"}));
    run(&mut s, "shape.move_control", json!({"id": id, "row": "Row_1", "dx": 1.0, "dy": 0}));
    assert!(formula(&mut s, id, "Controls.Row_1.X").starts_with("BOUND("), "the bound stays");
    assert!((control(&s, id, "Row_1", "X") - 1.0).abs() < 1e-9, "stopped at 1 inch: {}", control(&s, id, "Row_1", "X"));
}

/// Turns go through the shape's pose: a shape turned a quarter to the left has its own x axis up the page, so the handle stands above the corner, and a drag up the page
/// moves X.
#[test]
fn a_turned_shape_s_handle_is_where_the_turn_puts_it_and_a_drag_works_in_its_own_frame() {
    let mut s = drawing();
    let id = with_control(&mut s, (0.5, 0.0), (2, 1));
    run(&mut s, "shape.rotate", json!({"ids": [id], "by": 90}));
    let corners = diacraft_engine::draw::shape_corners(s.document().unwrap(), 1, id).unwrap();
    let (px, py) = page_at(&listing(&mut s, id)["handles"][0]);
    let (c0, c1) = (corners[0], corners[1]);
    // Half an inch from the corner at (0, 0) of its frame, along its x axis, which now runs up the page.
    assert!((px - c0.0).abs() < 1e-9 && (py - (c0.1 + 0.5)).abs() < 1e-9, "({px}, {py}) against {c0:?} {c1:?}");
    run(&mut s, "shape.move_control", json!({"id": id, "row": "Row_1", "dx": 0.3, "dy": 0.25}));
    assert!((control(&s, id, "Row_1", "X") - 0.75).abs() < 1e-9, "the page's y is the shape's x: {}", control(&s, id, "Row_1", "X"));
    assert_eq!(control(&s, id, "Row_1", "Y"), 0.0);
}

/// The drawing scale: commands take paper inches on the page and the cells hold drawing units. At 1 paper inch to 2 drawing inches a drag of half a paper inch moves X by
/// one drawing inch.
#[test]
fn a_drawing_scale_turns_paper_inches_into_the_shape_s_units() {
    let mut s = drawing();
    run(&mut s, "page.scale", json!({"page": 1, "paper": 1, "paper_unit": "in", "drawing": 2, "drawing_unit": "in"}));
    let id = rectangle(&mut s, 2.0, 2.0);
    run(&mut s, "sheet.add_section", json!({"id": id, "section": "Controls"}));
    run(
        &mut s,
        "sheet.set_cells",
        json!({"id": id, "writes": [{"cell": "Controls.Row_1.XCon", "formula": "2"}, {"cell": "Controls.Row_1.YCon", "formula": "1"}]}),
    );
    let frame = shape_frame(s.document().unwrap(), 1, id).unwrap();
    let (px, py) = page_at(&listing(&mut s, id)["handles"][0]);
    assert!((px - frame.x / 2.0).abs() < 1e-9 && (py - frame.y / 2.0).abs() < 1e-9, "({px}, {py}) against {frame:?}");
    run(&mut s, "shape.move_control", json!({"id": id, "row": "Row_1", "dx": 0.5, "dy": 0}));
    assert!((control(&s, id, "Row_1", "X") - 1.0).abs() < 1e-9);
}

/// A shape on a locked layer is refused in words that name the layer, and nothing changes.
#[test]
fn a_shape_on_a_locked_layer_is_refused() {
    let mut s = drawing();
    let id = with_control(&mut s, (0.5, 0.25), (0, 0));
    run(&mut s, "layer.add", json!({"name": "Fixed"}));
    run(&mut s, "layer.assign", json!({"ids": [id], "layers": [0]}));
    run(&mut s, "layer.set", json!({"layer": 0, "lock": true}));
    let before = snapshot(&s);
    let words = refused(&mut s, "shape.move_control", json!({"id": id, "row": "Row_1", "dx": 0.1, "dy": 0.1}));
    assert!(words.contains("Fixed"), "{words}");
    assert_eq!(snapshot(&s), before);
}

/// Synthetic, selected member: a group whose member 1 has a handle that its text pin follows. The drag of the member's handle moves the member's label and
/// leaves the group where it is; a move of the member translates it and leaves its local handle where it was (motion only). The group's own listing has none of the
/// member's rows (a member row belongs to the member).
#[test]
fn ch_v11_a_member_s_handle_moves_its_label_and_not_the_group() {
    let mut s = drawing();
    let a = with_control(&mut s, (0.5, 0.5), (0, 0));
    run(
        &mut s,
        "sheet.set_cells",
        json!({"id": a, "writes": [{"cell": "TxtPinX", "formula": "Controls.Row_1"}, {"cell": "TxtPinY", "formula": "Controls.Row_1.Y"}]}),
    );
    let b = rectangle(&mut s, 8.0, 4.0);
    let group = u32::try_from(run(&mut s, "shape.group", json!({"ids": [a, b]}))["id"].as_u64().unwrap()).unwrap();
    assert_eq!(listing(&mut s, group)["handles"], json!([]), "the group's own rows only");
    let (pin, text) = ((cell(&s, group, "PinX"), cell(&s, group, "PinY")), cell(&s, a, "TxtPinX"));
    run(&mut s, "shape.move_control", json!({"id": a, "row": "Row_1", "dx": 0.4, "dy": 0.0}));
    assert!((cell(&s, a, "TxtPinX") - text - 0.4).abs() < 1e-9, "the member's label follows its handle");
    assert_eq!((cell(&s, group, "PinX"), cell(&s, group, "PinY")), pin, "the group stays");
    // The member's place on the page: a move refits the group round it, so its pin in the group's frame may not change.
    let corner = |s: &Session| diacraft_engine::draw::shape_corners(s.document().unwrap(), 1, a).unwrap()[0];
    let (x, member_at) = (control(&s, a, "Row_1", "X"), corner(&s));
    run(&mut s, "shape.move", json!({"ids": [a], "dx": 0.5, "dy": 0}));
    assert!((corner(&s).0 - member_at.0 - 0.5).abs() < 1e-9, "the member moved on the page");
    assert!((control(&s, a, "Row_1", "X") - x).abs() < 1e-12, "motion only: its local handle is where it was");
}

/// Synthetic label resizing in the direction: two equal shapes whose text width is the width less twice the handle's X. Dragging the handle of one to
/// the right makes its label narrower than its starting width; the untouched one is the baseline.
#[test]
fn ch_v9_a_dragged_label_is_narrower_than_the_untouched_baseline() {
    let mut s = drawing();
    let one = with_control(&mut s, (0.1, 0.5), (0, 1));
    let two = with_control(&mut s, (0.1, 0.5), (0, 1));
    for id in [one, two] {
        run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "TxtWidth", "formula": "Width-2*Controls.Row_1"}));
    }
    let start = cell(&s, one, "TxtWidth");
    assert_eq!(cell(&s, two, "TxtWidth"), start);
    run(&mut s, "shape.move_control", json!({"id": one, "row": "Row_1", "dx": 0.048, "dy": 0.032}));
    assert!(cell(&s, one, "TxtWidth") < start, "narrower: {} against {start}", cell(&s, one, "TxtWidth"));
    assert_eq!(cell(&s, two, "TxtWidth"), start, "the baseline is untouched");
}

// ---- the calls ----------------------------------------------------------------------------------------------------------------------------------

/// A place and a distance name one drag; a row by its name (any case) or its place from 0; and the wrong calls are refused in words with nothing changed.
#[test]
fn a_place_and_a_distance_are_one_drag_and_wrong_calls_are_refused() {
    let mut s = drawing();
    let id = with_control(&mut s, (0.5, 0.25), (0, 0));
    let (px, py) = page_at(&listing(&mut s, id)["handles"][0]);
    let by = run(&mut s, "shape.move_control", json!({"id": id, "row": "row_1", "dx": 0.25, "dy": 0.125}));
    run(&mut s, "edit.undo", json!({}));
    let to = run(&mut s, "shape.move_control", json!({"id": id, "row": 0, "x": px + 0.25, "y": py + 0.125}));
    assert_eq!(by, to);
    assert!((to["local_x"].as_f64().unwrap() - 0.75).abs() < 1e-9 && (to["local_y"].as_f64().unwrap() - 0.375).abs() < 1e-9, "{to}");
    let before = snapshot(&s);
    for (params, says) in [
        (json!({"id": id, "row": "Row_1"}), "x and y"),
        (json!({"id": id, "row": "Row_1", "x": 1, "y": 1, "dx": 0.1, "dy": 0.1}), "not both"),
        (json!({"id": id, "row": "Row_9", "dx": 0.1, "dy": 0.1}), "Row_9"),
        (json!({"id": id, "row": 3, "dx": 0.1, "dy": 0.1}), "3"),
        (json!({"id": id, "dx": 0.1, "dy": 0.1}), "row"),
        (json!({"id": id, "row": "Row_1", "dx": 1e300, "dy": 0.1}), "dx"),
        (json!({"id": 999, "row": "Row_1", "dx": 0.1, "dy": 0.1}), "999"),
    ] {
        let words = refused(&mut s, "shape.move_control", params.clone());
        assert!(words.contains(says), "{params}: {words}");
    }
    assert_eq!(snapshot(&s), before);
}
