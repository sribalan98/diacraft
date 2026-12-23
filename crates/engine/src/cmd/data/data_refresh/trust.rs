//! Whose files a call says the person said yes to.

use std::collections::HashSet;

/// Whose files a call says the person said yes to.
pub(super) enum Trust {
    None,
    All,
    Of(HashSet<u32>),
}

impl Trust {
    pub(super) fn gives(&self, set: u32) -> bool {
        match self {
            Trust::None => false,
            Trust::All => true,
            Trust::Of(ids) => ids.contains(&set),
        }
    }
}
