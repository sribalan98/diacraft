//! The formulas a path drawn with the tools holds (`docs/commands/draw.md`): a share of 0 or 1 written out as `Width*0`, `Width*1`, `Height*0` and
//! `Height*1`, and the closing row of a closed path holding `Geometry1.X1` and `Geometry1.Y1`, which a vertex edit, Update Alignment Box and a save keep. Lengths are paper inches
//! on a page of the default scale, where they are the cells' own.

use diacraft_doc::{CellName, Document};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::draw::pen::draw_tools::{kinds, near, near_p, on_page, rows, shape_of};
use crate::draw::shapes::edit::{doc, id_of};
use crate::support::native_common::{Dir, opened};
use crate::{blank_session, check_session, run};

const RELATIVE: [&str; 5] = ["RelMoveTo", "RelLineTo", "RelLineTo", "RelLineTo", "RelLineTo"];

/// The formula the shape holds itself in a cell of row `row` (its `IX`) of its first `Geometry` section, `None` for a value.
fn formula(d: &Document, id: u32, row: u32, cell: &str) -> Option<String> {
    let section = shape_of(d, id).sheet.sections.iter().find(|s| s.name.as_str() == "Geometry" && s.ix == Some(0))?;
    let found = section.rows.iter().find(|r| r.ix == Some(row))?;
    found.cells.get(&CellName::new(cell))?.formula.text().map(str::to_owned)
}

/// The formulas of `X` and `Y` of row `row`, as text.
fn xy(d: &Document, id: u32, row: u32) -> (Option<String>, Option<String>) {
    (formula(d, id, row, "X"), formula(d, id, row, "Y"))
}

fn pair(x: &str, y: &str) -> (Option<String>, Option<String>) {
    (Some(x.to_owned()), Some(y.to_owned()))
}

/// The unit a cell of row `row` of the shape's first `Geometry` section holds, `None` for a plain number.
fn unit(d: &Document, id: u32, row: u32, cell: &str) -> Option<String> {
    let section = shape_of(d, id).sheet.sections.iter().find(|s| s.name.as_str() == "Geometry" && s.ix == Some(0))?;
    let found = section.rows.iter().find(|r| r.ix == Some(row))?;
    found.cells.get(&CellName::new(cell))?.unit.as_deref().map(str::to_owned)
}

/// What the row `row` (from 1) of the shape's first section is worth: its `X` and `Y`.
fn at(d: &Document, id: u32, row: usize) -> (f64, f64) {
    let all = rows(d, id);
    (all[row - 1].1["X"], all[row - 1].1["Y"])
}

/// A square of two inches drawn with the Line tool from corner to corner and closed by the stroke that ends on the first vertex.
fn square(s: &mut Session) -> u32 {
    let first = id_of(&run(s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1, 1], [3, 1]]})));
    run(s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[3, 1], [3, 3]], "continue": first}));
    run(s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[3, 3], [1, 3]], "continue": first}));
    run(s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1, 3], [1, 1]], "continue": first, "close": true}));
    first
}

/// The closing row of a path of `n` rows holds the references to the first row, and what they are worth is the first row's.
fn assert_closing(d: &Document, id: u32, n: u32, what: &str) {
    assert_eq!(xy(d, id, n), pair("Geometry1.X1", "Geometry1.Y1"), "{what}: the closing row");
    assert!(
        near_p(at(d, id, n as usize), at(d, id, 1)),
        "{what}: the closing row is worth the first's: {:?} for {:?}",
        at(d, id, n as usize),
        at(d, id, 1)
    );
}

fn assert_closed(s: &mut Session, id: u32, what: &str) {
    let listing = run(s, "shape.vertices", json!({"id": id}));
    assert_eq!(listing["sections"][0]["closed"].as_bool(), Some(true), "{what}: the path stays closed");
    assert_eq!(check_session(s), Ok(()), "{what}");
}

#[test]
fn a_path_closed_by_the_line_tool_holds_the_references_to_its_first_row_and_writes_its_shares_out() {
    let mut s = blank_session();
    let id = square(&mut s);
    let d = doc(&s);
    assert_eq!(kinds(d, id), ["MoveTo", "LineTo", "LineTo", "LineTo", "LineTo"]);
    assert_eq!(xy(d, id, 1), pair("Width*0", "Height*0"));
    assert_eq!(xy(d, id, 2), pair("Width*1", "Height*0"));
    assert_eq!(xy(d, id, 3), pair("Width*1", "Height*1"));
    assert_eq!(xy(d, id, 4), pair("Width*0", "Height*1"));
    assert_closing(d, id, 5, "drawn");
    assert_closed(&mut s, id, "drawn");
}

