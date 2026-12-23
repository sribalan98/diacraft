//! The fingerprints of the outputs the file's markup has now, made once for a shape.

use super::super::fingerprint::{Fp, OutlineFp};

use std::collections::HashMap;

/// The fingerprints of the outputs the file's markup has now, made once for a shape.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Natives {
    /// The outline: `None` when the shape's element has none (a rectangle, a line, a connector): the outline an item rests on is then gone.
    pub outline: Option<OutlineFp>,
    pub text: Option<Fp>,
    /// The formatting of the text as the markup says it (`fingerprint::format_fp`).
    pub format: Option<Fp>,
    /// The picture the markup shows (`fingerprint::picture_fp`): `Some` whenever it was asked for.
    pub foreign: Option<Fp>,
    pub name: Option<Fp>,
    pub cells: HashMap<String, Fp>,
}

impl Natives {
    /// Whether these are no more than the fingerprint of `draw:name`.
    pub(crate) fn is_name_only(&self) -> bool {
        self.outline.is_none() && self.text.is_none() && self.format.is_none() && self.foreign.is_none() && self.cells.is_empty()
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/ext/tier3/natives/tests.rs"]
mod tests;
