//! A cursor over the optional data of an object: each piece is taken only when it is all there.

/// A cursor over the optional data of an object: each piece is taken only when it is all there.
pub(super) struct Cursor {
    pub(super) at: usize,
    pub(super) len: usize,
}

impl Cursor {
    /// The offset of the next `n` bytes, which are then passed.
    pub(super) fn take(&mut self, n: usize) -> Option<usize> {
        let here = self.at;
        let end = here.checked_add(n)?;
        if end > self.len {
            return None;
        }
        self.at = end;
        Some(here)
    }

    /// As `take`, only when `flags` has `bit`.
    pub(super) fn take_if(&mut self, flags: u32, bit: u32, n: usize) -> Option<Option<usize>> {
        if flags & bit == 0 { Some(None) } else { self.take(n).map(Some) }
    }
}

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/metafile/src/plus/cursor/kani_k3.rs"]
mod kani_k3;
