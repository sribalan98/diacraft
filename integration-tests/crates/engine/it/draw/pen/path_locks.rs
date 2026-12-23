//! What a lock, a `GUARD` and a formula that names a row hold for every command that edits a drawn path (
//! `shapes.md`), through `Session::execute` as the window, the control channel and MCP call them.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Row, Value};
use diacraft_engine::Session;
use diacraft_engine::draw::pen::continuable;
use serde_json::{Value as Json, json};

use crate::draw::pen::draw_tools::{kinds, near_p, num_of, on_page};
use crate::draw::shapeops::shapeops::{Build, session_with};
use crate::draw::shapes::edit::{doc, id_of};
use crate::{blank_session, check_session, run, snapshot};

/// A line from (1, 1) to (3, 1), a drawn line of two vertices.
fn the_line(s: &mut Session) -> u32 {
    id_of(&run(s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1, 1], [3, 1]]})))
}

/// An open path of three vertices, (1, 1), (3, 1) and (3, 2): rows 1 to 3.
fn the_path(s: &mut Session) -> u32 {
    let id = the_line(s);
    run(s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[3, 1], [3, 2]], "continue": id}));
    id
}

/// An ellipse away from the paths, whose cells the tests make name their rows.
fn other_shape(s: &mut Session) -> u32 {
    id_of(&run(s, "shape.draw", json!({"page": 1, "tool": "ellipse", "points": [[5, 5], [6, 6]]})))
}

fn set(s: &mut Session, id: u32, cell: &str, formula: &str) {
    run(s, "sheet.set_cell", json!({"id": id, "cell": cell, "formula": formula}));
}

/// The formula of a cell of a shape, and its value.
fn held(s: &mut Session, id: u32, cell: &str) -> (String, f64) {
    let out = run(s, "sheet.cell", json!({"id": id, "cell": cell}));
    (out["formula"].as_str().unwrap_or_default().to_owned(), out["value"].as_f64().unwrap_or(f64::NAN))
}

/// The words a refused call is given, and nothing changed (document, history, revision).
fn refused(s: &mut Session, command: &str, params: &Json) -> String {
    let before = snapshot(s);
    let error = s.execute(command, params).expect_err(&format!("{command} {params} should be refused"));
    assert_eq!(snapshot(s), before, "{command} {params}: a refusal changes nothing");
    error.to_string()
}

/// The three commands that take a drawn line's ends away, on the line `id` from (1, 1) to (3, 1).
fn taking_the_ends_away(id: u32) -> [(&'static str, Json); 3] {
    [
        ("shape.vertex_add", json!({"id": id, "x": 2, "y": 1})),
        ("shape.draw", json!({"page": 1, "tool": "line", "points": [[3, 1], [3, 2]], "continue": id})),
        ("shape.close", json!({"id": id})),
    ]
}

fn can_go_on(d: &Document, id: u32) -> bool {
    continuable(d, 1, id).is_some()
}

// ---- what names a row follows it ------------------------------------------------------------------------------------------------------

#[test]
fn what_names_a_row_takes_its_new_number_when_a_vertex_is_added_before_it() {
    let mut s = blank_session();
    let id = the_path(&mut s);
    let other = other_shape(&mut s);
    run(&mut s, "sheet.add_section", json!({"id": id, "section": "Controls"}));
    set(&mut s, id, "Controls.Row_1.X", "Geometry1.X2");
    set(&mut s, other, "Width", &format!("Sheet.{id}!Geometry1.X3"));
    set(&mut s, other, "Height", &format!("Sheet.{id}!Geometry1.Y3"));
    let (control, width, height) = (held(&mut s, id, "Controls.Row_1.X").1, held(&mut s, other, "Width").1, held(&mut s, other, "Height").1);
    let before = doc(&s).clone();
    run(&mut s, "shape.vertex_add", json!({"id": id, "x": 2, "y": 1}));
    assert_eq!(held(&mut s, id, "Controls.Row_1.X"), ("Geometry1.X3".to_owned(), control), "the control handle");
    assert_eq!(held(&mut s, other, "Width"), (format!("Sheet.{id}!Geometry1.X4"), width), "a cell of another shape");
    assert_eq!(held(&mut s, other, "Height"), (format!("Sheet.{id}!Geometry1.Y4"), height));
    assert_eq!(check_session(&s), Ok(()));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before, "one Undo gives back the formulas with the rows");
}

