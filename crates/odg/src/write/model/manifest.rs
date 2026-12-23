//! The manifest written from the model.
//!
//! **What it lists**: the root row `/` (the kind of the package, and the attributes the model holds for it beside the media type), a row for each of `content.xml`, `styles.xml`,
//! `meta.xml` and `settings.xml` (the attributes the model holds for it, else the media type `text/xml`), and a row for each package entry the model holds, with its media type and the other
//! attributes of its row as the file had them; a folder's row is the folder's. Every entry but `mimetype` and those under `META-INF/` is listed, so that no program is offered a repair. **The
//! order is the spec's**: the root, the four parts, then the entries in the model's order, and the rows the splice adds (pictures, the thumbnail, DiaCraft's document file) after them.
//!
//! **What it does not list**: a row the model holds for an entry the package does not have (a picture of a file that is written under another name, an entry a save took out): it names nothing, and
//! LibreOffice would read it as a file the package lacks. **The root keeps its attributes** (the namespace declarations among them, and `manifest:version`), as the model holds them.

use std::sync::Arc;

use diacraft_container::xml::{El, Node};
use diacraft_doc::{Document, Part, RawAttrs};

use super::{WORDS_NAMES, ensure_declarations, root_of, set_version};
use crate::limits::Limits;
use crate::package::MANIFEST_PATH;
use crate::package::base::VERSION;
use crate::write::{WriteError, WriteWork, media_for};

use crate::ns::MANIFEST as MANIFEST_URI;

/// A row: its full path and its other attributes, in order, with the media type among them.
pub(super) struct Row {
    pub path: String,
    pub attrs: Vec<(String, String)>,
}

/// The local part of an attribute name.
fn local(name: &str) -> &str {
    name.rsplit_once(':').map_or(name, |(_, l)| l)
}

/// Whether an attribute name is the media type's (the prefix is whatever the root binds to the manifest namespace).
fn is_media_type(name: &str) -> bool {
    name.rsplit_once(':').map_or(name, |(_, local)| local) == "media-type"
}

/// The attributes of the row the model holds for `name`, if it holds one.
fn held_row<'a>(held: &'a [(Arc<str>, RawAttrs)], name: &str) -> Option<&'a RawAttrs> {
    held.iter().find(|(n, _)| &**n == name).map(|(_, a)| a)
}

/// The attributes of a row: those the model holds in their order, with the media type put in the place of the held one (forced for the root, whose media type is the kind the package says) or
/// added when there is none.
fn row_attrs(held: Option<&RawAttrs>, media: &str, force: bool, default: &[(&str, &str)]) -> Vec<(String, String)> {
    let Some(held) = held else {
        let mut attrs: Vec<(String, String)> = default.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect();
        attrs.push(("manifest:media-type".to_owned(), media.to_owned()));
        return attrs;
    };
    let mut attrs: Vec<(String, String)> = Vec::new();
    let mut found = false;
    for (k, v) in held.iter() {
        if is_media_type(k) && !found {
            found = true;
            attrs.push((k.to_owned(), if force { media.to_owned() } else { v.to_owned() }));
        } else {
            attrs.push((k.to_owned(), v.to_owned()));
        }
    }
    if !found {
        attrs.push(("manifest:media-type".to_owned(), media.to_owned()));
    }
    attrs
}

/// The row of a package entry the model holds, or none for an entry under `META-INF/` that no row ever listed.
pub(super) fn part_row(part: &Part) -> Option<Row> {
    let listed = !part.media_type.is_empty() || !part.manifest.is_empty();
    if part.name.starts_with("META-INF/") && !listed {
        return None;
    }
    let media = if part.media_type.is_empty() { media_for(&part.name) } else { &*part.media_type };
    let mut attrs = vec![("manifest:media-type".to_owned(), media.to_owned())];
    attrs.extend(part.manifest.iter().filter(|(k, _)| !is_media_type(k)).map(|(k, v)| (k.to_owned(), v.to_owned())));
    Some(Row { path: part.name.to_string(), attrs })
}

/// The rows of a package: the root's, the four parts', then `entries`'.
pub(super) fn rows(doc: &Document, media: &str, entries: impl Iterator<Item = Row>) -> Vec<Row> {
    let held: &[(Arc<str>, RawAttrs)] = doc.ext.get().map_or(&[], |d| d.odf.manifest_rows.as_slice());
    // The root row says the version the package says, whatever the file the model was read from said (`super::set_version`).
    let mut root = row_attrs(held_row(held, "/"), media, true, &[]);
    match root.iter_mut().find(|(k, _)| local(k) == "version") {
        Some(slot) => slot.1 = VERSION.to_owned(),
        None => root.insert(0, ("manifest:version".to_owned(), VERSION.to_owned())),
    }
    let mut out = vec![Row { path: "/".to_owned(), attrs: root }];
    for part in ["content.xml", "styles.xml", "meta.xml", "settings.xml"] {
        out.push(Row { path: part.to_owned(), attrs: row_attrs(held_row(held, part), "text/xml", false, &[]) });
    }
    out.extend(entries);
    out
}

/// The manifest's bytes.
pub(super) fn write(doc: &Document, rows: &[Row], limits: &Limits, work: &mut WriteWork) -> Result<Vec<u8>, WriteError> {
    if rows.len() > limits.max_manifest_entries {
        return Err(WriteError::Limit { what: "rows in the manifest", max: limits.max_manifest_entries as u64 });
    }
    let held = doc.ext.get().map(|d| d.odf.roots.as_slice());
    let mut attrs = match held.and_then(|list| list.iter().find(|(n, _)| &**n == MANIFEST_PATH)) {
        Some(_) => root_of(held, MANIFEST_PATH, VERSION),
        None => vec![("manifest:version".to_owned(), VERSION.to_owned())],
    };
    let declared = ensure_declarations(&mut attrs, &[("manifest", MANIFEST_URI)])?;
    set_version(&mut attrs, &declared, MANIFEST_URI, VERSION);
    let mut children: Vec<Node> = Vec::new();
    for row in rows {
        let mut row_attrs = vec![("manifest:full-path".to_owned(), row.path.clone())];
        row_attrs.extend(row.attrs.iter().cloned());
        children.push(Node::Text("\n ".to_owned()));
        children.push(Node::El(El { name: "manifest:file-entry".to_owned(), attrs: row_attrs, children: Vec::new() }));
    }
    children.push(Node::Text("\n".to_owned()));
    let root = El { name: "manifest:manifest".to_owned(), attrs, children };
    let bytes = diacraft_container::xml::to_bytes(&root, b"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n", b"\n", true)
        .map_err(|_| WriteError::Unsupported(WORDS_NAMES))?;
    work.charge_copy(bytes.len(), limits)?;
    if bytes.len() as u64 > limits.max_manifest_bytes {
        return Err(WriteError::Limit { what: "bytes in the manifest", max: limits.max_manifest_bytes });
    }
    Ok(bytes)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/model/manifest/tests.rs"]
mod tests;
