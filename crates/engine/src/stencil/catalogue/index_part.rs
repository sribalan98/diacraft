//! What the index finds a master by.

use std::collections::HashMap;

use crate::stencil::family::Family;
use crate::stencil::{MasterSpec, StencilSpec, line_ends};

use super::index::Indexed;
use super::{aliases, simple, work};

/// What the index finds a master by.
pub(super) struct Index {
    /// The exact id of every shipped master and of every hidden line end, the first of an id.
    pub(super) ids: HashMap<&'static str, &'static MasterSpec>,
    /// The id and the name of every shipped master in the compared form, the shown masters' first, then the aliases', then the hidden masters': the first of each.
    pub(super) keys: HashMap<Box<str>, &'static MasterSpec>,
}

impl Index {
    /// The index of the `count` masters `masters`, given as (id, name, hidden, master), of the hidden line ends and of the aliases held everywhere, `everywhere` as (key, id of the master);
    /// `None` when the masters are more than `cap`.
    fn new(
        count: usize,
        cap: usize,
        masters: impl Iterator<Item = (&'static str, &'static str, bool, &'static MasterSpec)>,
        everywhere: impl Iterator<Item = (&'static str, &'static str)>,
    ) -> Option<Index> {
        let count = count.saturating_add(line_ends::MASTERS.len());
        if count > cap {
            return None;
        }
        let mut ids: HashMap<&'static str, &'static MasterSpec> = HashMap::with_capacity(count);
        let mut keys: HashMap<Box<str>, &'static MasterSpec> = HashMap::with_capacity(count.saturating_mul(2));
        let mut hidden: Vec<(&'static str, &'static str, &'static MasterSpec)> = Vec::new();
        for (id, name, is_hidden, master) in masters {
            work::indexed();
            ids.entry(id).or_insert(master);
            if is_hidden {
                hidden.push((id, name, master));
                continue;
            }
            for key in [simple(id), simple(name)] {
                keys.entry(key.into_boxed_str()).or_insert(master);
            }
        }
        for master in line_ends::MASTERS.iter() {
            work::indexed();
            ids.entry(master.id).or_insert(master);
        }
        for (key, of) in everywhere {
            if let Some(target) = ids.get(of).copied() {
                keys.entry(simple(key).into_boxed_str()).or_insert(target);
            }
        }
        for (id, name, master) in hidden {
            for key in [simple(id), simple(name)] {
                keys.entry(key.into_boxed_str()).or_insert(master);
            }
        }
        Some(Index { ids, keys })
    }

    /// The index of `stencils` as their tables give them.
    pub(super) fn of_tables(stencils: &'static [StencilSpec], families: &'static [&'static Family], cap: usize) -> Option<Index> {
        let count = stencils.iter().map(|s| s.masters().len()).fold(0, usize::saturating_add);
        let masters = stencils.iter().flat_map(|s| s.masters()).map(|m| (m.id, m.name, m.is_hidden(), m));
        Index::new(count, cap, masters, aliases(families).filter(|a| a.stencil.is_none()).map(|a| (a.key, a.master)))
    }

    /// The index of the records of the stencil index.
    pub(super) fn of_records(indexed: &Indexed, cap: usize) -> Option<Index> {
        let masters = indexed.rows.iter().map(|(_, record, spec)| (spec.id, record.name.as_str(), record.hidden, *spec));
        let everywhere = indexed.aliases.iter().filter(|named| named.alias.scope.is_none()).map(|named| (named.alias.key.as_str(), named.master.id));
        Index::new(indexed.rows.len(), cap, masters, everywhere)
    }
}

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/catalogue/index_part/seams.rs"]
mod seams;
