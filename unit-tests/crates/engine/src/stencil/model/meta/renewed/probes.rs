//! Probes of the renewed masters for the tests of other modules: the ordinal the resized list gives a master.

use super::RESIZED;

/// The ordinal the resized list gives the master `id`, if it is one of the masters 0.2.7 changed.
pub(crate) fn resized_ordinal_of(id: &str) -> Option<u16> {
    RESIZED.binary_search_by_key(&id, |(held, _)| held).ok().and_then(|at| RESIZED.get(at)).map(|(_, ordinal)| *ordinal)
}