#[test]
fn shape_close_writes_the_references_too() {
    let mut s = blank_session();
    let id = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1, 1], [3, 1]]})));
    run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[3, 1], [2, 2]], "continue": id}));
    run(&mut s, "shape.close", json!({"id": id}));
    let d = doc(&s);
    assert_eq!(kinds(d, id), ["MoveTo", "LineTo", "LineTo", "LineTo"]);
    assert_eq!(xy(d, id, 1), pair("Width*0", "Height*0"));
    assert_eq!(xy(d, id, 2), pair("Width*1", "Height*0"));
    assert_eq!(xy(d, id, 3), pair("Width*0.5", "Height*1"));
    assert_closing(d, id, 4, "closed");
    assert_closed(&mut s, id, "closed");
}

#[test]
fn a_pencil_stroke_that_closes_and_an_arc_that_closes_a_path_hold_the_references() {
    let mut s = blank_session();
    // A stroke along the four sides with a point every half inch: each side a line, as a hand's stroke is fitted.
    let mut stroke = Vec::new();
    for (from, to) in [((1.0, 1.0), (3.0, 1.0)), ((3.0, 1.0), (3.0, 3.0)), ((3.0, 3.0), (1.0, 3.0)), ((1.0, 3.0), (1.0, 1.0))] {
        for step in 0..4 {
            let k = f64::from(step) / 4.0;
            stroke.push([from.0 + (to.0 - from.0) * k, from.1 + (to.1 - from.1) * k]);
        }
    }
    let pencil = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "pencil", "points": stroke, "close": true})));
    assert_eq!(kinds(doc(&s), pencil), ["MoveTo", "LineTo", "LineTo", "LineTo", "LineTo"]);
    assert_closing(doc(&s), pencil, 5, "pencil");
    let line = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[5, 1], [7, 1]]})));
    run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[7, 1], [7, 3]], "continue": line}));
    run(&mut s, "shape.draw", json!({"page": 1, "tool": "arc", "points": [[7, 3], [5, 1]], "continue": line, "close": true}));
    let d = doc(&s);
    assert_eq!(kinds(d, line), ["MoveTo", "LineTo", "LineTo", "ArcTo"]);
    assert_closing(d, line, 4, "arc");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_flat_box_keeps_the_constant_0() {
    let mut s = blank_session();
    let id = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1, 1], [3, 1]]})));
    run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[3, 1], [5, 1]], "continue": id}));
    let d = doc(&s);
    assert_eq!(kinds(d, id), ["MoveTo", "LineTo", "LineTo"]);
    assert_eq!(formula(d, id, 2, "Y"), None, "nothing to be a share of");
    assert_eq!(formula(d, id, 2, "X").as_deref(), Some("Width*0.5"));
}

#[test]
fn a_vertex_move_keeps_the_references_and_writes_the_shares_out() {
    let mut s = blank_session();
    let id = square(&mut s);
    run(&mut s, "shape.vertex_move", json!({"id": id, "section": 0, "row": 3, "x": 5, "y": 4}));
    let d = doc(&s);
    assert!(near(num(d, id, "Width"), 4.0) && near(num(d, id, "Height"), 3.0), "the box follows the path");
    assert_eq!(xy(d, id, 1), pair("Width*0", "Height*0"));
    assert_eq!(xy(d, id, 2), pair("Width*0.5", "Height*0"));
    assert_eq!(xy(d, id, 3), pair("Width*1", "Height*1"));
    assert_eq!(xy(d, id, 4), pair("Width*0", "Height*0.666666666667"));
    assert_closing(d, id, 5, "moved");
    assert_closed(&mut s, id, "moved");
}

#[test]
fn the_first_vertex_moves_the_closing_one_with_it_and_the_references_stay() {
    let mut s = blank_session();
    let id = square(&mut s);
    run(&mut s, "shape.vertex_move", json!({"id": id, "section": 0, "row": 1, "x": 2, "y": 2}));
    let d = doc(&s);
    assert!(near_p(at(d, id, 1), (1.0, 1.0)), "{:?}: the first vertex is off the corner of the box", at(d, id, 1));
    assert_closing(d, id, 5, "first vertex moved");
    run(&mut s, "shape.vertex_move", json!({"id": id, "section": 0, "row": 5, "x": 1.5, "y": 2.5}));
    assert_closing(doc(&s), id, 5, "closing vertex moved");
    assert_closed(&mut s, id, "closing vertex moved");
}

