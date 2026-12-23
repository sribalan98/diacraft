//! Where a store keeps its files, for the words a program says about them.

/// Where a store keeps its files, for the words a program says about them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeptIn {
    /// A folder of the person's disk.
    Folder,
    /// The run's memory only: nothing outlives the program.
    Memory,
    /// The browser's own storage for the page.
    Browser,
}

impl KeptIn {
    /// The word an answer says: `folder`, `memory` or `browser`.
    pub fn word(self) -> &'static str {
        match self {
            KeptIn::Folder => "folder",
            KeptIn::Memory => "memory",
            KeptIn::Browser => "browser",
        }
    }
}
