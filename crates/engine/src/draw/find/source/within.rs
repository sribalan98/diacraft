//! Which kinds of place a search looks in.

use super::Kind;

/// Which kinds of place a search looks in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Within {
    pub name: bool,
    pub text: bool,
    pub data: bool,
    pub user: bool,
}

impl Within {
    /// Shape text alone.
    pub const TEXT: Within = Within { name: false, text: true, data: false, user: false };

    /// Whether `kind` is looked in.
    pub fn has(&self, kind: Kind) -> bool {
        match kind {
            Kind::Name => self.name,
            Kind::Text => self.text,
            Kind::Data => self.data,
            Kind::User => self.user,
        }
    }

    /// Whether the cells of rows are looked in.
    pub fn rows(&self) -> bool {
        self.data || self.user
    }
}
