//! The package, and the bytes it may still take.

use diacraft_opc::PackageWriter;

use crate::Error;

/// What a part takes in the file beside its own bytes, at most: its two headers, each with its name.
const PART_OVERHEAD: usize = 512;

/// The package, and the bytes it may still take.
pub(super) struct Parts {
    pub(super) package: PackageWriter,
    left: usize,
}

impl Parts {
    pub(super) fn start(content_types: &str, most: usize) -> Result<Self, Error> {
        let mut parts = Self { package: PackageWriter::new(content_types.as_bytes())?, left: most };
        parts.charge(content_types.len())?;
        Ok(parts)
    }

    pub(super) fn add(&mut self, name: &str, bytes: &[u8]) -> Result<(), Error> {
        self.charge(bytes.len())?;
        Ok(self.package.add(name, bytes)?)
    }

    fn charge(&mut self, bytes: usize) -> Result<(), Error> {
        self.left = self.left.checked_sub(bytes.saturating_add(PART_OVERHEAD)).ok_or(Error::TooLarge)?;
        Ok(())
    }
}
