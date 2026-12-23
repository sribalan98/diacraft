//! Why a list is not the whole.

use super::{MAX_FINDINGS, MAX_SHAPES_WALKED};

/// Why a list is not the whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cut {
    /// [`MAX_FINDINGS`] were found.
    Findings,
    /// [`MAX_SHAPES_WALKED`] shapes were walked.
    Shapes,
}

impl Cut {
    pub fn words(self) -> String {
        match self {
            Cut::Findings => format!("the list stops at {MAX_FINDINGS} findings; put these right and check again"),
            Cut::Shapes => format!("the check looked at the first {MAX_SHAPES_WALKED} shapes only"),
        }
    }
}
