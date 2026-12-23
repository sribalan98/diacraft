//! Minimal `.odg` packages built in code for the flattening tests.

use super::*;

/// A drawing of one A4 page holding `n` rectangles in a row of rows, each on the style `gr1`.
pub(super) fn drawing(n: usize) -> Vec<u8> {
    drawing_of(&rectangles(n))
}

/// `n` rectangles in rows, each on the style `gr1`.
pub(super) fn rectangles(n: usize) -> String {
    (0..n)
        .map(|k| {
            format!(
                "<draw:custom-shape draw:style-name=\"gr1\" draw:layer=\"layout\" draw:name=\"S{k}\" svg:width=\"1cm\" svg:height=\"1cm\" svg:x=\"{}cm\" svg:y=\"{}cm\"><text:p/><draw:enhanced-geometry svg:viewBox=\"0 0 21600 21600\" draw:type=\"non-primitive\" draw:enhanced-path=\"M 0 0 L 21600 0 21600 21600 0 21600 0 0 Z N\"/></draw:custom-shape>",
                k % 15,
                k / 15 % 25
            )
        })
        .collect()
}

/// A drawing of one A4 page holding `shapes`, which may name the style `gr1` (a blue fill and a black line).
pub(super) fn drawing_of(shapes: &str) -> Vec<u8> {
    drawing_with_styles(shapes, "")
}

pub(super) fn drawing_with_styles(shapes: &str, styles: &str) -> Vec<u8> {
    drawing_with_pages(&[shapes.to_owned()], styles)
}

/// A drawing of one page for each string of `pages` (its shapes), with `styles` in its automatic styles.
pub(super) fn drawing_with_pages(pages: &[String], styles: &str) -> Vec<u8> {
    let body: String = pages
        .iter()
        .enumerate()
        .map(|(at, shapes)| format!("<draw:page draw:name=\"p{}\" draw:master-page-name=\"Default\">{shapes}</draw:page>", at + 1))
        .collect();
    let content = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><office:document-content {NS} office:version=\"1.3\"><office:automatic-styles><style:style style:name=\"gr1\" style:family=\"graphic\"><style:graphic-properties draw:fill=\"solid\" draw:fill-color=\"#3465a4\" draw:stroke=\"solid\" svg:stroke-color=\"#000000\"/></style:style>{styles}</office:automatic-styles><office:body><office:drawing>{body}</office:drawing></office:body></office:document-content>"
    );
    let styles = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><office:document-styles {NS} office:version=\"1.3\"><office:styles/><office:automatic-styles><style:page-layout style:name=\"PM1\"><style:page-layout-properties fo:page-width=\"21cm\" fo:page-height=\"29.7cm\" style:print-orientation=\"portrait\"/></style:page-layout></office:automatic-styles><office:master-styles><draw:layer-set><draw:layer draw:name=\"layout\"/></draw:layer-set><style:master-page style:name=\"Default\" style:page-layout-name=\"PM1\"/></office:master-styles></office:document-styles>"
    );
    let manifest = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><manifest:manifest xmlns:manifest=\"urn:oasis:names:tc:opendocument:xmlns:manifest:1.0\" manifest:version=\"1.3\"><manifest:file-entry manifest:full-path=\"/\" manifest:media-type=\"{DRAWING}\"/><manifest:file-entry manifest:full-path=\"content.xml\" manifest:media-type=\"text/xml\"/><manifest:file-entry manifest:full-path=\"styles.xml\" manifest:media-type=\"text/xml\"/></manifest:manifest>"
    );
    let mut w = ArchiveWriter::new();
    w.add("mimetype", DRAWING.as_bytes(), Method::Stored).unwrap();
    w.add("content.xml", content.as_bytes(), Method::Deflated).unwrap();
    w.add("styles.xml", styles.as_bytes(), Method::Deflated).unwrap();
    w.add("META-INF/manifest.xml", manifest.as_bytes(), Method::Deflated).unwrap();
    w.finish().unwrap()
}
