//! What the fingerprints of a tier 2 will be compared with: which natives to make.

/// What the fingerprints of a tier 2 will be compared with: which natives to make.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Needs {
    pub outline: bool,
    pub text: bool,
    /// The fingerprint of the text's formatting (`fp-format`).
    pub format: bool,
    /// The fingerprint of the picture the foreign data sits beside (`fp-foreign`).
    pub foreign: bool,
    pub name: bool,
    /// The cells whose native form is wanted.
    pub cells: Vec<String>,
}

impl Needs {
    /// How many natives are asked for: the work of making them.
    pub(crate) fn count(&self) -> usize {
        usize::from(self.outline)
            + usize::from(self.text)
            + usize::from(self.format)
            + usize::from(self.foreign)
            + usize::from(self.name)
            + self.cells.len()
    }
}
