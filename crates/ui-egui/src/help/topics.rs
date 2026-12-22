//! What the topics are read from.

use std::sync::Arc;

use diacraft_help::{Bundle, Code};

use super::Read;

/// What the topics are read from.
#[derive(Clone)]
pub(crate) enum Topics {
    /// The help tree the program was built with.
    Program,
    /// The file the browser fetched.
    Fetched(Arc<Bundle>),
}

impl Topics {
    pub(crate) fn bundle(&self) -> &Bundle {
        match self {
            Topics::Program => diacraft_help::embedded(),
            Topics::Fetched(bundle) => bundle,
        }
    }

    /// What the topic `id` is among these (the ones the program makes are not here).
    pub(crate) fn read(&self, id: &str) -> Read<'_> {
        let bundle = self.bundle();
        if let Some(topic) = bundle.topic(id) {
            return Read::Topic(topic);
        }
        let too_large = bundle.problems().iter().any(|(file, p)| {
            file.strip_suffix(".md").unwrap_or(file) == id && matches!(p.code, Code::TopicTooLarge | Code::LineTooLong | Code::HeaderTooLarge)
        });
        if too_large { Read::Unreadable } else { Read::Missing }
    }
}