/// A formula on another page that names a row follows it, and holds the value of the row under its new number.
#[test]
fn a_formula_on_another_page_that_names_a_row_is_worked_out_again() {
    let mut s = blank_session();
    let id = the_line(&mut s);
    let page = id_of(&run(&mut s, "page.add", json!({"name": "Second"})));
    let other = id_of(&run(&mut s, "shape.draw", json!({"page": page, "tool": "ellipse", "points": [[5, 5], [6, 6]]})));
    run(&mut s, "sheet.add_section", json!({"id": other, "page": page, "section": "User"}));
    run(&mut s, "sheet.add_row", json!({"id": other, "page": page, "section": "User", "name": "A"}));
    let named = |row: u32| format!("Pages[Page-1]!Sheet.{id}!Geometry1.X{row}");
    run(&mut s, "sheet.set_cell", json!({"id": other, "page": page, "cell": "User.A.Value", "formula": named(2)}));
    let cell = json!({"id": other, "page": page, "cell": "User.A.Value"});
    assert_eq!(run(&mut s, "sheet.cell", cell.clone())["value"].as_f64(), Some(2.0));
    run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1, 1], [0, 1]], "continue": id, "vertex": "start"}));
    // The vertex (3, 1) is row 3 now, 3 inches from the left of the box.
    let after = run(&mut s, "sheet.cell", cell);
    assert_eq!((after["formula"].as_str(), after["value"].as_f64()), (Some(named(3).as_str()), Some(3.0)));
}

#[test]
fn a_stroke_drawn_before_the_first_vertex_renumbers_what_names_the_rows() {
    let mut s = blank_session();
    let id = the_path(&mut s);
    let other = other_shape(&mut s);
    run(&mut s, "sheet.add_section", json!({"id": id, "section": "Controls"}));
    set(&mut s, id, "Controls.Row_1.X", "Geometry1.X2");
    set(&mut s, other, "Width", &format!("Sheet.{id}!Geometry1.X2"));
    let before = doc(&s).clone();
    run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1, 1], [0, 0]], "continue": id, "vertex": "start"}));
    // The vertex (3, 1) is row 3 now, 3 inches from the left of the box.
    assert_eq!(held(&mut s, other, "Width"), (format!("Sheet.{id}!Geometry1.X3"), 3.0));
    assert_eq!(held(&mut s, id, "Controls.Row_1.X"), ("Geometry1.X3".to_owned(), 3.0));
    assert_eq!(check_session(&s), Ok(()));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before);
}

/// A path whose rows leave numbers out is written again with numbers in order when a stroke goes on from its end, and what named a row follows.
#[test]
fn a_path_whose_rows_leave_numbers_out_keeps_its_formulas_on_the_rows_it_names() {
    let line = |ix: u32, kind: &str, x: f64| {
        let mut row = Row { ix: Some(ix), row_type: Some(Arc::from(kind)), ..Row::default() };
        for (name, value) in [("X", x), ("Y", 0.0)] {
            row.cells.insert(CellName::new(name), Cell::constant(Value::from_text(&value.to_string())).with_unit("IN"));
        }
        Arc::new(row)
    };
    let shape = Build::new(1, 2.0, 0.0).pin(2.0, 1.0).raw_section(vec![line(1, "MoveTo", 0.0), line(5, "LineTo", 2.0)], true).build();
    let mut s = session_with(vec![shape]);
    let other = other_shape(&mut s);
    set(&mut s, other, "Width", "Sheet.1!Geometry1.X5");
    run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[3, 1], [3, 2]], "continue": 1}));
    assert_eq!(held(&mut s, other, "Width"), ("Sheet.1!Geometry1.X2".to_owned(), 2.0));
}

