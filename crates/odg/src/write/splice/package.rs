//! The splice writer's package: where the parts come from, the archive or flat document it writes, its media type and the first save.

pub(crate) mod archive;
pub(crate) mod convert;
pub(crate) mod first;
pub(crate) mod flat;
pub(crate) mod media;
pub(crate) mod parts;

use std::collections::HashSet;

use crate::package::Opened;
use crate::write::{SaveNote, WriteOptions, WriteWork};

use self::archive::Changes;

/// The package-level changes of an edited save, passed to the writer.
pub(crate) struct PackageChanges<'a, 'o> {
    pub(crate) opened: &'a mut Opened<'o>,
    pub(crate) options: &'a WriteOptions,
    pub(crate) version: Option<&'a str>,
    pub(crate) gone: &'a HashSet<String>,
    pub(crate) rows: Vec<(String, String)>,
    pub(crate) changes: &'a mut Changes,
    pub(crate) notes: &'a mut Vec<SaveNote>,
    pub(crate) work: &'a mut WriteWork,
}
