//! What an entry is given as: lent for the call, given with its bytes, or shared with the model.

use std::sync::Arc;

/// What an entry is given as: lent for the call, given with its bytes, or shared with the model.
pub(super) enum Input<'d> {
    Lent(&'d [u8]),
    Owned(Vec<u8>),
    Shared(Arc<[u8]>),
}

impl Input<'_> {
    pub(super) fn bytes(&self) -> &[u8] {
        match self {
            Input::Lent(bytes) => bytes,
            Input::Owned(bytes) => bytes,
            Input::Shared(bytes) => bytes,
        }
    }
}
