//! Why the store refused something, or could not do it.

use thiserror::Error;

/// Why the store refused something, or could not do it. Each says it in words for the person.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum PrefsError {
    /// A name, a word or a file the store will not take: it is not what it must be, or it is past a cap. Nothing was changed.
    #[error("{0}")]
    Refused(String),
    /// The settings are read-only (a file from a newer build, a folder that cannot be written): nothing is changed or saved.
    #[error("settings are read-only: {0}")]
    ReadOnly(String),
    /// The file system or the browser's storage said no.
    #[error("{0}")]
    Io(String),
}

impl PrefsError {
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn io(what: &str, e: &std::io::Error) -> PrefsError {
        use crate::shown;

        PrefsError::Io(format!("{what}: {}", shown(&e.to_string(), 160)))
    }
}
