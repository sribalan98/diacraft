//! The kinds as they were last read.

use diacraft_engine::doc::lang::Tag;

use super::Kinds;

/// The kinds as they were last read.
#[derive(Debug, Default)]
pub(crate) struct KindsCache {
    pub(super) key: Option<KindsKey>,
    pub(super) kinds: Kinds,
}

/// The drawing's generation and revision and the editing languages the kinds were read for.
type KindsKey = (u64, u64, Vec<Tag>);

impl KindsCache {
    /// The kinds read last, for a part of the window that cannot read them itself.
    pub(crate) fn kinds(&self) -> Kinds {
        self.kinds
    }
}
