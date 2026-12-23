//! The format readers `file.open` tries before its VSDX package reader, in order.

use serde_json::Value;

use crate::Session;
use crate::error::Result;

use super::Loaded;

/// The readers `file.open` tries in order: each sniffs the file, and opens it when it is the reader's.
const OPENERS: [(Sniff, Open); 10] = [
    // The file's own bytes decide, not its extension (as for a VSDX file), and in this order: a `.diacraft` file first (neither of the others can claim one), then an
    // OpenDocument drawing, then a draw.io file, then a VSDX package.
    (sniff_native, try_native),
    // An `.odg` is read by its own reader within that reader's limits, each cap that counts memory lowered to what the reservation leaves beside the
    // file (`odg_limits`). The reservation is given back after the read.
    (sniff_odg, try_odg),
    // A draw.io file: its root says so, whatever the file is called. It opens as a new drawing; a file the reader says is no drawing of its kind (an image that holds none) goes on
    // to the readers below.
    (sniff_mxfile, try_drawio),
    (sniff_scenejson, try_scenejson),
    // A legacy XML drawing: its root says so, and an XML file named as one gets this reader's words for what is wrong with it.
    (sniff_legacyxml, try_legacy_xml),
    // An SVG or an SVGZ, asked after the draw.io reader, which declines an SVG that holds no diagram: a new drawing holding one picture.
    (sniff_svg, try_svg),
    // A DOT graph has no mark of its own in its first bytes that another text file could not have, so its name says what it is; a file the readers above claimed is theirs, and a package is the
    // VSDX reader's.
    (sniff_dot, try_dot),
    // A GraphML graph is told by its name too, for the same reason.
    (sniff_graphml, try_graphml),
    // A Mermaid flowchart is text whose first word any other text could have, so its name says what it is.
    (sniff_mermaid, try_mermaid),
    // A BPMN model is told by its name too, as any XML file could hold one.
    (sniff_bpmn, try_bpmn),
];

/// What trying a format reader gave: the open answer, or the bytes for the next reader.
pub(super) enum Tried {
    Done(Value),
    Declined(Loaded),
}

/// Whether a file is one format reader's.
type Sniff = fn(&str, &[u8]) -> bool;

/// Opens a file one format reader claimed, or declines it.
type Open = fn(&mut Session, &str, &str, Loaded, bool) -> Result<Tried>;

/// Opens a file a draw.io-like reader claimed and reads its answer, or declines it.
type Read = fn(&mut Session, &str, &str, Vec<u8>, &crate::memory::Reservation) -> Result<crate::drawiofile::Outcome>;

/// Tries the format readers in order; an open answer stops the list, and a declined file goes on.
pub(super) fn try_formats(s: &mut Session, cmd: &str, path: &str, mut loaded: Loaded, edit_template: bool) -> Result<Tried> {
    for &(sniff, open) in &OPENERS {
        if !sniff(path, &loaded.bytes) {
            continue;
        }
        let current = loaded;
        match open(s, cmd, path, current, edit_template)? {
            Tried::Done(value) => return Ok(Tried::Done(value)),
            Tried::Declined(back) => loaded = back,
        }
    }
    Ok(Tried::Declined(loaded))
}

/// Whether a reader of a format DiaCraft imports claims `bytes`, the file at `path`: not a `.diacraft` file, an OpenDocument drawing or a VSDX package.
pub(crate) fn is_import(path: &str, bytes: &[u8]) -> bool {
    !sniff_native(path, bytes) && !sniff_odg(path, bytes) && OPENERS.iter().any(|&(sniff, _)| sniff(path, bytes))
}

fn sniff_native(_: &str, bytes: &[u8]) -> bool {
    diacraft_native::sniff(bytes).is_some()
}

fn sniff_odg(_: &str, bytes: &[u8]) -> bool {
    diacraft_odg::sniff(bytes).is_some()
}

fn sniff_mxfile(_: &str, bytes: &[u8]) -> bool {
    diacraft_mxfile::sniff(bytes).is_some()
}

fn sniff_scenejson(_: &str, bytes: &[u8]) -> bool {
    diacraft_scenejson::sniff(bytes).is_some()
}

