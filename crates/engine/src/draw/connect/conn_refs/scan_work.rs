//! The work of one call, counted as it is done, and its caps.

use super::TOO_MANY;
use crate::draw::Problem;

/// The most formula cells one call looks at, over the page and its shapes.
pub const MAX_SCAN_CELLS: usize = 4_000_000;

/// The most bytes of formula text one call scans.
pub const MAX_SCAN_BYTES: usize = 64 * 1024 * 1024;

/// The most `Connect` rows one call rewrites: the glued ends of one shape (as Change Shape's `MAX_RECONNECTED_ENDS`).
pub const MAX_RENUMBERED_ENDS: usize = 4_096;

/// The work of one call, counted as it is done, and its caps.
#[derive(Clone, Debug)]
pub struct ScanWork {
    /// The formula cells looked at: every formula of the page, one each.
    pub cells: usize,
    /// The bytes of formula text passed over, the pass that knows a formula names the section, the scan of the ones that do, and the bytes written.
    pub bytes: usize,
    /// The `Connect` rows rewritten.
    pub ends: usize,
    max_cells: usize,
    max_bytes: usize,
    max_ends: usize,
}

impl ScanWork {
    /// A call's work with the caps of the design: [`MAX_SCAN_CELLS`], [`MAX_SCAN_BYTES`] and [`MAX_RENUMBERED_ENDS`].
    pub fn new() -> ScanWork {
        ScanWork::limited(MAX_SCAN_CELLS, MAX_SCAN_BYTES, MAX_RENUMBERED_ENDS)
    }

    /// A call's work with caps of its own, lower than the design's: for a caller that holds a tighter limit, and the tests of what a refusal says.
    pub fn limited(max_cells: usize, max_bytes: usize, max_ends: usize) -> ScanWork {
        ScanWork { cells: 0, bytes: 0, ends: 0, max_cells, max_bytes, max_ends }
    }

    /// Charges the look at one formula cell of `bytes` bytes: refused, with nothing charged, when the cell or its bytes are past the caps.
    pub(super) fn charge_cell(&mut self, bytes: usize) -> Result<(), Problem> {
        if self.cells >= self.max_cells || bytes > self.bytes_left() {
            return Err(Problem::failed(TOO_MANY));
        }
        self.cells = self.cells.saturating_add(1);
        self.bytes = self.bytes.saturating_add(bytes);
        Ok(())
    }

    pub(super) fn bytes_left(&self) -> usize {
        self.max_bytes.saturating_sub(self.bytes)
    }

    /// Charges one `Connect` row to be rewritten for shape `shape`.
    pub(super) fn charge_end(&mut self, shape: u32) -> Result<(), Problem> {
        if self.ends >= self.max_ends {
            return Err(Problem::failed(format!("more than {} connector ends are glued to the points of shape {shape}", self.max_ends)));
        }
        self.ends = self.ends.saturating_add(1);
        Ok(())
    }
}

impl Default for ScanWork {
    fn default() -> ScanWork {
        ScanWork::new()
    }
}
