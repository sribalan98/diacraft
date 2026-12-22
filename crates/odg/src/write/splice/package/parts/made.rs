//! The package or flat document a save has made, opened for the checks of what it wrote.

use super::super::super::super::{WriteError, WriteWork};
use crate::limits::Limits;
use crate::package::Opened;
use crate::write::splice::package::parts::package_part;
use std::borrow::Cow;

/// The package or flat document a save has made, opened for the checks of what it wrote.
pub(crate) enum Made<'b> {
    Package(Box<Opened<'b>>),
    Flat(&'b [u8]),
}

impl<'b> Made<'b> {
    /// Opens `bytes`: a package is opened as a save's own bytes are (the same directory and manifest reads as ever), a flat document is its bytes. A package that
    /// does not open is a fault of the save: `SelfCheck`.
    pub(crate) fn open(bytes: &'b [u8], flat: bool, limits: &Limits, work: &mut WriteWork) -> Result<Made<'b>, WriteError> {
        if flat {
            return Ok(Made::Flat(bytes));
        }
        crate::package::open(bytes, limits, &mut work.package)
            .map(|opened| Made::Package(Box::new(opened)))
            .map_err(|e| WriteError::SelfCheck(format!("{e} ({})", e.class())))
    }

    /// The bytes of the part `name`: for a flat document the whole of it.
    pub(crate) fn part(&mut self, name: &str, work: &mut WriteWork) -> Result<Option<Cow<'b, [u8]>>, WriteError> {
        match self {
            Made::Package(opened) => package_part(opened, name, work),
            Made::Flat(bytes) => Ok(Some(Cow::Borrowed(*bytes))),
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/write/splice/package/parts/made/tests.rs"]
mod tests;
