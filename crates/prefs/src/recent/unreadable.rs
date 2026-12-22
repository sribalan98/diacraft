//! Why a file's text is not a list at all: it is moved aside unread.

use super::{MAX_RECENT_FILE_BYTES, RECENT_FILE};

/// Why a file's text is not a list at all: it is moved aside unread.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unreadable {
    /// More than [`MAX_RECENT_FILE_BYTES`].
    TooBig(usize),
    /// Not UTF-8.
    NotText,
    /// Not TOML.
    NotToml,
}

impl Unreadable {
    /// What is wrong, in words, for a note that ends with what was done about it.
    pub fn words(&self) -> String {
        match self {
            Unreadable::TooBig(n) => format!("{RECENT_FILE} is {n} bytes, more than the {MAX_RECENT_FILE_BYTES} bytes the list may take"),
            Unreadable::NotText => format!("{RECENT_FILE} is not text (UTF-8)"),
            Unreadable::NotToml => format!("{RECENT_FILE} is not valid TOML"),
        }
    }
}