fn sniff_legacyxml(path: &str, bytes: &[u8]) -> bool {
    crate::legacyxmlfile::is_ours(std::path::Path::new(path), bytes)
}

fn sniff_svg(path: &str, bytes: &[u8]) -> bool {
    crate::svgfile::is_ours(path, bytes)
}

fn sniff_dot(path: &str, bytes: &[u8]) -> bool {
    crate::dotfile::is_ours(path, bytes)
}

fn sniff_graphml(path: &str, bytes: &[u8]) -> bool {
    crate::graphmlfile::is_ours(path, bytes)
}

fn sniff_mermaid(path: &str, bytes: &[u8]) -> bool {
    crate::mermaidfile::is_ours(path, bytes)
}

fn sniff_bpmn(path: &str, bytes: &[u8]) -> bool {
    crate::bpmnfile::is_ours(path, bytes)
}

fn try_native(s: &mut Session, cmd: &str, path: &str, loaded: Loaded, edit_template: bool) -> Result<Tried> {
    super::open_native(s, cmd, path, loaded, edit_template).map(Tried::Done)
}

fn try_odg(s: &mut Session, cmd: &str, path: &str, loaded: Loaded, edit_template: bool) -> Result<Tried> {
    let variant = diacraft_odg::sniff(&loaded.bytes);
    match variant {
        Some(variant) => super::open_odg(s, cmd, path, loaded, variant, edit_template).map(Tried::Done),
        None => Ok(Tried::Declined(loaded)),
    }
}

fn try_reader(s: &mut Session, cmd: &str, path: &str, mut loaded: Loaded, open: Read, word: &str) -> Result<Tried> {
    match open(s, cmd, path, std::mem::take(&mut loaded.bytes), &loaded.room)? {
        crate::drawiofile::Outcome::Done(done) => super::open_import_result(cmd, s, word, &done).map(Tried::Done),
        crate::drawiofile::Outcome::NotMine(given_back) => {
            loaded.bytes = given_back;
            Ok(Tried::Declined(loaded))
        }
    }
}

fn try_drawio(s: &mut Session, cmd: &str, path: &str, loaded: Loaded, _: bool) -> Result<Tried> {
    try_reader(s, cmd, path, loaded, crate::drawiofile::open, "drawio")
}

fn try_scenejson(s: &mut Session, cmd: &str, path: &str, loaded: Loaded, _: bool) -> Result<Tried> {
    try_reader(s, cmd, path, loaded, crate::scenejsonfile::open, "excalidraw")
}

fn try_legacy_xml(s: &mut Session, cmd: &str, path: &str, loaded: Loaded, _: bool) -> Result<Tried> {
    super::open_legacy_xml(s, cmd, path, loaded).map(Tried::Done)
}

fn try_svg(s: &mut Session, cmd: &str, path: &str, loaded: Loaded, _: bool) -> Result<Tried> {
    super::open_svg(s, cmd, path, loaded).map(Tried::Done)
}

fn try_dot(s: &mut Session, cmd: &str, path: &str, loaded: Loaded, _: bool) -> Result<Tried> {
    let done = crate::dotfile::open(s, cmd, path, loaded.bytes, &loaded.room)?;
    super::open_import_result(cmd, s, "dot", &done).map(Tried::Done)
}

fn try_graphml(s: &mut Session, cmd: &str, path: &str, loaded: Loaded, _: bool) -> Result<Tried> {
    let done = crate::graphmlfile::open(s, cmd, path, loaded.bytes, &loaded.room)?;
    super::open_import_result(cmd, s, "graphml", &done).map(Tried::Done)
}

fn try_mermaid(s: &mut Session, cmd: &str, path: &str, loaded: Loaded, _: bool) -> Result<Tried> {
    let done = crate::mermaidfile::open(s, cmd, path, loaded.bytes, &loaded.room)?;
    super::open_import_result(cmd, s, "mermaid", &done).map(Tried::Done)
}

fn try_bpmn(s: &mut Session, cmd: &str, path: &str, loaded: Loaded, _: bool) -> Result<Tried> {
    super::open_bpmn(s, cmd, path, loaded).map(Tried::Done)
}
