//! Seams for the tests of this crate and the crates above: the cap of code-point ranges kept from `cmap` tables.

use super::Budgets;

impl Budgets {
    pub(crate) fn with_ranges_cap(mut self, ranges_cap: u64) -> Budgets {
        self.ranges_cap = ranges_cap;
        self
    }
}
