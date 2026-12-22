//! The path is broken: it is drawn as its frame.

use crate::error::OdgError;

/// The path is broken: it is drawn as its frame.
#[derive(Debug)]
pub(super) enum PathFault {
    Malformed,
    Error(OdgError),
}

impl From<OdgError> for PathFault {
    fn from(e: OdgError) -> PathFault {
        PathFault::Error(e)
    }
}