#[test]
fn a_vertex_added_on_the_closing_segment_leaves_the_references_to_the_part_that_ends_on_the_first_vertex() {
    let mut s = blank_session();
    let id = square(&mut s);
    run(&mut s, "shape.vertex_add", json!({"id": id, "section": 0, "x": 1, "y": 2}));
    let d = doc(&s);
    assert_eq!(kinds(d, id).len(), 6);
    assert_eq!(xy(d, id, 5), pair("Width*0", "Height*0.5"), "the half that ends on the new vertex is shares");
    assert_closing(d, id, 6, "split");
    assert_closed(&mut s, id, "split");
}

#[test]
fn the_first_vertex_deleted_keeps_the_path_closed_by_the_references() {
    let mut s = blank_session();
    let id = square(&mut s);
    run(&mut s, "shape.vertex_delete", json!({"id": id, "section": 0, "row": 1}));
    let d = doc(&s);
    assert_eq!(kinds(d, id), ["MoveTo", "LineTo", "LineTo", "LineTo"]);
    // The rows keep their numbers: the second row, 2, is the one that went.
    assert_eq!(xy(d, id, 5), pair("Geometry1.X1", "Geometry1.Y1"));
    assert!(near_p(at(d, id, 4), at(d, id, 1)), "{:?} for {:?}", at(d, id, 4), at(d, id, 1));
    assert_closed(&mut s, id, "first vertex deleted");
}

#[test]
fn update_alignment_box_keeps_the_references_and_what_is_drawn_stays_where_it_is() {
    let mut s = blank_session();
    let id = square(&mut s);
    run(&mut s, "shape.protect", json!({"ids": [id], "locks": {"LockCalcWH": true}}));
    run(&mut s, "shape.vertex_move", json!({"id": id, "section": 0, "row": 3, "x": 5, "y": 4}));
    assert!(near(num(doc(&s), id, "Width"), 2.0), "the box is kept while its size is locked");
    run(&mut s, "shape.protect", json!({"ids": [id], "locks": {"LockCalcWH": false}}));
    let before = on_page(doc(&s), id);
    run(&mut s, "shape.update_alignment_box", json!({"ids": [id]}));
    let d = doc(&s);
    assert!(near(num(d, id, "Width"), 4.0) && near(num(d, id, "Height"), 3.0), "the box is the path's");
    for (a, b) in before.iter().zip(on_page(d, id)) {
        assert!(near_p(*a, b), "{a:?} for {b:?}");
    }
    assert_eq!(xy(d, id, 3), pair("Width*1", "Height*1"));
    assert_closing(d, id, 5, "fitted");
    assert_closed(&mut s, id, "fitted");
}

#[test]
fn an_edit_of_the_first_row_in_the_shapesheet_moves_the_closing_point_too() {
    let mut s = blank_session();
    let id = square(&mut s);
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "Geometry1.X1", "formula": "Width*0.25"}));
    let d = doc(&s);
    assert!(near(at(d, id, 1).0, 0.5), "{:?}", at(d, id, 1));
    assert_closing(d, id, 5, "sheet edit");
    assert_closed(&mut s, id, "sheet edit");
}

#[test]
fn a_saved_drawing_keeps_the_formulas_of_the_path() {
    let mut s = blank_session();
    let id = square(&mut s);
    run(&mut s, "shape.vertex_move", json!({"id": id, "section": 0, "row": 3, "x": 5, "y": 4}));
    let dir = Dir::new();
    for ext in ["vsdx", "diacraft", "odg"] {
        let path = dir.path(&format!("forms.{ext}"));
        let saved = run(&mut s, "file.save_as", json!({"path": path}));
        assert_eq!(lost_formulas(&saved), 0, "{ext}: the save says no formula is lost: {}", saved["checked"]);
        let mut again = opened(&path);
        let d = doc(&again);
        if ext != "odg" {
            assert_eq!(xy(d, id, 1), pair("Width*0", "Height*0"), "{ext}");
            assert_eq!(xy(d, id, 3), pair("Width*1", "Height*1"), "{ext}");
            assert_closing(d, id, 5, ext);
        }
        assert_closed(&mut again, id, ext);
    }
}

/// How many formulas a save says it lost.
fn lost_formulas(said: &Json) -> u64 {
    let Some(list) = said["checked"]["classes"].as_array() else { return 0 };
    list.iter().filter(|c| c["class"] == "formulas").map(|c| c["count"].as_u64().unwrap_or(0)).sum()
}

/// The Rectangle tool's shape on a page: corners (1, 1) and (4, 3).
fn rectangle(s: &mut Session) -> u32 {
    id_of(&run(s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1, 1], [4, 3]]})))
}

