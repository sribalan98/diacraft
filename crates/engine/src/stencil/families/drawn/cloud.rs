//! Cloud General (`cloud`, GUID series 19): the stencil of the first batches that was registered as Cloud Services with no masters. The generic cloud family
//! (`family_cloud`) fills it: its 46 masters (identities `(19, 1)` to `(19, 46)`), their names, glyphs, search words and finisher are the
//! family's, and this module keeps the stencil's line in the catalogue's first list.

pub(in crate::stencil) use crate::stencil::family_cloud::GENERAL as MASTERS;

/// The search words of the master with this id, space separated, or `""`: the family's table holds them, and is read first.
pub(in crate::stencil) fn keywords(_master_id: &str) -> &'static str {
    ""
}
