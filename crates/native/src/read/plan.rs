//! What the manifest says about the entries, checked against the archive: which entry is which part, and which hold bytes this version keeps.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_container::ContainerError;
use diacraft_sheetxml::model::{Budget, CodecError, PartLists};

use crate::decoded::EntryRecord;
use crate::error::NativeError;
use crate::kind::NEWEST_FORMAT;
use crate::limits::Pools;
use crate::manifest::{Manifest, Row};
use crate::names::{DOCUMENT, MANIFEST, MIMETYPE, PREVIEW, STATE, role};

use super::{Package, Record, entry_record};

/// What a row of the manifest costs the plan: its place in the table of rows and in the set of its role, and the entries it makes of the lists it builds.
const PLAN_ROW_BYTES: u64 = 160;

/// An entry of a role this version does not know, read: its row (the manifest's own), its entry and its bytes, in the one allocation the model holds them in.
pub(super) struct Extra<'m> {
    pub(super) row: &'m Row,
    pub(super) entry: EntryRecord,
    pub(super) bytes: Arc<[u8]>,
}

/// What the manifest says about the entries, checked against the archive: which entry is which part, and which hold bytes this version keeps. **It holds the rows of the
/// manifest by their place and not copies of them** (a row is a few strings; fifty thousand of them copied again are what the budget never saw).
pub(super) struct Plan<'m> {
    pub(super) manifest: &'m Manifest,
    /// The index of `document.xml`.
    pub(super) document: usize,
    /// The index of `state.xml`, when there is one.
    pub(super) state: Option<usize>,
    /// The index of `preview.png`, when there is one.
    pub(super) preview: Option<usize>,
    /// The place of each row, by its path.
    rows: HashMap<&'m str, usize>,
    /// Names of the entries listed as pages and as masters.
    pages: HashSet<&'m str>,
    masters: HashSet<&'m str>,
    /// Rows of unknown roles, and (of a newer minor version) of blobs that no record names, in the order listed: the place of the row, and of its entry, which exists.
    pub(super) extras: Vec<(usize, usize)>,
    /// Entries of the role `blob` that exist and that the document part will be checked to name, by the place of their row: filled by [`Plan::records`].
    blob_rows: Vec<(usize, usize)>,
    /// How many entries of the role `blob` no record named and that were left out.
    pub(super) unused_blobs: u64,
    /// The file's minor version is higher than this build's: an entry no record names is kept.
    newer_minor: bool,
}

/// Where each row of the manifest sends its entry: the package's own parts, its pages and masters, its blobs and its extras.
struct Routed<'m> {
    document: Option<usize>,
    state: Option<usize>,
    preview: Option<usize>,
    pages: HashSet<&'m str>,
    masters: HashSet<&'m str>,
    extras: Vec<(usize, usize)>,
    blob_rows: Vec<(usize, usize)>,
}

