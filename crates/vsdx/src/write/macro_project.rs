//! The macro project of a package: the relationships to it (their source and `Id`) and the parts that are VBA.

use diacraft_opc::name::fold;

/// The macro project of a package: the relationships to it (their source and `Id`) and the parts that are VBA.
#[derive(Default)]
pub(super) struct MacroProject {
    pub(super) rows: Vec<(String, String)>,
    pub(super) parts: Vec<String>,
    /// The folded names of `parts`, so that a part is added once in constant time.
    pub(super) seen: std::collections::HashSet<String>,
}

impl MacroProject {
    pub(super) fn is_empty(&self) -> bool {
        self.rows.is_empty() && self.parts.is_empty()
    }

    /// Adds a part once, whatever the case it is named in.
    pub(super) fn add(&mut self, part: String) {
        if self.seen.insert(fold(&part)) {
            self.parts.push(part);
        }
    }
}
