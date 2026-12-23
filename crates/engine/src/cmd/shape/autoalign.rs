//! Auto Align, and Auto Align & Space: the commands behind the last item of Home, Arrange, Align and the second of Position.
//!
//! The rules are in `draw/relayout/align.rs` and `docs/commands/shapes.md` ("Auto Align, and Auto Align & Space").

use serde_json::{Value, json};

use crate::Session;
use crate::cmd::CommandSpec;
use crate::cmd::relayout::{has_shapes, layer_refusal, length, optional_ids, spaced_json, target_page};
use crate::draw::relayout;
use crate::draw::units_per_inch;
use crate::error::Result;

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "shape.autoalign",
            "Auto Align",
            ["Home", "Arrange", "Align"],
            None,
            "ids: array of whole numbers, optional, the shapes selected (default: every shape of the page that a connector joins to another \
             shape). Each one that a connector joins to another shape is lined up with the shape its connector begins on. A shape before it in the \
             chain stays, a shape after it that is not named goes along as it is, and the loose shapes named are left; page: whole number, \
             optional, the id of the page. A shape beside its parent is moved up or down, and one over or under its parent left or right, when \
             their boxes overlap across the link. It moves until the middles of the two shapes are in line, whatever the connector is glued to. A \
             shape on a slant from its parent keeps its offset, and so does one more than four times the page's space from its parent when nothing \
             is selected. The children of one parent that stand in a column or a row take the line of the one on a straight link. A shape that a \
             lock or a locked layer holds stays, one that would come to lie on another keeps its offset, and with the page's AvoidPageBreaks on \
             none is left across a page break. A call that moves nothing is no undo step, and one whose every shape is on a locked layer fails",
            has_shapes,
            autoalign
        ),
        cmd!(
            "shape.autoalign_space",
            "Auto Align & Space",
            ["Home", "Arrange", "Position"],
            None,
            "ids: array of whole numbers, optional, the shapes selected, as `shape.autoalign` and `shape.autospace` take them. A \
             selection that no connector joins is left (default: every shape of the page that a connector joins to another shape); \
             horizontal: number, optional, paper inches. The space between a shape and the one before it across the page (default: the \
             page's AvenueSizeX); vertical: number, optional. The space between a shape and the one before it up and down (default: \
             AvenueSizeY); page: whole number, optional, the id of the page. The shapes are lined up as `shape.autoalign` does it and \
             each is put one space from the shape its connector comes from, along the connector, in one undo step. A shape on a slant \
             is put one space along both axes. With nothing selected a gap of more than four spaces is kept, and with a selection each \
             shape selected is put one space from its parent however long the link. The answer is that of `shape.autospace`, with no \
             columns and no rows. A call that moves nothing is no undo step, and one whose every shape is on a locked layer fails",
            has_shapes,
            autoalign_space
        ),
    ]
}

/// Lines up the shapes → `{page, shapes, moved, locked, inside_groups}`: `shapes` is 0 for a selection that no connector joins. A call that moves nothing is no undo step.
fn autoalign(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.autoalign";
    let ids = optional_ids(p, ID)?;
    let page = target_page(s, p, ids.as_deref(), ID)?;
    s.edit_if("Auto Align", |doc| {
        let done = relayout::autoalign(doc, page, ids.as_deref()).map_err(|e| e.into_engine(ID))?;
        if !done.changed && done.shapes == 0 && !done.locked.is_empty() {
            return Err(layer_refusal(ID, &done.locked, "lined up"));
        }
        let mut out = json!({
            "page": page,
            "shapes": done.shapes,
            "moved": done.moved,
            "locked": done.locked,
            "inside_groups": done.inside_groups,
        });
        crate::cmd::container::note_locked(doc, page, &done.passed, &mut out).map_err(|e| e.into_engine(ID))?;
        Ok((out, done.changed))
    })
}

/// Lines up the shapes and spaces them → what `shape.autospace` answers. A call that moves nothing is no undo step.
fn autoalign_space(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.autoalign_space";
    let ids = optional_ids(p, ID)?;
    let page = target_page(s, p, ids.as_deref(), ID)?;
    s.edit_if("Auto Align & Space", |doc| {
        let k = units_per_inch(doc, page);
        let gap = (length(p, "horizontal", ID, k)?, length(p, "vertical", ID, k)?);
        let done = relayout::autoalign_space(doc, page, ids.as_deref(), gap).map_err(|e| e.into_engine(ID))?;
        if !done.changed && done.shapes == 0 && !done.locked.is_empty() {
            return Err(layer_refusal(ID, &done.locked, "lined up and spaced"));
        }
        Ok((spaced_json(doc, page, &done, k).map_err(|e| e.into_engine(ID))?, done.changed))
    })
}
