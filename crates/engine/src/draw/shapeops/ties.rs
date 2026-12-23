//! The ties of containers and lists (SHAPEOPS-CONTAINERS): which shapes a shape is a member of, and the places a produced shape takes.
//!
//! A shape's ties are the `DEPENDSON` calls of its `Relationships` cell (`crates/calc/src/functions/cells.rs`): `DEPENDSON(1, Sheet.5!SheetRef(), ...)` is a container
//! that holds those shapes, 2 a list that does, 4 a container the shape is in, 5 a list it is in; 3 and 6 are callouts. Our rule (SHAPEOPS-CONTAINERS):
//!
//! * a shape that holds members, or has any `User.msvStructureType` of `Container` or `List`, takes no part in an operation;
//! * a produced shape, when the command makes one, takes the places of the first shape: it holds the first shape's ties of kinds 4 and 5, and each container or
//!   list that named the first shape names it instead. The other originals leave their places, and the delete takes the ties that name them out of the shapes that
//!   stay;
//! * callouts are not carried: a callout of a shape that goes is tied to nothing, the end of its leader where it stands.

use std::collections::HashMap;

use diacraft_doc::{Cell, CellAddr, Document, FormulaSlot, MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, ShapeList, SheetRef, Value};
use diacraft_formula::Expr;

use crate::draw::remap::{sheet_refs, splice};
use crate::draw::{Problem, Reader, shape_mut};

/// The code of the ties that say a shape is in a container, and in a list.
const IN_CONTAINER: u32 = 4;
const IN_LIST: u32 = 5;

/// The `DEPENDSON` calls of the shape's `Relationships` cell, as the code and the call: the cell's own formula or its master's, walked and not evaluated.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the code is checked from 0 to 1e6 and cast toward zero")]
fn calls(reader: &Reader<'_>, sheet: &SheetRef) -> Vec<(u32, Expr)> {
    let Some(found) = reader.resolver().resolve(sheet, &CellAddr::direct("Relationships")) else { return Vec::new() };
    let Some(FormulaSlot::Local(formula)) = found.formula.cell.map(|c| &c.formula) else { return Vec::new() };
    let Ok(root) = &formula.ast else { return Vec::new() };
    let mut out = Vec::new();
    let mut stack: Vec<&Expr> = vec![root];
    let mut steps = 0_usize;
    while let Some(e) = stack.pop() {
        steps += 1;
        if steps > 4_096 {
            break;
        }
        match e {
            Expr::Call(c) if c.is("DEPENDSON") && c.qualifiers.is_empty() => {
                let code = match c.args.first() {
                    Some(Some(Expr::Number(n))) => n.quantity().map(|q| q.stored),
                    _ => None,
                };
                if let Some(code) = code.filter(|c| (0.0..1.0e6).contains(c)) {
                    out.push((code as u32, e.clone()));
                }
            }
            Expr::Call(c) => stack.extend(c.args.iter().rev().flatten()),
            Expr::Unary(_, x) | Expr::Percent(x) => stack.push(x),
            Expr::Binary(_, a, b) => {
                stack.push(b);
                stack.push(a);
            }
            _ => {}
        }
    }
    out
}

/// Whether the shape holds members, as a container or a list (a tie of kind 1 or 2).
pub(super) fn holds_members(reader: &Reader<'_>, sheet: &SheetRef) -> bool {
    calls(reader, sheet).iter().any(|(code, _)| matches!(code, 1 | 2))
}

/// The `Relationships` cell a produced shape takes from the first shape: only its ties of kinds 4 and 5, as `SUM(DEPENDSON(4, ...), ...)`; `None` when it has none.
pub(super) fn carried(reader: &Reader<'_>, sheet: &SheetRef) -> Option<Cell> {
    let kept: Vec<String> = calls(reader, sheet)
        .into_iter()
        .filter(|(code, _)| matches!(*code, IN_CONTAINER | IN_LIST))
        .map(|(_, call)| diacraft_formula::print(&call))
        .collect();
    if kept.is_empty() {
        return None;
    }
    Some(Cell::with_formula(&format!("SUM({})", kept.join(",")), Some(Value::from_text("0"))))
}

