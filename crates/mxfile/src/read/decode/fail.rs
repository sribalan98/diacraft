//! Why a compressed page gave no model.

use super::Step;
use crate::error::DrawioError;

/// Why a compressed page gave no model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fail {
    /// The page fails a step: it is empty, with a warning, and the file goes on.
    Undecodable {
        /// The step that failed.
        step: Step,
        /// What was wrong, in words.
        why: &'static str,
    },
    /// The page passes a cap or holds a document type: the open ends.
    Refused(DrawioError),
}

impl From<DrawioError> for Fail {
    fn from(e: DrawioError) -> Fail {
        Fail::Refused(e)
    }
}
