//! The salted edits of `roundtrip --via diacraft --edit` (plan ruling NP13).

/// The salted edits of `roundtrip --via diacraft --edit` (plan ruling NP13). Each acts on the first shape of the first page that has one, as `--move` picks it, and each has one
/// command and fixed numbers, so that the same file gets the same edit on every run and every machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditKind {
    /// A cell written: `shape.format` with a line weight of 1.23 points.
    Cell,
    /// A move: `shape.move` by 0.125 inch right and up.
    Move,
    /// A retext: `shape.set_text` with the text `salt`.
    Retext,
    /// A delete: `shape.delete`.
    Delete,
    /// A new shape: `shape.drop` of the master `rectangle` at the page's centre.
    Add,
}

impl EditKind {
    /// Every kind, in the order the help lists them.
    pub const ALL: [EditKind; 5] = [EditKind::Cell, EditKind::Move, EditKind::Retext, EditKind::Delete, EditKind::Add];

    /// The word that names the kind on the command line and in the report.
    pub fn word(self) -> &'static str {
        match self {
            EditKind::Cell => "cell",
            EditKind::Move => "move",
            EditKind::Retext => "retext",
            EditKind::Delete => "delete",
            EditKind::Add => "add",
        }
    }

    /// The kind a word names: exactly, in lower case.
    pub fn of(word: &str) -> Option<EditKind> {
        EditKind::ALL.into_iter().find(|kind| kind.word() == word)
    }
}
