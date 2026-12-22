//! A connector whose two ends would be glued to one connection point of one shape has no length and draws no arrowhead: the commands refuse it in words.
//!
//! A loop is made between two different points of a shape, or with no point named, when the engine takes the shape's sides.

use diacraft_doc::Document;

use crate::draw::Problem;
use crate::draw::connectors::{End, TO_PART_BASE, Which};

/// What the refusal says to do instead.
const INSTEAD: &str = "name two different points, or none";

/// Whether a new connector from `begin` to `end` names one connection point of one shape at both ends. → the refusal in words.
pub(crate) fn new_connector(begin: &End, end: &End) -> Result<(), Problem> {
    match (begin, end) {
        (End::Shape { id, point: Some(first) }, End::Shape { id: other, point: Some(second) }) if id == other && first == second => {
            Err(Problem::bad(format!("both ends name connection point {first} of shape {id}, so the connector would have no length: {INSTEAD}")))
        }
        _ => Ok(()),
    }
}

/// Whether the end `which` of connector `connector` would be glued to the connection point `target` names, when its other end is glued to that point already. → the refusal in words.
pub(crate) fn moved_end(doc: &Document, page: u32, connector: u32, which: Which, target: &End) -> Result<(), Problem> {
    let End::Shape { id, point: Some(point) } = *target else { return Ok(()) };
    let other = match which {
        Which::Begin => Which::End,
        Which::End => Which::Begin,
    };
    let Some(held) = doc.page(page) else { return Ok(()) };
    let at_it = held.connects.iter().any(|row| {
        row.from_sheet == connector
            && matches!(row.from_cell.as_deref(), Some(cell) if cell == other.x_cell() || cell == other.y_cell())
            && row.to_sheet == id
            && row.to_part.and_then(|part| part.checked_sub(TO_PART_BASE)) == Some(point)
    });
    if at_it {
        return Err(Problem::bad(format!(
            "the other end of connector {connector} is at connection point {point} of shape {id}, so the connector would have no length: {INSTEAD}"
        )));
    }
    Ok(())
}
