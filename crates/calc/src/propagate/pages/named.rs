//! What the formulas of a sheet say of the pages they read: the listing's entry for the sheet (and what one formula says, for a cell).

use std::collections::HashSet;
use std::sync::Arc;

use crate::rules::KEY_BYTES;

use super::{Designator, ListReads, Unpaged};

/// What the formulas of a sheet say of the pages they read: the listing's entry for the sheet (and what one formula says, for a cell).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Named {
    /// The pages the formulas name, each once, in the order met. Shared by the instances that inherit them from a master shape.
    pub(super) names: Arc<[Designator]>,
    /// A formula calls `EVALTEXT` or `EVALCELL`: it works a text out as a formula, which may name any page. The sheet is read as naming every page.
    pub(super) wild: bool,
    /// A formula calls `PAGENAME`, `PAGENUMBER`, `PAGECOUNT` or `BKGPAGENAME`: it reads the list of pages with no name in its text, the names of the pages or their order.
    pub(super) list: ListReads,
    /// A formula names the document's sheet, a style's or a master's.
    pub(super) unpaged: Unpaged,
}

impl Named {
    pub(super) fn is_empty(&self) -> bool {
        self.names.is_empty() && !self.wild && !self.list.any() && !self.unpaged.any()
    }

    /// What the entry is charged, as accounted: its place and a quarter of one for each name.
    pub(super) fn bytes(&self) -> u64 {
        KEY_BYTES.saturating_add((self.names.len() as u64).saturating_mul(KEY_BYTES / 4))
    }

    /// What this says of the sheets no page holds that `gates` lets through.
    pub(super) fn masked(self, gates: Unpaged) -> Named {
        Named { unpaged: self.unpaged.and(gates), ..self }
    }

    /// What this and `other` say together.
    pub(super) fn with(&self, other: &Named) -> Named {
        let mut names: Vec<Designator> = self.names.to_vec();
        let mut known: HashSet<&Designator> = self.names.iter().collect();
        for one in other.names.iter() {
            if known.insert(one) {
                names.push(one.clone());
            }
        }
        Named { names: names.into(), wild: self.wild || other.wild, list: self.list.or(other.list), unpaged: self.unpaged.or(other.unpaged) }
    }
}
