//! The control handles of a shape: `shape.controls` lists them and `shape.move_control` is the drag of one, the command the window's gesture sends and a
//! stencil family's tests call. The rules are named in `draw/behavior/controls.rs` and in
//! `docs/commands/stencils.md`, "Control handles".
//!
//! Places are paper inches on the page, as the other editing commands have them; a handle's place in its shape's frame (`local_x`, `local_y`) is in the shape's own units,
//! inches of the drawing.

use serde_json::{Value, json};

use crate::Session;
use crate::cmd::params::{optional_number, target_page};
use crate::cmd::{CommandSpec, has_document, required_u32};
use crate::draw::controls::{ControlHandle, RowAsk, To, controls_of, move_control};
use crate::error::{Result, bad};
use crate::undo_label;

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            query "shape.controls",
            "Control Handles",
            [],
            None,
            "id: whole number, the shape (a top-level shape, a group or a member of a group: a member's handles are its own rows), its Control rows read as handles; page: whole \
             number, optional. The id of the page (default: the first page with the shape). Answers {page, id, shown, handles: [{index, row, x, y, local_x, local_y, x_behavior, \
             y_behavior, visible, drag_x, drag_y, can_glue, tip}]}. Its shown is false when the shape's NoCtlHandles hides them. In each handle index is the row's place from 0, row \
             its name (Row_n for a row with none), x and y its place on the page in inches, and local_x and local_y in the shape's frame. The behaviours are as the cells hold them \
             (null for one that is no whole number, which reads as 0). Its visible is false for a row whose X or Y Behavior is 5 to 9 or whose place is past any page. Its drag_x \
             and drag_y are false on an axis the behaviour holds (1 or 6), and tip is the row's Prompt. At most 1024 rows are read, and a shape with more is refused in words",
            has_document,
            list
        ),
        cmd!(
            "shape.move_control",
            "Move Control Handle",
            [],
            None,
            "id: whole number, the shape whose handle is dragged (a top-level shape, a group or a member); row: text or whole number, the Control row. It goes by \
             its name in any letter case (Length, Row_1) or by its place from 0 as shape.controls lists it; x: number, optional. Inches from the page's left edge \
             to where the handle goes (with y); y: number, optional, inches from the page's bottom edge; dx: number, optional. How far the handle goes to the \
             right in inches (with dy, in place of x and y); dy: number, optional, how far it goes up in inches; page: whole number, optional. The id of the page \
             (default: the first page with the shape). The handle goes there held on each axis its behaviour holds (1 or 6). Each axis that moves is written so \
             that its behaviour holds through a resize: a share of Width or Height (0), Width*0.5 and the distance from the middle (3), Width less the distance \
             from the edge (4), a length (2). A BOUND or SETATREF formula is kept and takes the number, and a cell GUARD protects stays. A master that has its \
             own construction for the row answers the drag with its writes instead (law in the answer). One undo step, none when nothing moved. Answers {page, \
             id, index, row, changed, x, y, local_x, local_y, guarded, law}: where the handle ends up, the cells a guard kept and the master whose construction \
             answered. A hidden handle, a shape whose NoCtlHandles hides them, a row the shape does not have and a shape on a locked layer are refused in words",
            has_document,
            drag
        ),
    ]
}

/// A behaviour's code as the answer tells it: the whole number the cell holds, or null for one that is none.
fn code_json(code: Option<u8>) -> Value {
    code.map_or(Value::Null, |c| json!(c))
}

fn handle_json(h: &ControlHandle) -> Value {
    json!({
        "index": h.index,
        "row": h.label(),
        "x": h.at.0,
        "y": h.at.1,
        "local_x": h.local.0,
        "local_y": h.local.1,
        "x_behavior": code_json(h.x.code),
        "y_behavior": code_json(h.y.code),
        "visible": h.visible,
        "drag_x": h.drag_x(),
        "drag_y": h.drag_y(),
        "can_glue": h.can_glue,
        "tip": h.tip,
    })
}

/// `shape.controls`.
fn list(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.controls";
    let id = required_u32(p, "id", ID)?;
    let page = target_page(s, p, &[id], ID)?;
    let doc = s.document_or(ID)?;
    let controls = controls_of(doc, page, id).map_err(|problem| problem.into_engine(ID))?;
    let handles: Vec<Value> = controls.handles.iter().map(handle_json).collect();
    Ok(json!({"page": page, "id": id, "shown": controls.shown, "handles": handles}))
}

/// The row a call names: text is a name, a whole number a place from 0.
fn row_of(p: &Value, cmd: &str) -> Result<RowAsk> {
    match p.get("row") {
        None | Some(Value::Null) => Err(bad(cmd, "missing `row`: the Control row's name or its place from 0")),
        Some(Value::String(name)) if !name.trim().is_empty() && name.len() <= 256 => Ok(RowAsk::Name(name.clone())),
        Some(Value::String(_)) => Err(bad(cmd, "`row` must name a row: a name of 1 to 256 bytes")),
        Some(v) => v
            .as_u64()
            .and_then(|n| usize::try_from(n).ok())
            .map(RowAsk::Index)
            .ok_or_else(|| bad(cmd, "`row` must be a row's name or a whole number, its place from 0")),
    }
}

/// Where the call takes the handle: `x` and `y`, or `dx` and `dy`, a pair whole and not both.
fn to_of(p: &Value, cmd: &str) -> Result<To> {
    let (x, y) = (optional_number(p, "x", cmd)?, optional_number(p, "y", cmd)?);
    let (dx, dy) = (optional_number(p, "dx", cmd)?, optional_number(p, "dy", cmd)?);
    let limit = crate::draw::MAX_COORD;
    for (key, value) in [("x", x), ("y", y), ("dx", dx), ("dy", dy)] {
        if value.is_some_and(|v| v.abs() > limit) {
            return Err(bad(cmd, format!("`{key}` must be within {limit} inches")));
        }
    }
    match ((x, y), (dx, dy)) {
        ((Some(x), Some(y)), (None, None)) => Ok(To::At((x, y))),
        ((None, None), (Some(dx), Some(dy))) => Ok(To::By((dx, dy))),
        ((None, None), (None, None)) => Err(bad(cmd, "give x and y (where the handle goes) or dx and dy (how far it goes)")),
        ((Some(_) | None, Some(_) | None), (None, None)) | ((None, None), (Some(_) | None, Some(_) | None)) => {
            Err(bad(cmd, "give x and y together, or dx and dy together"))
        }
        _ => Err(bad(cmd, "give x and y or dx and dy, not both")),
    }
}

/// `shape.move_control`.
fn drag(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.move_control";
    let id = required_u32(p, "id", ID)?;
    let row = row_of(p, ID)?;
    let to = to_of(p, ID)?;
    let page = target_page(s, p, &[id], ID)?;
    let moved = s.edit_if(undo_label::MODIFY_CONTROL, |doc| {
        let moved = move_control(doc, page, id, &row, to).map_err(|problem| problem.into_engine(ID))?;
        let changed = moved.changed;
        Ok((moved, changed))
    })?;
    Ok(json!({
        "page": moved.page,
        "id": moved.id,
        "index": moved.index,
        "row": moved.row,
        "changed": moved.changed,
        "x": moved.at.0,
        "y": moved.at.1,
        "local_x": moved.local.0,
        "local_y": moved.local.1,
        "guarded": moved.guarded,
        "law": moved.law,
    }))
}
