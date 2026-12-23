//! An element's path, as written, and its label for a report.

/// An element's path, as written, and its label for a report.
///
/// A path names each element from the root by its name as written and, where its parent has more than one child element of that name, its place among
/// them from 1 (`draw:page[2]`). A path of the first package is given for what was removed or changed, and of the second for what was added; a move
/// gives both, and the two numberings differ where elements were added or removed before. The **label** is for a report that a person who must not
/// see the file reads: the same steps and places, each name resolved by its namespace URI (never by the prefix the file wrote) and shown under that
/// namespace's own prefix when the specs record it, and `(unlisted)` otherwise (`vocab.rs`). So `<d:rect>` with `d` bound to the drawing namespace is
/// labelled `draw:rect`, and `<draw:MyPassword>` is labelled `(unlisted)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElementPath {
    /// Each step the element's name as the file writes it, prefix included, and its place where the name is shared.
    pub path: String,
    /// The same steps, each name by its namespace and the vocabulary of the specs, `(unlisted)` otherwise.
    pub label: String,
}

impl PartialEq<String> for ElementPath {
    /// An element path is its path as written, for a test that says which element it expects.
    fn eq(&self, other: &String) -> bool {
        self.path == *other
    }
}

impl PartialEq<&str> for ElementPath {
    fn eq(&self, other: &&str) -> bool {
        self.path == *other
    }
}
