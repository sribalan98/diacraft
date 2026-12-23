//! Readers for the metafile picture's tests.

use super::MetaPicture;

impl MetaPicture {
    /// How many bitmaps are decoded, and how many wait.
    pub(crate) fn decoded_count(&self) -> usize {
        self.decoded()
    }

    pub(crate) fn decoded(&self) -> usize {
        self.bitmaps.values().filter(|b| b.is_ok()).count()
    }
}
