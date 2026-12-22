//! The scan of a manifest's bytes: its rows, its style, where its root closes and the namespaces in force.

use crate::write::bookkeeping::manifest::MediaAt;
use crate::write::bookkeeping::manifest::Row;
use crate::write::bookkeeping::manifest::Style;
use diacraft_container::xml_scan::{AttrSpan, Tag, TagKind, is_blank, tag_attributes};
use std::collections::HashMap;

pub(super) use crate::ns::MANIFEST as MANIFEST_URI;

/// The row being read: its path, where its unit starts, how it is written and where its media type is.
pub(super) struct OpenRow {
    path: String,
    lead: usize,
    style: Option<Style>,
    media: Option<MediaAt>,
}

pub(super) struct Scan<'a> {
    pub(super) bytes: &'a [u8],
    pub(super) rows: Vec<Row>,
    pub(super) style: Option<Style>,
    pub(super) root_close: usize,
    pub(super) root_row: Option<usize>,
    /// Each prefix in force, to the URIs bound to it, the innermost last, and how many each open element declared.
    pub(super) bound: HashMap<String, Vec<String>>,
    pub(super) declared: Vec<Vec<String>>,
    pub(super) open_row: Option<OpenRow>,
    pub(super) spans: Vec<AttrSpan>,
}

impl Scan<'_> {
    fn uri(&self, prefix: &str) -> Option<&str> {
        self.bound.get(prefix).and_then(|s| s.last()).map(String::as_str)
    }

    pub(super) fn visit(&mut self, tag: &Tag<'_>) {
        if tag.kind == TagKind::Close {
            if tag.depth == 0 {
                self.root_close = tag.start;
            }
            for prefix in self.declared.pop().unwrap_or_default() {
                if let Some(stack) = self.bound.get_mut(&prefix) {
                    stack.pop();
                }
            }
            if tag.depth == 1 {
                self.finish_row(tag.end);
            }
            return;
        }
        self.spans.clear();
        let parsed = tag_attributes(self.bytes, tag.start, tag.end, &mut self.spans).is_some();
        let mut made = Vec::new();
        for i in 0..self.spans.len() {
            let Some(a) = self.spans.get(i).copied() else { break };
            let name = String::from_utf8_lossy(self.bytes.get(a.name.0..a.name.1).unwrap_or_default()).into_owned();
            let prefix = if name == "xmlns" { Some(String::new()) } else { name.strip_prefix("xmlns:").map(str::to_owned) };
            if let Some(prefix) = prefix {
                let value = crate::package::unescape(self.bytes.get(a.value.0..a.value.1).unwrap_or_default());
                self.bound.entry(prefix.clone()).or_default().push(value);
                made.push(prefix);
            }
        }
        self.declared.push(made);
        if tag.depth == 1 && parsed && self.is_row(tag.name) {
            self.read_row(tag);
        }
        if tag.kind == TagKind::Empty {
            self.close_empty(tag);
        }
    }

    /// An empty element is closed as it is opened: its declarations go out of force, and when it is the row being read the row ends with it. An
    /// empty element inside a row (the `manifest:algorithm` of its encryption data) does not end the row.
    fn close_empty(&mut self, tag: &Tag<'_>) {
        for prefix in self.declared.pop().unwrap_or_default() {
            if let Some(stack) = self.bound.get_mut(&prefix) {
                stack.pop();
            }
        }
        if tag.depth == 1 {
            self.finish_row(tag.end);
        }
    }

    /// The row being read ends at `end`: it is kept, and the first row for `/` is noted as the root.
    fn finish_row(&mut self, end: usize) {
        let Some(open) = self.open_row.take() else { return };
        if open.path == "/" && self.root_row.is_none() {
            self.root_row = Some(self.rows.len());
        }
        self.rows.push(Row { path: open.path, lead: open.lead, end, media: open.media });
        self.style = open.style.or(self.style.take());
    }

    /// Whether the element is `file-entry` of the manifest's namespace.
    fn is_row(&self, name: &str) -> bool {
        let (prefix, local) = name.split_once(':').unwrap_or(("", name));
        local == "file-entry" && self.uri(prefix) == Some(MANIFEST_URI)
    }

    /// Notes the row of the tag just opened: its path, where its unit starts and how it is written.
    fn read_row(&mut self, tag: &Tag<'_>) {
        let lead = match tag.text_before {
            Some((from, to)) if is_blank(self.bytes.get(from..to).unwrap_or_default()) => from,
            _ => tag.start,
        };
        let (mut path, mut full_path, mut media_type, mut media) = (None, None, None, None);
        for a in &self.spans {
            let name = String::from_utf8_lossy(self.bytes.get(a.name.0..a.name.1).unwrap_or_default()).into_owned();
            let Some((prefix, local)) = name.split_once(':') else { continue };
            if self.uri(prefix) != Some(MANIFEST_URI) {
                continue;
            }
            match local {
                "full-path" if path.is_none() => {
                    path = Some(crate::package::unescape(self.bytes.get(a.value.0..a.value.1).unwrap_or_default()));
                    full_path = Some(name.clone());
                }
                "media-type" if media_type.is_none() => {
                    media_type = Some(name.clone());
                    media = Some(MediaAt { value: a.value, quote: a.quote });
                }
                _ => {}
            }
        }
        let style = full_path.zip(media_type).map(|(full_path, media_type)| Style {
            element: tag.name.to_owned(),
            full_path,
            media_type,
            indent: String::from_utf8_lossy(self.bytes.get(lead..tag.start).unwrap_or_default()).into_owned(),
        });
        // A row with no path is not a row the package layer reads: it stays where it is.
        self.open_row = path.map(|path| OpenRow { path, lead, style, media });
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/bookkeeping/manifest/scan/tests.rs"]
mod tests;