impl<'m> Plan<'m> {
    /// Checks the manifest against the archive (2.4): every entry other than `mimetype` and `manifest.xml` is listed exactly once, and every listed entry exists (a
    /// listed blob that is missing is a lost blob and no damage); a part of a role this version does not know that the file requires is refused naming the role; the
    /// document, state and preview are at their own names, and **an entry of those names has the role**. What the plan holds is charged to the budget first.
    pub(super) fn of(manifest: &'m Manifest, package: &Package<'_>, budget: &mut Budget) -> Result<Plan<'m>, NativeError> {
        let rows = rows_by_path(manifest, budget)?;
        every_entry_listed(&rows, package)?;
        let mut routed = Routed {
            document: None,
            state: None,
            preview: None,
            pages: HashSet::new(),
            masters: HashSet::new(),
            extras: Vec::new(),
            blob_rows: Vec::new(),
        };
        for (place, row) in manifest.rows.iter().enumerate() {
            route_row(row, place, package, &mut routed)?;
        }
        let document = routed.document.ok_or_else(|| NativeError::damaged("document_missing"))?;
        Ok(Plan {
            manifest,
            document,
            state: routed.state,
            preview: routed.preview,
            rows,
            pages: routed.pages,
            masters: routed.masters,
            extras: routed.extras,
            blob_rows: routed.blob_rows,
            unused_blobs: 0,
            newer_minor: manifest.format.1 > NEWEST_FORMAT.1,
        })
    }

    /// The lists of the document part against the manifest (3.3, 2.10): **each page and master part is named once**, by one list; each name is an entry of the role; and each page
    /// and master entry is named. The lists are exact.
    pub(super) fn check_lists(&self, lists: &PartLists) -> Result<(), NativeError> {
        let mut seen: HashSet<&str> = HashSet::with_capacity(lists.pages.len().saturating_add(lists.masters.len()));
        for (_, name) in lists.pages.iter().chain(&lists.masters) {
            if !seen.insert(name.as_str()) {
                return Err(NativeError::damaged("part_listed_twice"));
            }
        }
        let named_pages: HashSet<&str> = lists.pages.iter().map(|(_, n)| n.as_str()).collect();
        let named_masters: HashSet<&str> = lists.masters.iter().map(|(_, n)| n.as_str()).collect();
        if named_pages.iter().any(|n| !self.pages.contains(*n)) || named_masters.iter().any(|n| !self.masters.contains(*n)) {
            return Err(NativeError::damaged("part_missing"));
        }
        if self.pages.iter().any(|n| !named_pages.contains(*n)) || self.masters.iter().any(|n| !named_masters.contains(*n)) {
            return Err(NativeError::damaged("part_unlisted"));
        }
        Ok(())
    }

    /// The records of the document part against the entries, and the check that the blobs they state fit the pool: **the sizes the records state are added before
    /// a blob is fetched** (3.16). An entry that holds a blob no record names is left out, or kept as an extra part when the file is of a newer minor version (2.6).
    pub(super) fn records(&mut self, lists: &PartLists, package: &Package<'_>, pools: &Pools) -> Result<HashMap<u32, Record>, NativeError> {
        let mut records: HashMap<u32, Record> = HashMap::with_capacity(lists.blobs.len());
        let mut named: HashSet<&str> = HashSet::with_capacity(lists.blobs.len());
        let mut sum = 0u64;
        for rec in &lists.blobs {
            sum = sum.saturating_add(rec.size);
            // The entry a record names, when the manifest lists it as a blob.
            let entry = match self.rows.get(rec.path.as_str()).and_then(|place| self.manifest.rows.get(*place)) {
                Some(row) if row.role == role::BLOB => package.index.get(&rec.path).copied(),
                _ => None,
            };
            if entry.is_some() {
                named.insert(rec.path.as_str());
            }
            records.insert(rec.id.0, Record { entry, size: rec.size });
        }
        if sum > pools.blob_bytes {
            return Err(CodecError::Limit { what: "bytes of pictures and parts in the drawing", max: pools.blob_bytes }.into());
        }
        for (place, at) in std::mem::take(&mut self.blob_rows) {
            let Some(row) = self.manifest.rows.get(place) else { continue };
            if named.contains(row.path.as_str()) {
                continue;
            }
            if self.newer_minor {
                self.extras.push((place, at));
            } else {
                self.unused_blobs = self.unused_blobs.saturating_add(1);
            }
        }
        Ok(records)
    }

    /// The parts of a role this version does not know, read as bytes: charged to the blob pool by the size the entry states, before it is inflated (a package part is
    /// held in memory beside the blobs), and inflated once into the allocation the model holds. They are never parsed. **A blob of a newer minor that no record names and
    /// whose checksum fails is a lost blob** (2.10), left out and counted; any other part that fails its checksum is damage.
    pub(super) fn read_extras(&self, package: &mut Package<'_>, budget: &mut Budget) -> Result<(Vec<Extra<'m>>, u64), NativeError> {
        let mut out = Vec::with_capacity(self.extras.len());
        let mut lost = 0u64;
        for (place, at) in &self.extras {
            let (Some(row), Some(entry)) = (self.manifest.rows.get(*place), entry_record(&package.archive, *at)) else { continue };
            budget.charge_blob(entry.size)?;
            budget.charge_bytes(u64::try_from(row.path.len().saturating_add(row.role.len())).unwrap_or(u64::MAX).saturating_add(256))?;
            match package.inflate_arc(*at) {
                Ok(bytes) => out.push(Extra { row, entry, bytes }),
                Err(ContainerError::ZipCorrupt { .. }) if row.role == role::BLOB => lost = lost.saturating_add(1),
                Err(e) => return Err(e.into()),
            }
        }
        Ok((out, lost))
    }
}