#[test]
fn a_closing_row_stays_tied_to_the_first_row_when_vertices_are_added() {
    let mut s = blank_session();
    let id = the_line(&mut s);
    run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[3, 1], [2, 2]], "continue": id}));
    run(&mut s, "shape.close", json!({"id": id}));
    let other = other_shape(&mut s);
    set(&mut s, other, "Width", &format!("Sheet.{id}!Geometry1.X3"));
    let width = held(&mut s, other, "Width").1;
    let before = doc(&s).clone();
    // On the closing segment, from (2, 2) back to (1, 1), and then on the first one.
    run(&mut s, "shape.vertex_add", json!({"id": id, "x": 1.5, "y": 1.5}));
    run(&mut s, "shape.vertex_add", json!({"id": id, "x": 2, "y": 1}));
    assert_eq!(kinds(doc(&s), id).len(), 6);
    assert_eq!(held(&mut s, id, "Geometry1.X6").0, "Geometry1.X1", "the closing row names the first row once");
    assert_eq!(held(&mut s, id, "Geometry1.Y6").0, "Geometry1.Y1");
    assert_eq!(held(&mut s, other, "Width"), (format!("Sheet.{id}!Geometry1.X4"), width));
    assert_eq!(check_session(&s), Ok(()));
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before);
}

// ---- a lock on a drawn line -----------------------------------------------------------------------------------------------------------

/// A command that takes a locked line's ends away is refused, as one that moves them is, and the drawing tools do not offer to go on from it.
#[test]
fn a_command_that_takes_a_locked_lines_ends_away_is_refused() {
    for lock in ["LockBegin", "LockEnd", "LockWidth"] {
        for at in 0..3 {
            let mut s = blank_session();
            let id = the_line(&mut s);
            set(&mut s, id, lock, "1");
            let (command, params) = taking_the_ends_away(id)[at].clone();
            let words = refused(&mut s, command, &params);
            assert!(words.contains(lock), "{command} with {lock}: {words}");
            assert!(!can_go_on(doc(&s), id), "{lock}");
        }
    }
}

/// An end that stays where it is is not held back by the other end's lock.
#[test]
fn a_vertex_of_the_end_that_is_free_is_moved() {
    let mut s = blank_session();
    let id = the_line(&mut s);
    set(&mut s, id, "LockBegin", "1");
    run(&mut s, "shape.vertex_move", json!({"id": id, "section": 0, "row": 2, "x": 4, "y": 2}));
    assert_eq!((num_of(doc(&s), id, "BeginX"), num_of(doc(&s), id, "EndX")), (1.0, 4.0));
}

// ---- the size held -------------------------------------------------------------------------------------------------------------------

/// A stroke that goes on, and a close, keep the box of a shape whose size is held, as an edit of its points does.
#[test]
fn a_stroke_and_a_close_keep_the_box_of_a_shape_whose_size_is_held() {
    let stroke = json!({"page": 1, "tool": "line", "points": [[3, 2], [5, 4]]});
    for (command, want) in
        [("shape.draw", [(1.0, 1.0), (3.0, 1.0), (3.0, 2.0), (5.0, 4.0)]), ("shape.close", [(1.0, 1.0), (3.0, 1.0), (3.0, 2.0), (1.0, 1.0)])]
    {
        let mut s = blank_session();
        let id = the_path(&mut s);
        set(&mut s, id, "LockCalcWH", "1");
        let frame = |d: &Document| ["Width", "Height", "PinX", "PinY"].map(|name| num_of(d, id, name));
        let before = frame(doc(&s));
        let mut params = if command == "shape.draw" { stroke.clone() } else { json!({"id": id}) };
        if command == "shape.draw" {
            params["continue"] = json!(id);
        }
        run(&mut s, command, params);
        assert_eq!(frame(doc(&s)), before, "{command}: the box and the pin stay");
        let got = on_page(doc(&s), id);
        assert!(got.len() == want.len() && got.iter().zip(want).all(|(p, q)| near_p(*p, q)), "{command}: {got:?}");
        assert_eq!(check_session(&s), Ok(()));
    }
}

