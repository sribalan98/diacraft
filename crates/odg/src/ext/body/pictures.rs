//! The pictures a document file lists, by the number each is named by: what the codec asks for the bytes of a picture it reads.

use diacraft_sheetxml::model::{BlobId, BlobSource};
use std::collections::HashMap;
use std::sync::Arc;

/// The pictures a document file lists, by the number each is named by: what the codec asks for the bytes of a picture it reads.
#[derive(Default)]
pub(crate) struct Pictures(pub(super) HashMap<u32, Arc<[u8]>>);

impl BlobSource for Pictures {
    fn get(&self, id: BlobId) -> Option<Arc<[u8]>> {
        self.0.get(&id.0).cloned()
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/ext/body/pictures/tests.rs"]
mod tests;
