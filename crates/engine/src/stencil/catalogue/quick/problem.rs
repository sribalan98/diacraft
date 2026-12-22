//! Why the data cannot be read or changed.

use super::{MAX_DATA_BYTES, MAX_KEY_BYTES, MAX_QUICK_PER_STENCIL, MAX_QUICK_STENCILS};

/// Why the data cannot be read or changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    /// The drawing's data says something this build cannot read: it is left as it is.
    Unreadable,
    /// A group for one more stencil than the data holds.
    TooManyStencils,
    /// More Quick Shapes in one stencil than it holds.
    TooMany,
    /// The drawing's extension data is of a version this build does not change.
    NotKept,
    /// A stencil's or a master's key the data cannot hold (empty, past [`MAX_KEY_BYTES`], or with a control character).
    BadKey,
    /// What would be written would not read back the same (past [`MAX_DATA_BYTES`], say).
    Unwritable,
}

impl Problem {
    /// The refusal, in words.
    pub fn words(self) -> String {
        match self {
            Problem::Unreadable => "this drawing holds Quick Shapes data that this build cannot read (it is kept as it is), so its Quick Shapes cannot be changed".to_owned(),
            Problem::TooManyStencils => format!("the drawing holds the Quick Shapes of {MAX_QUICK_STENCILS} stencils, which is the most: reset one with stencil.reset first"),
            Problem::TooMany => format!("a stencil holds at most {MAX_QUICK_PER_STENCIL} Quick Shapes: remove one with stencil.remove_quick first"),
            Problem::NotKept => "this drawing holds extension data of a version this build does not change (it is kept as it is), so its Quick Shapes cannot be kept in it".to_owned(),
            Problem::BadKey => format!(
                "the drawing's Quick Shapes data names a stencil and a master by a key of 1 to {MAX_KEY_BYTES} bytes with no control character, and this one has none such"
            ),
            Problem::Unwritable => {
                format!("the Quick Shapes would take more than the {} KiB of data a drawing holds, or would not read back as they are, so they are not changed", MAX_DATA_BYTES / 1024)
            }
        }
    }
}
