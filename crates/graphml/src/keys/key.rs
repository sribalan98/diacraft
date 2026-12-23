//! A key of a GraphML file: what its values are called, what they belong to, their type and their default.

use std::sync::Arc;

use crate::value::{Kind, Value};

use super::{Domain, Holds};

pub(crate) struct Key {
    /// What its values are called: the name programs use, else its id.
    pub(crate) label: Arc<str>,
    pub(super) domain: Domain,
    pub(crate) holds: Holds,
    pub(crate) default: Option<Value>,
}

impl Key {
    pub(crate) fn is_of(&self, domain: Domain) -> bool {
        self.domain == domain || self.domain == Domain::All
    }

    /// Whether the key holds the texts called `name`.
    pub(super) fn is_text_called(&self, name: &str) -> bool {
        self.holds == Holds::Values(Kind::Text) && self.label.eq_ignore_ascii_case(name)
    }
}
