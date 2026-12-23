use diacraft_doc::Document;
use serde_json::{Value, json};

use super::*;
use crate::Session;
use crate::draw::require_shape;

fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

fn drawn(s: &mut Session, tool: &str, points: Value) -> u32 {
    let out = run(s, "shape.draw", json!({"tool": tool, "points": points, "page": 1}));
    u32::try_from(out["id"].as_u64().unwrap()).unwrap()
}

/// A page with a drawn line whose second row an ellipse's cell names: the drawing, the line, and the `IX` of its path section.
fn line_a_cell_names() -> (Document, ShapeRef, Option<u32>) {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({"units": "us"}));
    let line = drawn(&mut s, "line", json!([[1, 1], [3, 1]]));
    let other = drawn(&mut s, "ellipse", json!([[5, 5], [6, 6]]));
    run(&mut s, "sheet.set_cell", json!({"id": other, "cell": "Width", "formula": format!("Sheet.{line}!Geometry1.X2")}));
    let doc = s.document().unwrap().clone();
    let at = require_shape(&doc, 1, line).unwrap();
    let shape = doc.page(1).unwrap().shapes.iter().find(|shape| shape.id == line).unwrap();
    let ix = shape.sheet.sections.iter().find(|section| section.name.as_str() == "Geometry").unwrap().ix;
    (doc, at, ix)
}

/// The work of following is a walk of the drawing: a call that moves no row does none, and a row that moves is written with its new number.
#[test]
fn a_call_that_moves_no_row_walks_no_sheet_and_a_moved_row_is_named_anew() {
    let (mut doc, at, ix) = line_a_cell_names();
    let still = follow_rows(&mut doc, &at, ix, &[(1, 1), (2, 2)]).unwrap();
    assert_eq!((still.work.visited, still.formulas), (0, 0));
    let none = follow_rows(&mut doc, &at, ix, &[]).unwrap();
    assert_eq!((none.work.visited, none.formulas), (0, 0));
    let moved = follow_rows(&mut doc, &at, ix, &[(2, 3)]).unwrap();
    assert!(moved.work.visited > 0, "the drawing is walked for a moved row");
    assert_eq!(moved.formulas, 1);
}
