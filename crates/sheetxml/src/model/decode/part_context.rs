//! What the document part of a package says that every other part of it is read against: the record of each blob.

use std::collections::HashMap;
use std::sync::Arc;

use super::super::{BlobRecord, PartLists};

/// What the document part of a package says that every other part of it is read against: the record of each blob. Made once of the lists, and given to every
/// later read of one part ([`decode_master_part`](crate::model::decode::decode_master_part), [`decode_page_part`](crate::model::decode::decode_page_part)).
#[derive(Clone, Debug)]
pub struct PartContext {
    pub(super) records: Arc<HashMap<u32, BlobRecord>>,
}

impl PartContext {
    /// The context of a package whose document part lists `lists`.
    #[must_use]
    pub fn new(lists: &PartLists) -> PartContext {
        PartContext { records: Arc::new(lists.blobs.iter().map(|r| (r.id.0, r.clone())).collect()) }
    }
}
