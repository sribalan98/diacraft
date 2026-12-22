//! The stencil files of one folder, and those read of them.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use diacraft_doc::Master;
use sha2::{Digest as _, Sha256};

use crate::file::OwnFileError;
use crate::stencil::index;
use crate::stencil::{MasterSpec, Units};

use super::{Loaded, MAX_FILE_BYTES, Unavailable, Why, parse_stencil, unavailable};

/// The stencil files of one folder, and those read of them.
#[derive(Debug)]
pub struct Files {
    pub(super) dir: PathBuf,
    /// The stencils read, by id.
    pub(super) loaded: Mutex<HashMap<&'static str, Arc<Loaded>>>,
}

impl Files {
    /// The folder the files are read from.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// The stencil of the record `record`, read now if no caller needed it before. A failure is not kept.
    pub(super) fn stencil(&self, record: &'static index::Stencil) -> Result<Arc<Loaded>, Unavailable> {
        // Held while the file is read, so that two callers do not read it twice.
        let mut loaded = self.loaded.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(found) = loaded.get(record.id.as_str()) {
            return Ok(Arc::clone(found));
        }
        let read = Arc::new(self.read(record).map_err(|why| unavailable(record, why))?);
        loaded.insert(&record.id, Arc::clone(&read));
        Ok(read)
    }

    /// The master `spec` is on a page of `units`, from the file of the stencil of `record`.
    pub(super) fn part(&self, record: &'static index::Stencil, spec: &MasterSpec, units: Units) -> Result<Arc<Master>, Unavailable> {
        self.stencil(record)?.part(record, spec, units).map_err(|why| unavailable(record, why))
    }

    fn read(&self, record: &index::Stencil) -> Result<Loaded, Why> {
        parse_stencil(self.bytes(record)?)
    }

    /// The bytes of the file of `record`, which is the exact file this build was made with: its size and then its SHA-256 are the index's.
    pub(super) fn bytes(&self, record: &index::Stencil) -> Result<Vec<u8>, Why> {
        let file = record.file.as_ref().ok_or(Why::WrongFile)?;
        if file.bytes > MAX_FILE_BYTES {
            return Err(Why::WrongFile);
        }
        let bytes = crate::file::read_own_file(&self.dir, &file.name, file.bytes).map_err(|error| match error {
            OwnFileError::NoFolder => Why::NoFolder(self.dir.clone()),
            OwnFileError::NoFile => Why::NoFile(self.dir.clone()),
            OwnFileError::WrongSize => Why::WrongFile,
            OwnFileError::Failed(error) => Why::Unreadable(error.to_string()),
        })?;
        let digest: String = Sha256::digest(&bytes).iter().map(|byte| format!("{byte:02x}")).collect();
        if digest != file.sha256 {
            return Err(Why::WrongFile);
        }
        Ok(bytes)
    }
}
