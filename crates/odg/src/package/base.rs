//! The package of a drawing made in code, the one the model writer starts from.
//!
//! The `odg` crate writes by splicing an edit into a package that is already there, so a drawing that has no file yet needs one to start from: the
//! smallest package the specs describe for a drawing. That is `mimetype` first and stored, `content.xml` with one page, `styles.xml` with the page's
//! layout, the five layers and the master page, `meta.xml` with the generator, `settings.xml` whose root holds nothing, and the manifest in the
//! order, every part at `office:version="1.4"`. It is written by hand from the OASIS ODF standard and holds no data of LibreOffice's but the names
//! interoperation needs, and no clock is read: one layout gives the same bytes each time. [`compose_base`] makes the package of
//! a layout; the model writer ([`crate::write_with`] with no original) makes its own from the same [`parts`], with the document's own `meta.xml`,
//! `settings.xml`, manifest rows and entries, and splices the model's pages and shapes in. A theme, a template's stencils and the snap options are
//! DiaCraft's data (`ext/`), not in this package. `docs/provenance.md` names the code it was harvested from.

use diacraft_container::zip::{ArchiveWriter, Method};

use crate::Variant;
use crate::ns::{DRAW, FO, MANIFEST, META, OFFICE, STYLE, SVG, TEXT};
use crate::package::{MANIFEST_PATH, MIMETYPE_PATH};
/// The generator, as the splice writer writes it: the application and its version.
pub(crate) use crate::write::GENERATOR;
use crate::write::WriteError;

/// The name of the one page: the name a new drawing's first page has.
pub(crate) const PAGE_NAME: &str = "Page-1";

/// The master page the page names, and the layout the master page names.
pub(crate) const MASTER_PAGE: &str = "Default";
const LAYOUT: &str = "PM1";

/// The five layers every drawing's layer set names (names only).
pub(crate) const LAYERS: [&str; 5] = ["layout", "background", "backgroundobjects", "controls", "measurelines"];

/// The version every part says it is.
pub(crate) const VERSION: &str = "1.4";

/// The words of a refusal of a page whose size is not a length.
pub(crate) const NO_SIZE: &str =
    "a first page whose width and height are not both lengths above 0 (the package a drawing is written onto is made for that page's size)";

/// What the package is made for: its kind and the page it starts, the page's size in inches (the unit of the model's pages).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct BaseLayout {
    /// A drawing (`.odg`) or a drawing template (`.otg`): the media type `mimetype` and the manifest's root row state.
    pub variant: Variant,
    /// The page's width in inches.
    pub width: f64,
    /// The page's height in inches.
    pub height: f64,
    /// The page's print margins in inches: left, right, top, bottom. 0 where the page holds none.
    pub margins: [f64; 4],
    /// Whether the paper is held with its long side across (`style:print-orientation`).
    pub landscape: bool,
    /// Whether the layout says which way the paper is held. The reader gives the page a `PrintPageOrientation` cell from it, which the blank page a new drawing starts
    /// from has never had (its orientation is the size's), so the blank page's layout says none and a template's, which has always had the cell, does.
    pub stated: bool,
}

/// The five parts of the package of `layout`, as text.
pub(crate) struct Parts {
    pub content: String,
    pub styles: String,
    pub meta: String,
    pub settings: String,
    pub manifest: String,
}

/// The namespace declaration of a part's root, `xmlns:` with its prefix and URI (ODF Part 3, §1.5).
fn ns_decl(prefix: &str, uri: &str) -> String {
    format!("xmlns:{prefix}=\"{uri}\"")
}

/// A length as ODF writes it, in inches: the shortest decimal that reads back exactly. `None` for a size that is not a length (not finite or not above 0).
fn inches(length: f64) -> Option<String> {
    (length.is_finite() && length > 0.0).then(|| format!("{length}in"))
}

/// A part's text: the declaration, the root with its declarations and version, and `body`.
pub(crate) fn xml(namespaces: &[String], root: &str, body: &str) -> String {
    format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<{root} {} office:version=\"{VERSION}\">{body}</{root}>\n", namespaces.join(" "))
}

fn content() -> String {
    xml(
        &[ns_decl("office", OFFICE), ns_decl("style", STYLE), ns_decl("text", TEXT), ns_decl("draw", DRAW), ns_decl("fo", FO), ns_decl("svg", SVG)],
        "office:document-content",
        &format!(
            "<office:font-face-decls></office:font-face-decls><office:automatic-styles></office:automatic-styles>\
             <office:body><office:drawing><draw:page draw:name=\"{PAGE_NAME}\" draw:master-page-name=\"{MASTER_PAGE}\"></draw:page></office:drawing></office:body>"
        ),
    )
}

