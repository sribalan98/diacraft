//! The connection points of a new picture as the `draw:glue-point` elements of its frame.
//!
//! A frame has the four points ODF gives every shape, at the middles of its sides, which the reader gives back as the rows 0 to 3. A picture whose rows are others (a picture of a VSDX file has its points
//! where its author put them) says each of them with an element, as a drawn line does, and its style says that they are its own (`diacraft:glue="own"`): a connector glued to one ends
//! there in other programs too, whatever its number.

use super::super::geometry::{GlueFrame, GluePoint, glue_point_attributes, glue_points_of};
use super::{Editor, KeptMarkup, NewShape, WriteError, is_new_picture, rebuilt_connection};
use crate::read::Boxed;
use crate::write::markup::emit::Pfx;

/// The points the picture `n` writes, one for each row of its `Connection` section, row r with the id r + 4, and the frame LibreOffice measures them in. `None` for any other shape, for a picture whose rows
/// its markup gives back as they are ([`rebuilt_connection`]), and for one whose rows no element can say.
pub(super) fn of(n: &NewShape, model_path: bool) -> Option<(Vec<GluePoint>, GlueFrame)> {
    let sheet = &*n.shape.sheet;
    if !is_new_picture(&n.shape) || rebuilt_connection(sheet, model_path) {
        return None;
    }
    let frame = GlueFrame::on_page(sheet, n.outer_turn.then(sheet)?, Boxed::Frame)?;
    let points = glue_points_of(sheet)?;
    let said = points.iter().enumerate().all(|(row, point)| glue_point_attributes(row.saturating_add(4), point, &frame).is_some());
    said.then_some((points, frame))
}

/// Puts the elements of the points of `n` ([`of`]) in `out`, after the frame's content and what the frame keeps of its file: LibreOffice reads none that stands before the picture. Nothing for another shape.
pub(super) fn put(ed: &mut Editor<'_, '_>, out: &mut KeptMarkup, n: &NewShape, pfx: &Pfx) -> Result<(), WriteError> {
    if let Some((points, frame)) = of(n, ed.work.model_path) {
        ed.work.charge_steps(points.len())?;
        out.after.push_str(&ed.glue_elements_of(&points, &frame, pfx)?);
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/elements/shapes/picture_glue/tests.rs"]
mod tests;
