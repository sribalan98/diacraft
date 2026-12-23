//! Where a reading is and what it says: the part (a name for messages, never text from the file) and the [`Diagnostics`] its warnings go to.

use crate::sheet::diag::Diagnostics;

/// Where a reading is and what it says: the part (a name for messages, never text from the file) and the [`Diagnostics`] its warnings go to.
pub struct Cx<'a, D: Diagnostics> {
    /// Where the warnings go.
    pub notes: &'a mut D,
    /// The part being read, for messages. It is escaped where a message holds it.
    pub part: &'a str,
}

impl<'a, D: Diagnostics> Cx<'a, D> {
    /// A context for reading `part`, with warnings to `notes`.
    pub fn new(notes: &'a mut D, part: &'a str) -> Cx<'a, D> {
        Cx { notes, part }
    }
}
