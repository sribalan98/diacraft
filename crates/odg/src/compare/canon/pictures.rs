//! The package whose entries an `xlink:href` names (none for a flat file), and what the pictures may add.

use super::Added;
use crate::error::OdgError;
use crate::package::Package;

/// The package whose entries an `xlink:href` names (none for a flat file), and what the pictures may add.
pub(super) struct Pictures<'p, 'a> {
    pub(super) package: Option<&'p Package>,
    pub(super) added: &'a mut Added,
}

impl Pictures<'_, '_> {
    pub(super) fn charge(&mut self, n: usize) -> Result<(), OdgError> {
        self.added.charge(n)
    }
}
