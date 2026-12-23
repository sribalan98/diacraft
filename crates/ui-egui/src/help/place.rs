//! A place of the help: a topic (and a heading of it), or a search of the topics.

use super::HOME;

/// A place of the help: a topic (and a heading of it), or a search of the topics.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Place {
    Topic { id: String, anchor: Option<String> },
    Search(String),
}

impl Place {
    pub(super) fn home() -> Place {
        Place::Topic { id: HOME.to_owned(), anchor: None }
    }
}
