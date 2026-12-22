//! The bytes an entry's data is written as.

use crate::zip::read::Method;

/// The bytes an entry's data is written as.
pub(super) enum Body<'d> {
    Stored(&'d [u8]),
    Deflated(Vec<u8>),
}

impl Body<'_> {
    pub(super) fn method(&self) -> Method {
        match self {
            Body::Stored(_) => Method::Stored,
            Body::Deflated(_) => Method::Deflated,
        }
    }

    pub(super) fn bytes(&self) -> &[u8] {
        match self {
            Body::Stored(data) => data,
            Body::Deflated(bytes) => bytes,
        }
    }
}
