//! What the first bytes of a flat drawing say: its claim, and where the root's start tag and its `office:mimetype` value lie.

use crate::package::flat::Claim;

/// What the first bytes of a flat drawing say: its claim, and where the root's start tag and its `office:mimetype` value lie.
#[derive(Debug, Clone)]
pub(crate) struct Head {
    pub claim: Claim,
    /// The root's start tag: from its `<` to after its `>`.
    pub tag: (usize, usize),
    /// The value of `office:mimetype`, between its quotes, when the root has it.
    pub mimetype: Option<(usize, usize)>,
    /// The root's name as written, and the prefix of it (`""` for none): the prefix the office children are written under.
    pub name: String,
    /// The least prefix bound to the office namespace on the root's own tag, other than the empty one: what an attribute of that namespace is
    /// written under.
    pub attr_prefix: Option<String>,
    /// The namespace declarations of the root's tag: prefix (`""` for the default) and URI.
    pub declarations: Vec<(String, String)>,
}

impl Head {
    /// The prefix of the root element's name, `""` when it has none.
    pub(crate) fn prefix(&self) -> &str {
        self.name.split_once(':').map_or("", |(p, _)| p)
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/package/flat/head/tests.rs"]
mod tests;
