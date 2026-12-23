//! The change of the frame of a shape of the file, with its flips.

use crate::write::WriteError;
use crate::write::changes::compare::{Flip, FrameChange, Pair, flip_of, frame_change};
use crate::write::elements::own;

/// The frame change of the shape and its flips.
pub(in crate::write::changes::compare) fn frame_and_flip(
    pair: &Pair<'_>,
    one_d: bool,
    group: bool,
) -> Result<(FrameChange, Option<Flip>), WriteError> {
    let written = !group && pair.pose_may_differ;
    if written && own::frame_lost_a_number(&pair.base.shape.sheet, &pair.doc.shape.sheet) {
        return Err(WriteError::Unsupported("a position, size or turn cell that is not a number"));
    }
    let frame = if written { frame_change(pair, one_d)? } else { FrameChange::None };
    let flip = match &frame {
        FrameChange::Reshape { pose, .. } if !group && !one_d => Some(flip_of(pair, pose)?),
        _ => None,
    };
    Ok((frame, flip))
}
