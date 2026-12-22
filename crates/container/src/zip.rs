//! The ZIP layer: reading an archive and writing one.

pub mod inflate;

pub(crate) mod dir;
pub(crate) mod read;
pub(crate) mod write;

pub use read::{Archive, Detached, Entry, IntoDone, IntoJob, Judge, Method, Plain, Verdict, directory_rows};
pub use write::{Add, ArchiveWriter, Copied, CopyAccount, Dropped, Pack, Packed, Workers, copy_account, copy_account_counted, pack};

use std::sync::Arc;

/// The bytes of an entry or a part: owned by this write or read, or shared with the caller.
pub enum Bytes {
    Owned(Vec<u8>),
    Shared(Arc<[u8]>),
}

impl Bytes {
    /// The bytes held.
    pub fn bytes(&self) -> &[u8] {
        match self {
            Bytes::Owned(bytes) => bytes,
            Bytes::Shared(bytes) => bytes,
        }
    }
}