/// The formula with `Sheet.<from>!` naming `Sheet.<to>!` inside the calls that hold members, kinds 1 and 2, and nowhere else: a callout's tie (kind 3 or 6) to a shape
/// that goes is left to name nothing. `None` when nothing is named. The calls are found in the text: they do not nest, so each runs to the next. The references are read
/// from the whole formula, as the parser reads it.
fn rewrite_members(source: &str, map: &HashMap<u32, u32>) -> Option<String> {
    let lower = source.to_ascii_lowercase();
    let starts: Vec<usize> = lower.match_indices("dependson(").map(|(at, _)| at).collect();
    // Whether each call holds members, from the code after its bracket.
    let holds: Vec<bool> = starts
        .iter()
        .map(|start| {
            let code = source.get(start + "dependson(".len()..).unwrap_or_default().trim_start();
            matches!(code.chars().take_while(char::is_ascii_digit).collect::<String>().parse::<u32>(), Ok(1 | 2))
        })
        .collect();
    // A reference is in the last call that begins before it, when one does.
    let in_members = |at: usize| starts.partition_point(|start| *start < at).checked_sub(1).and_then(|k| holds.get(k)).copied().unwrap_or(false);
    let edits: Vec<(usize, usize, String)> = sheet_refs(source)
        .into_iter()
        .filter(|(start, _, _)| in_members(*start))
        .filter_map(|(start, end, id)| map.get(&id).map(|new| (start, end, new.to_string())))
        .collect();
    if edits.is_empty() { None } else { splice(source, edits) }
}

/// Puts the shape `to` where the shape `from` was in every container and list of the page: each `Relationships` formula that holds `Sheet.<from>!` as a member
/// holds `Sheet.<to>!`. One walk of the page, no deeper than the model allows and at most [`MAX_SHAPES_PER_PAGE`] shapes.
pub(super) fn retarget(doc: &mut Document, page: u32, from: u32, to: u32) -> Result<(), Problem> {
    let map: HashMap<u32, u32> = [(from, to)].into_iter().collect();
    let mut hits: Vec<(Vec<u32>, String)> = Vec::new();
    {
        let Some(p) = doc.page(page) else { return Ok(()) };
        let mut stack: Vec<(&ShapeList, usize)> = vec![(&p.shapes, 0)];
        let mut path: Vec<u32> = Vec::new();
        let mut nodes = 0_usize;
        while let Some(frame) = stack.last_mut() {
            let (list, at) = *frame;
            let Some(shape) = list.get(at) else {
                stack.pop();
                continue;
            };
            frame.1 = at.saturating_add(1);
            nodes += 1;
            if nodes > MAX_SHAPES_PER_PAGE {
                return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
            }
            let depth = stack.len();
            path.truncate(depth.saturating_sub(1));
            path.push(u32::try_from(at).unwrap_or(u32::MAX));
            if let Some(FormulaSlot::Local(formula)) = shape.sheet.cell("Relationships").map(|c| &c.formula)
                && let Some(rewritten) = rewrite_members(&formula.source, &map)
            {
                hits.push((path.clone(), rewritten));
            }
            if depth < MAX_SHAPE_DEPTH && !shape.children.is_empty() {
                stack.push((&shape.children, 0));
            }
        }
    }
    for (path, source) in hits {
        let shape = shape_mut(doc, page, &path).ok_or_else(|| Problem::failed("a shape went away"))?;
        let sheet = std::sync::Arc::make_mut(&mut shape.sheet);
        if let Some(old) = sheet.cells.get_mut("Relationships") {
            let mut cell = Cell::with_formula(&source, old.value.clone());
            cell.unit = old.unit.clone();
            *old = cell;
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/shapeops/ties/tests.rs"]
mod tests;
