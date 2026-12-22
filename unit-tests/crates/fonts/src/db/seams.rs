//! Seams for the tests of this crate and the crates above: the font database with its own scan time, byte limits and range limit.

use std::path::PathBuf;

use super::FontDb;
use crate::catalog::{Budgets, MAX_ENTRIES, Origin};

impl FontDb {
    /// As [`FontDb::with_font_dirs`] with a time of its own for the scan, for tests that cannot wait for eight seconds.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn with_font_dirs_for(dirs: &[PathBuf], scan_time: std::time::Duration) -> FontDb {
        let mut entries = FontDb::built_in();
        crate::system::scan_for(dirs, Origin::System, MAX_ENTRIES, &mut entries, scan_time);
        FontDb::build(entries)
    }

    /// Change the two byte limits (whole files held, `cmap` bytes read), for tests that cannot make a gigabyte of fonts. Call it
    /// before the database is used.
    pub fn with_byte_limits(mut self, held: u64, indexed: u64) -> FontDb {
        self.budgets = Budgets::with_caps(held, indexed);
        self
    }

    /// Change the most ranges of code points kept from `cmap` tables, for the same tests. Call it before the database is used.
    pub fn with_range_limit(mut self, ranges: u64) -> FontDb {
        self.budgets = std::mem::take(&mut self.budgets).with_ranges_cap(ranges);
        self
    }
}