/// The place of each row by its path, charged to the budget before the table is made; a row of the package's own entries and a path listed twice are damage.
fn rows_by_path<'m>(manifest: &'m Manifest, budget: &mut Budget) -> Result<HashMap<&'m str, usize>, NativeError> {
    let rows_len = u64::try_from(manifest.rows.len()).unwrap_or(u64::MAX);
    budget.charge_bytes(rows_len.saturating_mul(PLAN_ROW_BYTES))?;
    let mut rows: HashMap<&'m str, usize> = HashMap::with_capacity(manifest.rows.len());
    for (place, row) in manifest.rows.iter().enumerate() {
        if row.path == MIMETYPE || row.path == MANIFEST {
            return Err(NativeError::damaged("manifest_row"));
        }
        if rows.insert(row.path.as_str(), place).is_some() {
            return Err(NativeError::damaged("entry_listed_twice"));
        }
    }
    Ok(rows)
}

/// Every entry of the package is listed in the manifest.
fn every_entry_listed(rows: &HashMap<&str, usize>, package: &Package<'_>) -> Result<(), NativeError> {
    for entry in package.archive.entries() {
        if entry.name != MIMETYPE && entry.name != MANIFEST && !rows.contains_key(entry.name.as_str()) {
            return Err(NativeError::damaged("entry_unlisted"));
        }
    }
    Ok(())
}

/// The role of each row, checked against the entry it names: which part it is, or which list keeps it.
fn route_row<'m>(row: &'m Row, place: usize, package: &Package<'_>, routed: &mut Routed<'m>) -> Result<(), NativeError> {
    let own = match row.path.as_str() {
        DOCUMENT => Some(role::DOCUMENT),
        STATE => Some(role::STATE),
        PREVIEW => Some(role::PREVIEW),
        _ => None,
    };
    if own.is_some_and(|want| row.role != want) {
        return Err(NativeError::damaged("manifest_row"));
    }
    let at = package.index.get(row.path.as_str()).copied();
    let known = role::is_known(&row.role);
    if !known && row.required {
        return Err(NativeError::required_role(&row.role));
    }
    let Some(at) = at else {
        // A listed blob that is not there is a lost blob; anything else listed is missing.
        if row.role == role::BLOB {
            return Ok(());
        }
        return Err(NativeError::damaged("entry_missing"));
    };
    match row.role.as_str() {
        role::DOCUMENT => take_own(&mut routed.document, row, DOCUMENT, at)?,
        role::STATE => take_own(&mut routed.state, row, STATE, at)?,
        role::PREVIEW => take_own(&mut routed.preview, row, PREVIEW, at)?,
        role::PAGE => {
            routed.pages.insert(row.path.as_str());
        }
        role::MASTER => {
            routed.masters.insert(row.path.as_str());
        }
        role::BLOB => routed.blob_rows.push((place, at)),
        _ => routed.extras.push((place, at)),
    }
    Ok(())
}

/// Takes the package's own part at its name once: a part of the role at another name, or a second one, is damage.
fn take_own(slot: &mut Option<usize>, row: &Row, name: &str, at: usize) -> Result<(), NativeError> {
    if row.path != name || slot.replace(at).is_some() {
        return Err(NativeError::damaged("manifest_row"));
    }
    Ok(())
}
