//! What the own format's tests read that the program does not: the memory a read of the file may hold.

use crate::limits::{directory_bytes, pools};
use crate::{Limits, NativeError};

impl Limits {
    /// What a read of the file `bytes` at these limits may hold at once, beside what the process holds before it opens anything: the file, its directory, the four pools and the
    /// document part's tree up to what no pool counts. **Never more than [`Limits::max_memory`]**: the pools are shared out of what the file, the directory and that
    /// tree leave of it. A file that leaves no room is refused here, in the words of the read.
    pub fn read_peak(&self, bytes: &[u8]) -> Result<u64, NativeError> {
        let held = pools(self, bytes)?.held_bytes();
        Ok(u64::try_from(bytes.len()).unwrap_or(u64::MAX).saturating_add(directory_bytes(bytes, &self.container)).saturating_add(held))
    }
}
