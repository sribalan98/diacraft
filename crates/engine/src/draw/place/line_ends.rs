//! The ends and the length of a line or a connector, typed: what the Size & Position window's Begin X, Begin Y, End X, End Y and Length fields send
//! (`docs/commands/shapes.md` "The ends and the length of a line").
//!
//! [`set_end`] puts one end at a place on the page ("Resize a 1-D shape by its
//! endpoints"); [`set_length`] moves the free end along the line (as ROTATE-1D-1 turns it). Both are the move of `connector.reconnect` to a point
//! ([`reconnect_unsettled`]): the end's cells become plain places, `Width`, `Angle` and the pin follow (a cell that holds a number only is written,
//! [`follow_ends`]), the route and the label are made again, a hand edit is undone, and the place is carried
//! into the groups' frame. A glued end is refused in words:
//! a plain write would break its glue. **The locks** (`draw/protect.rs`): `LockBegin`, `LockEnd`, and `LockWidth` for either
//! end, refuse in words. Both are for one shape, and Auto Size is the command's (`draw::fit_page`, in the same undo step).

use diacraft_doc::{Document, SheetRef};

use crate::draw::arrange::{SAME_PLACE, apply, glued_ends};
use crate::draw::connectors::{End, Which, reconnect_unsettled};
use crate::draw::pen::oned::follow_ends;
use crate::draw::read::Reader;
use crate::draw::route::P;
use crate::draw::settle::settle;
use crate::draw::{MAX_COORD, Problem, checked, require_shape};

/// The words for an end that is glued.
fn glued_words(id: u32, which: Which) -> String {
    let end = if which == Which::Begin { "begin" } else { "end" };
    format!(
        "the {end} of shape {id} is glued to a shape and follows it: move the shape, or take the glue off with connector.reconnect to a place first"
    )
}

/// The ends of shape `id` in its parent's frame (where the cells hold them) and its parent's frame to the page, for a shape that is a line.
fn line_of(doc: &Document, page: u32, id: u32) -> Result<(SheetRef, diacraft_doc::ShapeRef, P, P), Problem> {
    let at = require_shape(doc, page, id)?;
    let sheet = SheetRef::Shape(at.clone());
    let reader = Reader::new(doc);
    if !reader.is_one_d(&sheet) {
        return Err(Problem::bad(format!("shape {id} is not a line or a connector")));
    }
    let end = |x: &str, y: &str| (reader.number(&sheet, x), reader.number(&sheet, y));
    let ends = (end("BeginX", "BeginY"), end("EndX", "EndY"));
    Ok((sheet, at, ends.0, ends.1))
}

/// Puts the end `which` of line `id` at (`x`, `y`) on the page, in the page's drawing units; a coordinate left out keeps its place.
/// → whether anything changed: an end that is at the place already is left alone. An end that is glued is an error.
pub fn set_end(doc: &mut Document, page: u32, id: u32, which: Which, x: Option<f64>, y: Option<f64>) -> Result<bool, Problem> {
    if x.is_none() && y.is_none() {
        return Err(Problem::bad("give `x`, `y` or both"));
    }
    let wanted = (x.map(|v| checked("x", v)).transpose()?, y.map(|v| checked("y", v)).transpose()?);
    let (sheet, at, begin, finish) = line_of(doc, page, id)?;
    let (begin_glued, end_glued) = glued_ends(doc, page, id);
    if if which == Which::Begin { begin_glued } else { end_glued } {
        return Err(Problem::failed(glued_words(id, which)));
    }
    // `LockBegin`, `LockEnd`, and a line's `LockWidth`, leave the end where it is.
    if let Some(refusal) = crate::draw::protect::end_refusal(doc, page, id, which == Which::Begin)? {
        return Err(refusal);
    }
    let (cells, to) = {
        let reader = Reader::new(doc);
        let cells = if which == Which::Begin { begin } else { finish };
        // The place on the page with the coordinates given, and then in the frame the cells are in.
        let now = reader.parent_to_page(&at, cells);
        let to = reader.point_from_page(&at, (wanted.0.unwrap_or(now.0), wanted.1.unwrap_or(now.1)));
        (cells, to)
    };
    if (to.0 - cells.0).abs() <= SAME_PLACE && (to.1 - cells.1).abs() <= SAME_PLACE {
        return Ok(false);
    }
    move_end(doc, page, id, &sheet, which, to)?;
    Ok(true)
}

/// Gives line `id` the length `length`, in the page's drawing units, keeping its direction and the end that stays. → whether
/// anything changed: a line of that length already is left alone. A length of 0 or less, and a line with both ends glued, are errors.
pub fn set_length(doc: &mut Document, page: u32, id: u32, length: f64) -> Result<bool, Problem> {
    if !length.is_finite() || length <= 0.0 || length > MAX_COORD {
        return Err(Problem::bad(format!("`length` must be more than 0 and at most {MAX_COORD}")));
    }
    let (sheet, _, begin, finish) = line_of(doc, page, id)?;
    let (begin_glued, end_glued) = glued_ends(doc, page, id);
    if begin_glued && end_glued {
        return Err(Problem::failed(format!("both ends of shape {id} are glued: the shapes it joins set its length")));
    }
    let (dx, dy) = (finish.0 - begin.0, finish.1 - begin.1);
    let now = dx.hypot(dy);
    if (now - length).abs() <= SAME_PLACE {
        return Ok(false);
    }
    // The direction from the begin to the end; a line of no length has none by its ends and keeps its `Angle`.
    let direction = if now > SAME_PLACE {
        (dx / now, dy / now)
    } else {
        let angle = Reader::new(doc).number(&sheet, "Angle");
        (angle.cos(), angle.sin())
    };
    // The end that is not glued moves; with the end glued it is the begin, else the end.
    let (which, to) = if end_glued {
        (Which::Begin, (finish.0 - direction.0 * length, finish.1 - direction.1 * length))
    } else {
        (Which::End, (begin.0 + direction.0 * length, begin.1 + direction.1 * length))
    };
    let to = (checked("length", to.0)?, checked("length", to.1)?);
    // The end that moves is held by its own lock, and a line's `LockWidth` keeps its length.
    if let Some(refusal) = crate::draw::protect::end_refusal(doc, page, id, which == Which::Begin)? {
        return Err(refusal);
    }
    move_end(doc, page, id, &sheet, which, to)?;
    Ok(true)
}

/// Puts the end `which` of line `id` (at `sheet`) at `to`, in its parent's frame, with the cells of its frame that follow the ends, and settles the line.
fn move_end(doc: &mut Document, page: u32, id: u32, sheet: &SheetRef, which: Which, to: P) -> Result<(), Problem> {
    let before = doc.clone();
    let mut frame = Vec::new();
    {
        let reader = Reader::new(doc);
        let end = |x: &str, y: &str| (reader.number(sheet, x), reader.number(sheet, y));
        let ends = match which {
            Which::Begin => [to, end("EndX", "EndY")],
            Which::End => [end("BeginX", "BeginY"), to],
        };
        follow_ends(&reader, sheet, ends, &mut frame);
    }
    apply(doc, frame)?;
    reconnect_unsettled(doc, page, id, which, &End::Point { x: to.0, y: to.1 })?;
    settle(doc, &before, page, &[id], &[])
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/place/line_ends/tests.rs"]
mod tests;