fn styles(layout: &BaseLayout) -> Option<String> {
    let (width, height) = (inches(layout.width)?, inches(layout.height)?);
    let orientation = match (layout.stated, layout.landscape) {
        (false, _) => String::new(),
        (true, true) => " style:print-orientation=\"landscape\"".to_owned(),
        (true, false) => " style:print-orientation=\"portrait\"".to_owned(),
    };
    let [left, right, top, bottom] = layout.margins.map(|m| if m.is_finite() && m > 0.0 { format!("{m}in") } else { "0in".to_owned() });
    let layers: String = LAYERS.iter().map(|name| format!("<draw:layer draw:name=\"{name}\"/>")).collect();
    Some(xml(
        &[ns_decl("office", OFFICE), ns_decl("style", STYLE), ns_decl("text", TEXT), ns_decl("draw", DRAW), ns_decl("fo", FO), ns_decl("svg", SVG)],
        "office:document-styles",
        &format!(
            "<office:font-face-decls></office:font-face-decls><office:styles></office:styles>\
             <office:automatic-styles><style:page-layout style:name=\"{LAYOUT}\">\
             <style:page-layout-properties fo:margin-top=\"{top}\" fo:margin-bottom=\"{bottom}\" fo:margin-left=\"{left}\" fo:margin-right=\"{right}\" \
             fo:page-width=\"{width}\" fo:page-height=\"{height}\"{orientation}/></style:page-layout></office:automatic-styles>\
             <office:master-styles><draw:layer-set>{layers}</draw:layer-set><style:master-page style:name=\"{MASTER_PAGE}\" style:page-layout-name=\"{LAYOUT}\"/></office:master-styles>"
        ),
    ))
}

fn meta() -> String {
    xml(
        &[ns_decl("office", OFFICE), ns_decl("meta", META)],
        "office:document-meta",
        &format!("<office:meta><meta:generator>{GENERATOR}</meta:generator></office:meta>"),
    )
}

/// The default settings: **a root that holds nothing**. The ODF 1.4 schema has no empty `office:settings` (it holds one set of items or more), so it
/// refuses an `<office:settings/>`, and it takes a root with no child; the comparison counts such a part as none (`compare::canon`, `EMPTY_PARTS`).
/// It is written as the model writer writes the tree a read of it gives back (an empty element closed in its tag), so that the second save of a
/// drawing that held no settings is the first's bytes.
fn settings() -> String {
    let office = ns_decl("office", OFFICE);
    format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<office:document-settings {office} office:version=\"{VERSION}\"/>\n")
}

/// The manifest: the root row, then a row for each part in the order of R11. `mimetype` and the manifest itself are not listed.
fn manifest(variant: Variant) -> String {
    let manifest = ns_decl("manifest", MANIFEST);
    let mut out = format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<manifest:manifest {manifest} manifest:version=\"{VERSION}\">\n");
    out.push_str(&format!(
        " <manifest:file-entry manifest:full-path=\"/\" manifest:version=\"{VERSION}\" manifest:media-type=\"{}\"/>\n",
        variant.media_type()
    ));
    for part in ["content.xml", "styles.xml", "meta.xml", "settings.xml"] {
        out.push_str(&format!(" <manifest:file-entry manifest:full-path=\"{part}\" manifest:media-type=\"text/xml\"/>\n"));
    }
    out.push_str("</manifest:manifest>\n");
    out
}

/// The parts of the package of `layout`: `Err` says in words why there are none (a page whose size is no length).
pub(crate) fn parts(layout: &BaseLayout) -> Result<Parts, WriteError> {
    let styles = styles(layout).ok_or(WriteError::Unsupported(NO_SIZE))?;
    Ok(Parts { content: content(), styles, meta: meta(), settings: settings(), manifest: manifest(layout.variant) })
}

/// The package of a drawing whose one page is as `layout` says: the bytes of an `.odg` or an `.otg`. `Err` says in words why there is none (a size that is no length, or an
/// archive the container's writer refused).
#[cfg_attr(not(test), expect(dead_code, reason = "the package tests build the starting package with it"))]
pub(crate) fn compose_base(layout: &BaseLayout) -> Result<Vec<u8>, WriteError> {
    let Parts { content, styles, meta, settings, manifest } = parts(layout)?;
    let mut archive = ArchiveWriter::new();
    // The media type first, stored, with no extra field.
    archive.add(MIMETYPE_PATH, layout.variant.media_type().as_bytes(), Method::Stored).map_err(WriteError::Package)?;
    for (name, text) in
        [("content.xml", &content), ("styles.xml", &styles), ("meta.xml", &meta), ("settings.xml", &settings), (MANIFEST_PATH, &manifest)]
    {
        archive.add(name, text.as_bytes(), Method::Deflated).map_err(WriteError::Package)?;
    }
    archive.finish().map_err(WriteError::Package)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/package/base/tests.rs"]
mod tests;