/// Every cell of the first five rows of the rectangle's section is a plain number: no formula and no unit.
fn assert_plain(d: &Document, id: u32, what: &str) {
    for row in 1..=5 {
        for cell in ["X", "Y"] {
            assert_eq!(formula(d, id, row, cell), None, "{what}: row {row} {cell} holds a number");
            assert_eq!(unit(d, id, row, cell), None, "{what}: row {row} {cell} has no unit");
        }
    }
}

#[test]
fn the_rectangle_tool_writes_five_relative_rows_of_plain_numbers_and_the_closing_row_holds_no_reference() {
    let mut s = blank_session();
    let id = rectangle(&mut s);
    let d = doc(&s);
    assert_eq!(kinds(d, id), RELATIVE);
    for (row, want) in [(1, (0.0, 0.0)), (2, (1.0, 0.0)), (3, (1.0, 1.0)), (4, (0.0, 1.0)), (5, (0.0, 0.0))] {
        assert!(near_p(at(d, id, row), want), "row {row}: {:?}", at(d, id, row));
    }
    assert_plain(d, id, "drawn");
    let corners = [(1.0, 1.0), (4.0, 1.0), (4.0, 3.0), (1.0, 3.0), (1.0, 1.0)];
    let picture = on_page(d, id);
    assert!(picture.len() >= 5 && corners.iter().zip(&picture).all(|(a, b)| near_p(*a, *b)), "{picture:?}");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_vertex_move_keeps_the_rectangles_rows_relative_as_plain_numbers() {
    let mut s = blank_session();
    let id = rectangle(&mut s);
    run(&mut s, "shape.vertex_move", json!({"id": id, "section": 0, "row": 3, "x": 6, "y": 5}));
    let d = doc(&s);
    assert_eq!(kinds(d, id), RELATIVE);
    assert!(near(num(d, id, "Width"), 5.0) && near(num(d, id, "Height"), 4.0), "the box follows the path");
    for (row, want) in [(1, (0.0, 0.0)), (2, (0.6, 0.0)), (3, (1.0, 1.0)), (4, (0.0, 0.5)), (5, (0.0, 0.0))] {
        assert!(near_p(at(d, id, row), want), "row {row}: {:?}", at(d, id, row));
    }
    assert_plain(d, id, "moved");
    let picture = on_page(d, id);
    for (a, b) in [(1.0, 1.0), (4.0, 1.0), (6.0, 5.0), (1.0, 3.0)].iter().zip(&picture) {
        assert!(near_p(*a, *b), "{picture:?}");
    }
    assert_closed(&mut s, id, "moved");
}

#[test]
fn update_alignment_box_keeps_the_rectangles_rows_relative() {
    let mut s = blank_session();
    let id = rectangle(&mut s);
    run(&mut s, "shape.protect", json!({"ids": [id], "locks": {"LockCalcWH": true}}));
    run(&mut s, "shape.vertex_move", json!({"id": id, "section": 0, "row": 3, "x": 6, "y": 5}));
    run(&mut s, "shape.protect", json!({"ids": [id], "locks": {"LockCalcWH": false}}));
    let before = on_page(doc(&s), id);
    run(&mut s, "shape.update_alignment_box", json!({"ids": [id]}));
    let d = doc(&s);
    assert!(near(num(d, id, "Width"), 5.0) && near(num(d, id, "Height"), 4.0), "the box is the path's");
    assert_eq!(kinds(d, id), RELATIVE);
    assert_plain(d, id, "fitted");
    for (a, b) in before.iter().zip(on_page(d, id)) {
        assert!(near_p(*a, b), "{a:?} for {b:?}");
    }
    assert_closed(&mut s, id, "fitted");
}

#[test]
fn a_saved_rectangle_reads_back_with_the_same_rows() {
    let mut s = blank_session();
    let id = rectangle(&mut s);
    let want = rows(doc(&s), id);
    let dir = Dir::new();
    for ext in ["vsdx", "diacraft"] {
        let path = dir.path(&format!("rectangle.{ext}"));
        let saved = run(&mut s, "file.save_as", json!({"path": path}));
        assert_eq!(lost_formulas(&saved), 0, "{ext}: {}", saved["checked"]);
        let again = opened(&path);
        let d = doc(&again);
        assert_eq!(kinds(d, id), RELATIVE, "{ext}");
        assert_eq!(rows(d, id), want, "{ext}: the same values");
        assert_plain(d, id, ext);
    }
}

/// A cell of shape `id` on the first page, by inheritance.
fn num(d: &Document, id: u32, cell: &str) -> f64 {
    crate::draw::pen::draw_tools::num_of(d, id, cell)
}
