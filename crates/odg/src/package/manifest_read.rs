//! The manifest's tree, its rows and the checks of its root and size.

use diacraft_container::Work;
use diacraft_container::xml::{self, El, XmlError};

use super::{Manifest, ManifestEntry};
use crate::error::{LimitKind, OdgError};
use crate::limits::Limits;
use crate::ns::{self, Flow, MANIFEST};

pub(super) struct Reading {
    pub(super) manifest: Manifest,
    pub(super) root_ok: bool,
    pub(super) over: bool,
    pub(super) max_rows: usize,
    row: Option<usize>,
}

pub(super) fn parse_root(bytes: &[u8], limits: &Limits, work: &mut Work) -> Result<El, OdgError> {
    let options = xml::ParseOptions { allow_external_doctype: true, ..xml::ParseOptions::default() };
    match xml::parse_with_options(bytes, &limits.manifest_xml(), options, work) {
        Ok(root) => Ok(root),
        Err(XmlError::Malformed { offset, message }) => {
            Err(OdgError::ManifestMalformed { detail: format!("not well-formed at byte {offset}: {message}") })
        }
        Err(error) => Err(OdgError::Xml { part: super::MANIFEST_PATH.to_owned(), error }),
    }
}

pub(super) fn read_rows(root: &El, max_rows: usize) -> Reading {
    let mut reading = Reading { manifest: Manifest::default(), root_ok: false, over: false, max_rows, row: None };
    ns::walk(root, |el, depth, scopes| {
        let (uri, local) = scopes.element(&el.name);
        let in_manifest = uri == Some(MANIFEST);
        if depth == 0 {
            return root_element(el, scopes, &mut reading);
        }
        if depth == 1 && !file_entry(el, in_manifest, local, scopes, &mut reading) {
            return Flow::Stop;
        }
        if in_manifest && local == "encryption-data" {
            return encryption_data(depth, &mut reading);
        }
        if in_manifest && local == "encrypted-key" {
            return encrypted_key(&mut reading);
        }
        Flow::Into
    });
    reading
}

fn root_element(el: &El, scopes: &ns::Scopes<'_>, reading: &mut Reading) -> Flow {
    let (uri, local) = scopes.element(&el.name);
    reading.root_ok = uri == Some(MANIFEST) && local == "manifest";
    if !reading.root_ok {
        return Flow::Stop;
    }
    reading.manifest.version = scopes.attr(el, MANIFEST, "version").map(str::to_owned);
    reading.manifest.root_attrs = el.attrs.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
    Flow::Into
}

fn file_entry(el: &El, in_manifest: bool, local: &str, scopes: &ns::Scopes<'_>, reading: &mut Reading) -> bool {
    reading.row = None;
    if !(in_manifest && local == "file-entry") {
        return true;
    }
    // The rows with no name are held too (the model keeps them), so they count against the cap with the rest.
    if reading.manifest.entries.len().saturating_add(reading.manifest.unnamed_rows.len()) >= reading.max_rows {
        reading.over = true;
        return false;
    }
    let attr = |name: &str| scopes.attr(el, MANIFEST, name).map(str::to_owned);
    // The attributes besides the name, as written: the media type's place among them is found by its namespace and not by its prefix.
    let is = |key: &str, local: &str| !ns::is_declaration(key) && scopes.attribute(key) == (Some(MANIFEST), local);
    let mut attrs: Vec<(String, String)> = Vec::with_capacity(el.attrs.len());
    let (mut named, mut media_type_at) = (false, None);
    for (key, value) in &el.attrs {
        if !named && is(key, "full-path") {
            named = true;
            continue;
        }
        if media_type_at.is_none() && is(key, "media-type") {
            media_type_at = Some(attrs.len());
        }
        attrs.push((key.clone(), value.clone()));
    }
    if let Some(full_path) = attr("full-path") {
        reading.manifest.entries.push(ManifestEntry {
            full_path,
            media_type: attr("media-type"),
            version: attr("version"),
            size: attr("size"),
            encrypted: false,
            attrs,
            media_type_at,
        });
        reading.row = Some(reading.manifest.entries.len() - 1);
    } else {
        reading.manifest.skipped = reading.manifest.skipped.saturating_add(1);
        reading.manifest.unnamed_rows.push(attrs);
    }
    true
}

fn encryption_data(depth: usize, reading: &mut Reading) -> Flow {
    match reading.row.and_then(|i| reading.manifest.entries.get_mut(i)) {
        Some(entry) if depth == 2 => entry.encrypted = true,
        _ => reading.manifest.encrypted_keys = true,
    }
    Flow::Into
}

fn encrypted_key(reading: &mut Reading) -> Flow {
    reading.manifest.encrypted_keys = true;
    Flow::Into
}

pub(super) fn check_manifest(reading: &Reading, root: &El) -> Result<(), OdgError> {
    if !reading.root_ok {
        return Err(OdgError::ManifestMalformed {
            detail: format!("the root is <{}>, not manifest:manifest in the manifest's namespace", root.name),
        });
    }
    if reading.over {
        return Err(OdgError::Limit { kind: LimitKind::ManifestEntries, max: u64::try_from(reading.max_rows).unwrap_or(u64::MAX) });
    }
    Ok(())
}

pub(super) fn check_entries(manifest: &mut Manifest) {
    for (i, entry) in manifest.entries.iter().enumerate() {
        manifest.index.entry(entry.full_path.clone()).or_insert(i);
    }
}
