//! Where a ready dictionary comes from.

use std::path::{Path, PathBuf};

/// Where a ready dictionary comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    /// A pair given as bytes.
    Registered,
    /// A file of the person's own folder.
    Person(PathBuf),
    /// A pack that ships with the program.
    Shipped(PathBuf),
    /// A Hunspell or LibreOffice folder of the system.
    System(PathBuf),
    /// SCOWL, built into the program.
    Embedded,
    /// The list of English words built into the program.
    WordList,
}

impl Source {
    /// The `.dic` file the source reads, when it has one.
    pub fn file(&self) -> Option<&Path> {
        match self {
            Source::Person(file) | Source::Shipped(file) | Source::System(file) => Some(file),
            Source::Registered | Source::Embedded | Source::WordList => None,
        }
    }
}
