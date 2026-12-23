//! The reads made to catalogue one file: each range is read once, and the total is capped.

/// The most bytes read from the disk to catalogue one file, whatever it claims: a collection of 64 faces that each name a megabyte.
#[cfg(not(target_arch = "wasm32"))]
const MAX_CATALOGUE_BYTES_PER_FILE: u64 = 16 << 20;

/// The reads made to catalogue one file: each range is read once, and the total is capped.
#[cfg(not(target_arch = "wasm32"))]
pub(super) struct FileReads {
    pub(super) file: std::fs::File,
    pub(super) size: u64,
    pub(super) cache: std::collections::HashMap<(u64, usize), Option<Vec<u8>>>,
    pub(super) spent: u64,
}

#[cfg(not(target_arch = "wasm32"))]
impl FileReads {
    /// `len` bytes at `offset`, or `None` if the file is too short, the read fails or the file's byte budget is spent. A range read
    /// before is not read again: the faces of a collection share tables, and a hostile one may name the same megabyte many times.
    pub(super) fn at(&mut self, offset: u64, len: usize) -> Option<Vec<u8>> {
        use std::io::{Read, Seek, SeekFrom};
        if let Some(hit) = self.cache.get(&(offset, len)) {
            return hit.clone();
        }
        let got = (|| {
            if offset.checked_add(len as u64)? > self.size || self.spent.checked_add(len as u64)? > MAX_CATALOGUE_BYTES_PER_FILE {
                return None;
            }
            self.spent += len as u64;
            crate::work::file_bytes(len as u64);
            let mut buf = vec![0; len];
            self.file.seek(SeekFrom::Start(offset)).ok()?;
            self.file.read_exact(&mut buf).ok()?;
            Some(buf)
        })();
        if self.cache.len() < 4096 {
            self.cache.insert((offset, len), got.clone());
        }
        got
    }
}
