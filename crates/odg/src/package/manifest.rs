//! The manifest of a package: its root's version, and its rows in order.

use crate::ManifestEntry;
use crate::error::OdgError;
use crate::limits::Limits;
use crate::package::probe;
use diacraft_container::Work;
use std::collections::HashMap;

/// The manifest of a package: its root's version, and its rows in order.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Manifest {
    /// `manifest:version` on the root, when given (the writer keeps the one it read).
    pub version: Option<String>,
    /// The rows (`manifest:file-entry`), in the order written, those without a `manifest:full-path` left out.
    pub entries: Vec<ManifestEntry>,
    /// The manifest holds a `manifest:encrypted-key` (keys sent to recipients), or a `manifest:encryption-data` outside a row.
    pub encrypted_keys: bool,
    /// The first row for each full path, by its index in `entries`.
    pub(super) index: HashMap<String, usize>,
    /// Rows with no `manifest:full-path`, left out of `entries`.
    pub(super) skipped: usize,
    /// The attributes of the root element, as written and in order (the namespace declarations among them): the model holds them.
    pub root_attrs: Vec<(String, String)>,
    /// The attributes of each row with no `manifest:full-path`, which `entries` leaves out: the model holds them, with the empty name.
    pub unnamed_rows: Vec<Vec<(String, String)>>,
}

impl Manifest {
    /// Whether the manifest says anything of the package is encrypted: a row with `manifest:encryption-data`, or keys for recipients.
    /// [`Package::read`](crate::package::Package::read) refuses such a package; [`Manifest::read`] reads its manifest all the same, to say so.
    pub fn encrypted(&self) -> bool {
        self.encrypted_keys || self.entries.iter().any(|e| e.encrypted)
    }

    /// The first row for `full_path`, exactly as written.
    pub fn entry(&self, full_path: &str) -> Option<&ManifestEntry> {
        self.index.get(full_path).and_then(|&i| self.entries.get(i))
    }

    /// The place in [`Manifest::entries`] of the first row for `full_path`, exactly as written.
    pub fn position(&self, full_path: &str) -> Option<usize> {
        self.index.get(full_path).copied()
    }

    /// The root row (`/`), which stands for the package's own document.
    pub fn root(&self) -> Option<&ManifestEntry> {
        self.entry("/")
    }

    /// The manifest of the package in `bytes`, read within `limits`, with nothing else of the package inflated: the archive's directory and
    /// the manifest are read and checked as [`Package::read`](crate::package::Package::read) reads them, and an encrypted package is not refused, so that a caller can ask
    /// whether one is ([`Manifest::encrypted`]).
    pub fn read(bytes: &[u8], limits: &Limits) -> Result<Manifest, OdgError> {
        Ok(probe(bytes, limits, &mut Work::default())?.manifest)
    }
}
