//! What `stencil.open` says where the open stencils have no room for one more.

use crate::error::{Result, failed};
use crate::stencil::{AddError, MAX_OPEN_ITEMS, MAX_OPEN_MEDIA_BYTES, MAX_OPEN_STENCILS, MAX_OPEN_XML_BYTES};
use crate::{EngineError, Session};

/// The command whose refusals these are.
const ID: &str = "stencil.open";

/// What a bundled stencil that would not fit beside the open ones is refused with.
pub(super) const NO_ROOM: &str = "the open stencils together would hold more than one drawing file may: close one with stencil.close first";

/// Refuses, in words, when no more stencils may be opened.
pub(super) fn refuse_if_full(s: &Session) -> Result<()> {
    s.stencils().room_for_one().map_err(|_| too_many())
}

/// What is said of a stencil file that the open stencils do not take.
pub(super) fn file_refused(why: AddError) -> EngineError {
    match why {
        AddError::TooMany => too_many(),
        AddError::TooMuch => failed(
            ID,
            format!(
                "the open stencils together would hold more than one drawing file may ({} MiB of XML, {} million items and {} MiB of pictures): close one with stencil.close first",
                MAX_OPEN_XML_BYTES / (1024 * 1024),
                MAX_OPEN_ITEMS / 1_000_000,
                MAX_OPEN_MEDIA_BYTES / (1024 * 1024)
            ),
        ),
    }
}

/// What is said of a bundled stencil that the open stencils do not take.
pub(super) fn bundled_refused(why: AddError) -> EngineError {
    match why {
        AddError::TooMany => too_many(),
        AddError::TooMuch => failed(ID, NO_ROOM),
    }
}

fn too_many() -> EngineError {
    failed(ID, format!("{MAX_OPEN_STENCILS} stencils are open, and that is the most: close one with stencil.close first"))
}
