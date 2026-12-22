//! Whether a master's ids say which master it is among the masters of its own document: `UniqueID` is "different on each master" and `BaseID` is kept by a copy, so each can be on more than one master of a hostile or a hand-copied file.

use diacraft_doc::Document;

use super::same_guid;

/// Whether a master's ids say which master it is among the masters of its own document: `UniqueID` is "different on each master" and
/// `BaseID` is kept by a copy, so each can be on more than one master of a hostile or a hand-copied file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Identity {
    pub unique_is_unique: bool,
    pub base_is_unique: bool,
}

impl Identity {
    /// The identity of master `position` of `from`, counted in one pass over its masters. A caller that matches many masters of one document
    /// keeps the counts itself (`OpenedStencil::identity`).
    pub fn within(from: &Document, position: usize) -> Identity {
        let Some(master) = from.masters.get(position) else {
            return Identity { unique_is_unique: false, base_is_unique: false };
        };
        let (unique, base) = (master.unique_id.as_deref(), master.raw.get("BaseID"));
        let (mut unique_n, mut base_n) = (0_usize, 0_usize);
        for m in from.masters.iter() {
            unique_n += usize::from(matches!((unique, m.unique_id.as_deref()), (Some(a), Some(b)) if same_guid(a, b)));
            base_n += usize::from(matches!((base, m.raw.get("BaseID")), (Some(a), Some(b)) if same_guid(a, b)));
        }
        Identity { unique_is_unique: unique.is_some() && unique_n == 1, base_is_unique: base.is_some() && base_n == 1 }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/store/bring/identity/tests.rs"]
mod tests;
