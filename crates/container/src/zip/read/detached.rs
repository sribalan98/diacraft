//! An [`Archive`] that holds none of the bytes it was read from ([`Archive::detach`]): the rows, what was judged of them, which have been read and what that came to.

use crate::ContainerError;
use crate::zip::dir::corrupt;

use super::{Archive, Entry, Tail};

/// An [`Archive`] that holds none of the bytes it was read from ([`Archive::detach`]): the rows, what was judged of them, which have been read and what
/// that came to. It is the archive again once it is given the same bytes ([`Detached::attach`]).
pub struct Detached {
    pub(super) len: usize,
    pub(super) entries: Vec<Entry>,
    pub(super) read: Vec<bool>,
    pub(super) rows: usize,
    pub(super) after: usize,
    pub(super) directory_start: usize,
    pub(super) starts: Vec<usize>,
    pub(super) tail: Tail,
    pub(super) max_ratio: u64,
    pub(super) max_package_bytes: u64,
    pub(super) total: u64,
}

impl Detached {
    /// The archive again, over `bytes`, which are the bytes it was read from. Nothing is read: the directory is the one that was judged, and the
    /// package total is where it was left. Bytes of another length are `zip_corrupt`.
    pub fn attach(self, bytes: &[u8]) -> Result<Archive<'_>, ContainerError> {
        if bytes.len() != self.len {
            return Err(corrupt("the bytes are not the ones the archive was read from".to_owned()));
        }
        Ok(Archive {
            bytes,
            entries: self.entries,
            read: self.read,
            rows: self.rows,
            after: self.after,
            directory_start: self.directory_start,
            starts: self.starts,
            tail: self.tail,
            max_ratio: self.max_ratio,
            max_package_bytes: self.max_package_bytes,
            total: self.total,
            scratch: Vec::new(),
        })
    }
}
