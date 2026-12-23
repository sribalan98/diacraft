//! The entry, manifest and tree steps of a package read.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_container::Work;
use diacraft_container::xml::{self, El, XmlError};
use diacraft_container::zip::Archive;
use diacraft_doc::{PartRole, odf_role_of};

use super::{Capped, Inflate, Kind, Manifest, Part, Probed, TREE_PARTS, Warning, cross_check, holds_macro, inflate_parts};
use crate::error::{LimitKind, OdgError};
use crate::limits::Limits;

pub(super) struct Loaded {
    pub(super) parts: Vec<Part>,
    pub(super) index: HashMap<String, usize>,
    pub(super) rows: usize,
    pub(super) kept_bytes: u64,
    pub(super) damaged: Vec<String>,
}

type KeptTrees = Vec<(&'static str, Result<El, XmlError>)>;

pub(super) fn read_entries(mut archive: Archive<'_>, probed: Probed, inflate: Inflate, limits: &Limits, work: &mut Work) -> Result<Loaded, OdgError> {
    let rows = archive.rows();
    let mut index = HashMap::with_capacity(archive.entries().len());
    for (i, entry) in archive.entries().iter().enumerate() {
        index.entry(entry.name.clone()).or_insert(i);
    }
    let (data, kept) = inflate_parts(&mut archive, probed, &index, inflate, limits, work)?;
    let entries = archive.into_entries();
    let damaged: Vec<String> = kept.damaged.iter().filter_map(|&i| entries.get(i)).map(|e| e.name.clone()).collect();
    let parts: Vec<Part> = entries
        .into_iter()
        .zip(data)
        .map(|(entry, data)| Part { inflated: data.is_some() || entry.folder, entry, data: Arc::from(data.unwrap_or_default()) })
        .collect();
    Ok(Loaded { parts, index, rows, kept_bytes: kept.bytes, damaged })
}

pub(super) fn check_package(
    parts: &[Part],
    index: &HashMap<String, usize>,
    manifest: &Manifest,
    limits: &Limits,
    work: &mut Work,
    warnings: &mut Vec<Warning>,
) -> (bool, bool) {
    let (incomplete, missing) = cross_check(parts, index, manifest, limits, work);
    for (capped, more) in [(incomplete, Kind::Incomplete), (missing, Kind::Missing)] {
        warnings.extend(capped.named);
        if capped.more > 0 {
            warnings.push(match more {
                Kind::Incomplete => Warning::MoreManifestIncomplete { count: capped.more },
                Kind::Missing => Warning::MoreManifestListsMissingFile { count: capped.more },
            });
        }
    }
    let mut seen: HashSet<&str> = HashSet::new();
    let mut duplicates = Capped::new(limits.max_report_entries);
    for entry in &manifest.entries {
        if !seen.insert(entry.full_path.as_str()) {
            duplicates.push(|| Warning::ManifestDuplicateEntry { path: entry.full_path.clone() });
        }
    }
    warnings.extend(duplicates.named);
    if duplicates.more > 0 {
        warnings.push(Warning::MoreManifestDuplicateEntries { count: duplicates.more });
    }
    let files = || parts.iter().filter(|p| !p.entry.folder).map(|p| p.entry.name.as_str());
    let signed = files().any(|name| name.strip_prefix("META-INF/").is_some_and(|rest| rest.contains("signatures")));
    let has_macros = files().any(|name| odf_role_of(name) == PartRole::MacroProject);
    (signed, has_macros)
}

pub(super) fn keep_trees(
    parts: &[Part],
    index: &HashMap<String, usize>,
    trees: bool,
    limits: &Limits,
    work: &mut Work,
    has_macros: &mut bool,
    warnings: &mut Vec<Warning>,
) -> Result<KeptTrees, OdgError> {
    let mut kept_trees = Vec::new();
    if trees {
        let mut parsed = 0u64;
        for name in TREE_PARTS {
            let Some(part) = index.get(name).and_then(|&i| parts.get(i)).filter(|p| !p.entry.folder) else { continue };
            parsed = parsed.saturating_add(part.data.len() as u64);
            if parsed > limits.max_xml_bytes {
                return Err(OdgError::Limit { kind: LimitKind::XmlBytes, max: limits.max_xml_bytes });
            }
            let tree = xml::parse_counted(&part.data, &limits.container.xml, work);
            match &tree {
                Ok(root) => *has_macros |= holds_macro(root),
                Err(error) => warnings.push(Warning::PartNotScanned { part: name.to_owned(), class: error.class() }),
            }
            kept_trees.push((name, tree));
        }
    }
    Ok(kept_trees)
}
