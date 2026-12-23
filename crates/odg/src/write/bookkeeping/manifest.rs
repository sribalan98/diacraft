//! The manifest edited by rows: a row added is put after the last existing row, one taken out is
//! taken out with the white space before it and nothing else of the manifest moves: the rows' order, the root's attributes, every row a save
//! did not touch keep their bytes, in the quotes and spacing the file used (a manifest written again from a model fails this as soon as the
//! source used single quotes).
//!
//! A new row is written as the last row is: the element's name and the names of its attributes as the file wrote them (so a manifest whose
//! prefix is not `manifest` is added to in its own prefix), with the white space before the last row before it. Rows are found by namespace
//! (the manifest's, whatever the prefix), as the package layer finds them.
mod scan;

use std::collections::{HashMap, HashSet};

use diacraft_container::Work;
use diacraft_container::xml::ParseOptions;
use diacraft_container::xml_scan::scan_tags_with;

use crate::limits::Limits;
use crate::write::splice::{Splicer, escape_value};
use crate::write::{WriteError, WriteWork};
use scan::Scan;

/// Where a row's `manifest:media-type` value lies (the bytes between its quotes, as written) and the quote the file wrote it in.
#[derive(Clone, Copy)]
struct MediaAt {
    value: (usize, usize),
    quote: u8,
}

/// A row of the manifest: its `manifest:full-path`, its unit (the white space before it, and the element) and where its media type is.
struct Row {
    path: String,
    lead: usize,
    end: usize,
    media: Option<MediaAt>,
}

/// How the file writes a row.
struct Style {
    element: String,
    full_path: String,
    media_type: String,
    /// The white space before the last row.
    indent: String,
}

/// The rows of a manifest and where they lie.
pub(crate) struct Manifest<'a> {
    bytes: &'a [u8],
    rows: Vec<Row>,
    style: Option<Style>,
    /// Where the root's end tag starts.
    root_close: usize,
    /// The place in `rows` of the first row for the package itself (`/`), which is the one the package layer reads.
    root_row: Option<usize>,
    /// The media type the save states for the package: where the root row's is, and the text to put there.
    root_media: Option<(MediaAt, String)>,
}

impl<'a> Manifest<'a> {
    /// The rows of the manifest `bytes`, charged to the work.
    pub(crate) fn scan(bytes: &'a [u8], limits: &Limits, work: &mut WriteWork) -> Result<Manifest<'a>, WriteError> {
        work.charge_scan(bytes.len(), limits)?;
        let mut scan = Scan {
            bytes,
            rows: Vec::new(),
            style: None,
            root_close: bytes.len(),
            root_row: None,
            bound: HashMap::new(),
            declared: Vec::new(),
            open_row: None,
            spans: Vec::new(),
        };
        let mut container = Work::default();
        let mut walked = 0u64;
        // The manifest is read as the package layer reads it, which accepts the OpenOffice.org document type declaration (an external id and no internal
        // subset), so the save reads its own file as the reader does.
        let options = ParseOptions { allow_external_doctype: true, ..ParseOptions::default() };
        scan_tags_with::<()>(bytes, &limits.manifest_xml(), options, &mut container, |tag| {
            walked += 1;
            scan.visit(tag);
            Ok(())
        })
        .map_err(|e| match e {
            diacraft_container::xml_scan::ScanError::Xml(error) => {
                WriteError::Original(crate::OdgError::Xml { part: crate::package::MANIFEST_PATH.to_owned(), error })
            }
            diacraft_container::xml_scan::ScanError::Visit(()) => WriteError::Mismatch("a manifest scan refused itself"),
        })?;
        work.elements_walked = work.elements_walked.saturating_add(walked);
        work.package.scan_events = work.package.scan_events.saturating_add(container.xml_events);
        Ok(Manifest { bytes, rows: scan.rows, style: scan.style, root_close: scan.root_close, root_row: scan.root_row, root_media: None })
    }

    /// States `media` as the media type of the package, in the root row, which keeps every other byte it has: the edit puts the text where the
    /// value of the row's `manifest:media-type` is, whole, in the quote the file wrote it in. A manifest with no root row, or one whose root row has
    /// no `manifest:media-type`, has no place to state it: a [`WriteError::MediaType`] and nothing is changed.
    pub(crate) fn state_root_media(&mut self, media: &str) -> Result<(), WriteError> {
        let Some(root) = self.root_row.and_then(|at| self.rows.get(at)) else {
            return Err(WriteError::MediaType(
                "the manifest has no root entry (a row for the package itself, with the full path /) to state the media type in",
            ));
        };
        let Some(at) = root.media else {
            return Err(WriteError::MediaType("the manifest's root entry has no media type to change"));
        };
        self.root_media = Some((at, media.to_owned()));
        Ok(())
    }

    /// The manifest with the rows whose paths are in `remove` taken out and a row for each of `add` (path, media type) after the last: the
    /// paths in `remove` are those of the entries a save drops, and a row is told by its path as written (a folder's with its slash or without).
    pub(crate) fn edit(
        self,
        remove: &HashSet<String>,
        add: &[(String, String)],
        limits: &Limits,
        work: &mut WriteWork,
    ) -> Result<Vec<u8>, WriteError> {
        let mut splicer = Splicer::new(self.bytes);
        for row in self.rows.iter().filter(|r| remove.contains(&r.path)) {
            splicer.remove(row.lead, row.end);
        }
        if let Some((at, media)) = &self.root_media {
            splicer.replace(at.value.0, at.value.1, escape_value(media, at.quote));
        }
        if !add.is_empty() {
            let style = self.style.as_ref();
            let (element, fp, mt, indent) = match style {
                Some(s) => (s.element.as_str(), s.full_path.as_str(), s.media_type.as_str(), s.indent.as_str()),
                None => ("manifest:file-entry", "manifest:full-path", "manifest:media-type", "\n "),
            };
            let at = self.rows.last().map_or(self.root_close, |r| r.end);
            let mut text = String::new();
            for (path, media) in add {
                text.push_str(&format!("{indent}<{element} {fp}=\"{}\" {mt}=\"{}\"/>", escape_value(path, b'"'), escape_value(media, b'"')));
            }
            splicer.insert(at, text);
        }
        splicer.apply(work, limits)
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/bookkeeping/manifest/tests.rs"]
mod tests;
