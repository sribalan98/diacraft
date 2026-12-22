//! Who said that a data file may be read: the person, or a program under the folders it is kept to.

use std::path::Path;

use crate::file_access::{Access, ScopeHandle, allow};

/// Who said that a data file may be read: the person, or a program under the folders it is kept to.
#[derive(Clone, Debug)]
pub(crate) enum Yes {
    /// The person: the file is read as whoever asks for it may read it.
    Person,
    /// A program, with the scope it had: **its yes is good for what it was let read, and for no more**. The person, and the refresh by the clock, read the file by it only under that scope.
    Program(ScopeHandle),
}

impl Yes {
    /// The yes of whoever this thread works for.
    pub(super) fn of_the_caller() -> Yes {
        ScopeHandle::of_a_program().map_or(Yes::Person, Yes::Program)
    }

    /// Whether it still lets the caller read the file at `path`. A program is judged by its own roots at the read; anyone else has a program's yes only while the roots it was given under
    /// hold the file (a link may stand in its place since).
    pub(super) fn holds(&self, path: &str) -> bool {
        match self {
            Yes::Person => true,
            Yes::Program(scope) => ScopeHandle::of_a_program().is_some() || scope.clone().run(|| allow(Path::new(path), Access::Read).is_ok()),
        }
    }

    /// Runs `read`, which reads the file, by this yes: a program's keeps it to the program's roots, whoever asks.
    pub(super) fn read<T>(&self, read: impl FnOnce() -> T) -> T {
        match self {
            Yes::Person => read(),
            Yes::Program(scope) => scope.clone().run_beneath(read),
        }
    }
}
