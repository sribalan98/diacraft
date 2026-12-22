//! The importers that the names of files tell, and the most bytes each takes.
//!
//! Such a reader takes less than a package holds, so a larger file with its name is refused before it is read whole, by every way in: Open, the command line and the browser. The name alone
//! does not settle it: a drawing in another format may have been given that name, and the readers that know their files by their bytes come first. So the first bytes of a file past the
//! reader's most are looked at, and a file another reader claims keeps that reader's most.
//!
//! **A new importer told by its name has one line in [`NAMED`].**

use diacraft_mxfile::limits::MAX_FILE_BYTES as MAX_DIAGRAM_BYTES;

use crate::draw::pictures::svg::{self, HEAD_BYTES, MAX_SVG_PICTURE_BYTES};

const NAMED: [Named; 5] = [
    Named { ours: crate::dotfile::is_named, most: diacraft_dot::MAX_FILE_BYTES as u64 },
    Named { ours: crate::graphmlfile::is_named, most: diacraft_graphml::MAX_FILE_BYTES as u64 },
    Named { ours: crate::legacyxmlfile::is_named, most: MAX_LEGACY_BYTES },
    Named { ours: crate::bpmnfile::is_named, most: diacraft_bpmn::MAX_FILE_BYTES as u64 },
    Named { ours: crate::mermaidfile::is_named, most: diacraft_mermaid::MAX_FILE_BYTES as u64 },
];

/// The most bytes of a legacy XML drawing, which its root tells under any name.
const MAX_LEGACY_BYTES: u64 = diacraft_vdx::MAX_FILE_BYTES as u64;

/// A reader told by the name of its files.
struct Named {
    /// Whether a file with this name is the reader's.
    ours: fn(&str) -> bool,
    /// The most bytes it takes.
    most: u64,
}

fn reader(name: &str) -> Option<&'static Named> {
    NAMED.iter().find(|reader| (reader.ours)(name))
}

/// How many of the first bytes of the file called `name`, `size` bytes long, [`file_limit`] needs before the rest is read: none, unless the name's reader takes less than that.
pub fn probe_length(name: &str, size: u64) -> usize {
    if reader(name).is_some_and(|reader| size > reader.most) { HEAD_BYTES } else { 0 }
}

/// The most bytes the file called `name` may hold, whose first bytes, as many as [`probe_length`] said, are `head`: `None` for a name that tells no reader and for a drawing package or a
/// flat OpenDocument drawing under such a name, which have the most of any drawing.
pub fn file_limit(name: &str, head: &[u8]) -> Option<u64> {
    let reader = reader(name)?;
    if is_package(head) || (diacraft_odg::Form::of(head) == diacraft_odg::Form::Flat && diacraft_odg::sniff(head).is_some()) {
        return None;
    }
    Some(match diacraft_mxfile::sniff(head) {
        Some(diacraft_mxfile::Kind::Svg) if has_no_diagram(head) => MAX_SVG_PICTURE_BYTES,
        Some(_) => MAX_DIAGRAM_BYTES,
        None if svg::is_gzip(head) || diacraft_doc::standin::is_svg(head) => MAX_SVG_PICTURE_BYTES,
        None if diacraft_vdx::sniff(head) => MAX_LEGACY_BYTES,
        None => reader.most,
    })
}

/// Whether `bytes` start a ZIP archive, as a `.diacraft` file, an OpenDocument package and a VSDX package do: no importer told by its name takes one.
pub(crate) fn is_package(bytes: &[u8]) -> bool {
    bytes.starts_with(b"PK\x03\x04")
}

/// Whether the start tag of the SVG `head` begins is whole and names no diagram. Until it does, the file may hold one.
fn has_no_diagram(head: &[u8]) -> bool {
    use diacraft_container::xml::{PullLimits, XmlText};
    let limits = PullLimits { xml: Default::default(), max_document_nodes: 1_024 };
    let Ok(text) = XmlText::new(head) else { return false };
    text.pull(&limits, Default::default()).is_ok_and(|(_, root)| root.attr("content").is_none())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/import/by_name/tests.rs"]
mod tests;