/// A box with no height takes no point off it while it is held, in the words of the vertex commands.
#[test]
fn a_held_flat_box_takes_no_point_off_it() {
    let mut s = blank_session();
    let id = the_line(&mut s);
    set(&mut s, id, "LockCalcWH", "1");
    let words = refused(&mut s, "shape.draw", &json!({"page": 1, "tool": "line", "points": [[3, 1], [3, 2]], "continue": id}));
    assert!(words.contains("no width or no height") && words.contains("LockCalcWH"), "{words}");
}

// ---- what is not drawn on -------------------------------------------------------------------------------------------------------------

#[test]
fn a_drawing_tool_goes_on_only_from_a_path_the_command_would_edit() {
    let mut s = blank_session();
    let (path, line) = (the_path(&mut s), id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[5, 1], [7, 1]]}))));
    let connector = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"x": 1, "y": 5}, "to": {"x": 3, "y": 7}})));
    assert!(can_go_on(doc(&s), path) && can_go_on(doc(&s), line));
    assert!(!can_go_on(doc(&s), connector), "a routed connector");
    set(&mut s, path, "LockVtxEdit", "1");
    set(&mut s, line, "Width", "GUARD(2 in)");
    assert!(!can_go_on(doc(&s), path), "LockVtxEdit");
    assert!(!can_go_on(doc(&s), line), "a GUARD in the frame of a line");
}

/// A `GUARD` in a cell of the ends or the box of a drawn line, or in `NoFill` of a path, is not overwritten by a stroke or a close.
#[test]
fn a_guarded_cell_of_the_frame_or_the_fill_refuses_a_stroke_and_a_close() {
    for (cell, formula) in [("BeginX", "GUARD(1 in)"), ("EndY", "GUARD(1 in)"), ("Angle", "GUARD(0 deg)"), ("PinX", "GUARD(2 in)")] {
        for at in 1..3 {
            let mut s = blank_session();
            let id = the_line(&mut s);
            set(&mut s, id, cell, formula);
            let (command, params) = taking_the_ends_away(id)[at].clone();
            let words = refused(&mut s, command, &params);
            assert!(words.contains(cell), "{command} over {cell}: {words}");
        }
    }
    let mut s = blank_session();
    let id = the_path(&mut s);
    set(&mut s, id, "Geometry1.NoFill", "GUARD(1)");
    let words = refused(&mut s, "shape.close", &json!({"id": id}));
    assert!(words.contains("Geometry1.NoFill"), "{words}");
}

/// A `POLYLINE` of numbers is no formula that holds a vertex to another cell: the path is drawn on.
#[test]
fn a_path_with_a_polyline_row_of_numbers_is_drawn_on() {
    let row = |ix: u32, kind: &str, x: f64, constructor: Option<&str>| {
        let mut row = Row { ix: Some(ix), row_type: Some(Arc::from(kind)), ..Row::default() };
        for (name, value) in [("X", x), ("Y", 0.0)] {
            row.cells.insert(CellName::new(name), Cell::constant(Value::from_text(&value.to_string())).with_unit("IN"));
        }
        if let Some(constructor) = constructor {
            // As a file holds it: the formula and what it worked out to.
            row.cells.insert(CellName::new("A"), Cell::with_formula(constructor, Some(Value::from_text(constructor))));
        }
        Arc::new(row)
    };
    let rows = vec![row(1, "MoveTo", 0.0, None), row(2, "PolylineTo", 2.0, Some("POLYLINE(0,0,0.5,0.5)"))];
    let shape = Build::new(1, 2.0, 0.0).pin(2.0, 1.0).raw_section(rows, true).build();
    let mut s = session_with(vec![shape]);
    assert!(can_go_on(doc(&s), 1));
    run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[3, 1], [3, 2]], "continue": 1}));
    assert_eq!(kinds(doc(&s), 1), ["MoveTo", "PolylineTo", "LineTo"]);
}
