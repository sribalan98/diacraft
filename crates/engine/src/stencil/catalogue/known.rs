//! What the families say of masters, by identity.

use std::collections::HashMap;

use crate::stencil::family::{Family, ShapeChange};
use crate::stencil::meta::Catalog;

/// What the families say of masters, by identity.
#[derive(Default)]
pub(super) struct Known {
    pub(super) catalog: HashMap<(u16, u16), &'static Catalog>,
    pub(super) finishers: HashMap<(u16, u16), ShapeChange>,
}

impl Known {
    pub(super) fn new(families: &'static [&'static Family]) -> Known {
        let mut known = Known::default();
        for family in families {
            for (identity, catalog) in family.catalog {
                known.catalog.entry(*identity).or_insert(catalog);
            }
            let Some(finish) = family.finish else { continue };
            let own = family.stencils.iter().flat_map(|s| s.masters()).map(|m| m.identity);
            for identity in own.chain(family.catalog.iter().map(|(identity, _)| *identity)) {
                known.finishers.entry(identity).or_insert(finish);
            }
        }
        known
    }
}
