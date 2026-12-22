//! Where a face's bytes live.

use std::sync::Arc;

use skrifa::font::Blob;

/// Where a face's bytes live.
#[derive(Clone)]
pub(crate) enum FontBytes {
    Static(&'static [u8]),
    Shared(Arc<Vec<u8>>),
}

impl FontBytes {
    pub(super) fn get(&self) -> &[u8] {
        match self {
            FontBytes::Static(b) => b,
            FontBytes::Shared(b) => b.as_slice(),
        }
    }

    /// The same bytes as the font reader's data. It shares them: nothing is copied.
    pub(crate) fn blob(&self) -> Blob {
        match self {
            FontBytes::Static(b) => Blob::Static(b),
            FontBytes::Shared(b) => Blob::Shared(b.clone()),
        }
    }
}
