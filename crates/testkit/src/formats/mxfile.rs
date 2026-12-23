//! draw.io files built in code, so that a reader can be tested from the bytes in and a hostile file made as
//! easily as an honest one.
//!
//! Nothing here comes from a file made by another program: the XML is the text a test writes, and the builders only supply what that leaves out (the
//! root cell and the first layer, the wrapper of a page). [`encode`] is the forward steps, [`bare_model`], [`plain_page`], [`compressed_page`] and
//! [`mxfile`] make the document, and [`bomb`] makes the stream that no honest writer makes.

// A fixture that cannot be built must fail its test, like an assertion; the shipped-code ban on panicking (AGENTS.md, Never crash) is for
// code that runs for users.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, reason = "test support: a broken fixture must fail the test that builds it")]

pub use diacraft_testkit_base::base64::base64;

use std::io::Write;

use flate2::Compression;
use flate2::write::{DeflateEncoder, ZlibEncoder};

/// The root cell and the first layer: what every model starts with.
pub const ROOT_CELLS: &str = r#"<mxCell id="0"/><mxCell id="1" parent="0"/>"#;

/// The kinds of drawing the counted-memory tests of the draw.io reader read: the things a drawing can repeat that the reader builds in different ways.
/// The first thirteen are the kinds the readback measured; the rest hold what those thirteen leave out. `pages` repeats a page of one box, not a cell.
pub const COUNTED_KINDS: [&str; 21] = [
    "rect",
    "label",
    "html",
    "data",
    "long",
    "curves",
    "lines",
    "edge",
    "group",
    "picture",
    "ellipse",
    "rounded",
    "link",
    "standin",
    "layers",
    "edgelabel",
    "styled",
    "glued",
    "member",
    "onto",
    "pages",
];

/// `text` as JavaScript's `encodeURIComponent` writes it: every byte of its UTF-8 as `%XX` (upper case) but those of `A-Z a-z 0-9 - _ . ! ~ * ' ( )`.
pub fn uri_encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for &b in text.as_bytes() {
        if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) {
            out.push(char::from(b));
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// `data` as raw DEFLATE (no header, no checksum) at `level`.
pub fn deflate_raw(data: &[u8], level: u32) -> Vec<u8> {
    let mut enc = DeflateEncoder::new(Vec::new(), Compression::new(level));
    enc.write_all(data).unwrap();
    enc.finish().unwrap()
}

/// `data` as a zlib stream (a two-byte header, DEFLATE and the Adler-32) at `level`.
pub fn deflate_zlib(data: &[u8], level: u32) -> Vec<u8> {
    let mut enc = ZlibEncoder::new(Vec::new(), Compression::new(level));
    enc.write_all(data).unwrap();
    enc.finish().unwrap()
}

/// The forward steps on the XML of a model: URI-encoded, deflated at level 9 (raw), the one the reference snippet uses, and written in Base64. This
/// is the text of a compressed page. A test compares the XML a stream decodes to, never the compressed bytes: different DEFLATE encoders give
/// different bytes.
pub fn encode(xml: &str) -> String {
    base64(&deflate_raw(uri_encode(xml).as_bytes(), 9))
}

/// `value` as the text of an attribute value written in double quotes.
pub fn escape_attr(value: &str) -> String {
    value.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\n', "&#xa;")
}

/// A model that holds the root cell `0`, the layer `1` and then `cells` (the XML of more cells, written as the test wants them).
pub fn bare_model(cells: &str) -> String {
    format!(
        "<mxGraphModel dx=\"0\" dy=\"0\" grid=\"1\" gridSize=\"10\" page=\"1\" pageScale=\"1\" pageWidth=\"850\" pageHeight=\"1100\"><root>{ROOT_CELLS}{cells}</root></mxGraphModel>"
    )
}

/// A page named `name` that holds its model as an element (the plain form), the model of `cells` (see [`bare_model`]).
pub fn plain_page(name: &str, cells: &str) -> String {
    format!(
        "<diagram id=\"{id}\" name=\"{n}\">{model}</diagram>",
        id = escape_attr(&format!("id-{name}")),
        n = escape_attr(name),
        model = bare_model(cells)
    )
}

/// A page named `name` that holds its model as compressed text (the compressed form), the model of `cells` (see [`bare_model`]).
pub fn compressed_page(name: &str, cells: &str) -> String {
    format!(
        "<diagram id=\"{id}\" name=\"{n}\">{text}</diagram>",
        id = escape_attr(&format!("id-{name}")),
        n = escape_attr(name),
        text = encode(&bare_model(cells))
    )
}

/// A file of `pages` (each a `<diagram>` element, as [`plain_page`] and [`compressed_page`] make them), with the XML declaration of a file draw.io's editor saves.
pub fn mxfile(pages: &[String]) -> String {
    format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<mxfile host=\"app.diagrams.net\" version=\"24.0.0\">{}</mxfile>", pages.concat()) // brand-ok: the host a diagram file names, as the files say it
}

/// `n` copies of `byte` as raw DEFLATE, at level 9, which makes the one-bit codes a run of one byte allows: about a thousand to one, so that a hundred megabytes is about a
/// hundred kilobytes. It is written a megabyte at a time, so the test holds the compressed stream and never what it inflates to.
pub fn bomb(byte: u8, n: u64) -> Vec<u8> {
    let block = vec![byte; 1 << 20];
    let mut enc = DeflateEncoder::new(Vec::new(), Compression::new(9));
    let mut left = n;
    while left > 0 {
        let take = usize::try_from(left.min(block.len() as u64)).unwrap();
        enc.write_all(&block[..take]).unwrap();
        left -= take as u64;
    }
    enc.finish().unwrap()
}

/// The units `i` of a drawing of [`COUNTED_KINDS`]' `kind`: the cells it adds to a page (a page of one box for `pages`).
fn counted_unit(kind: &str, i: usize) -> String {
    let geometry = format!("<mxGeometry x=\"{}\" y=\"{}\" width=\"80\" height=\"40\" as=\"geometry\"/>", i % 100 * 90, i / 100 * 50);
    let vertex_of = |id: String, value: &str, style: &str, parent: &str| {
        format!("<mxCell id=\"{id}\" value=\"{value}\" style=\"{style}\" vertex=\"1\" parent=\"{parent}\">{geometry}</mxCell>")
    };
    let vertex = |value: &str, style: &str| vertex_of(format!("v{i}"), value, style, "1");
    let wrapped = |more: String| format!("<object id=\"v{i}\" label=\"x\" {more}><mxCell vertex=\"1\" parent=\"1\">{geometry}</mxCell></object>");
    let stencil = |body: String| {
        let xml = format!("<shape w=\"10\" h=\"10\"><foreground><path><move x=\"0\" y=\"0\"/>{body}</path><stroke/></foreground></shape>");
        vertex("", &format!("shape=stencil({});", encode(&xml)))
    };
    let ends = format!("<mxPoint x=\"{i}\" y=\"20\" as=\"sourcePoint\"/><mxPoint x=\"200\" y=\"{i}\" as=\"targetPoint\"/>");
    let edge = |id: String, value: &str, more: &str, geo: &str| {
        format!(
            "<mxCell id=\"{id}\" value=\"{value}\" {more} edge=\"1\" parent=\"1\"><mxGeometry relative=\"1\" as=\"geometry\">{geo}</mxGeometry></mxCell>"
        )
    };
    match kind {
        "rect" | "pages" => vertex("", "fillColor=#DAE8FC;"),
        "label" => vertex(&format!("Shape {i}"), ""),
        "html" => vertex(
            &format!(
                "&lt;b&gt;a {i}&lt;/b&gt;&lt;i&gt;b&lt;/i&gt;&lt;u&gt;c&lt;/u&gt;&lt;br&gt;&lt;font color=&quot;#ff0000&quot;&gt;d&lt;/font&gt;"
            ),
            "html=1;",
        ),
        "data" => wrapped(format!("owner=\"o{i}\" cost=\"{i}\" tooltip=\"tip {i}\"")),
        "long" => wrapped(format!("note=\"{i}{}\"", "n".repeat(1_000))),
        "curves" => stencil((0..20).map(|k| format!("<curve x1=\"{k}\" y1=\"2\" x2=\"3\" y2=\"{}\" x3=\"5\" y3=\"6\"/>", i % 10)).collect()),
        "lines" => stencil((0..20).map(|k| format!("<line x=\"{}\" y=\"{}\"/>", k % 10, i % 10)).collect()),
        "edge" => edge(format!("v{i}"), "e", "", &ends),
        "group" => format!(
            "{}<mxCell id=\"m{i}\" vertex=\"1\" parent=\"v{i}\"><mxGeometry x=\"1\" y=\"1\" width=\"8\" height=\"4\" as=\"geometry\"/></mxCell>",
            vertex("", "group;")
        ),
        "picture" => vertex("", "shape=image;image=data:image/png,iVBORw0KGgo=;"),
        "ellipse" => vertex("", "ellipse;"),
        "rounded" => vertex("", "rounded=1;shadow=1;dashed=1;gradientColor=#ff0000;fillColor=#00ff00;"),
        "link" => wrapped(format!("link=\"https://example.test/{i}\"")),
        "standin" => vertex("", "shape=mxgraph.nothing.known;resIcon=mxgraph.nothing.icon;"),
        "layers" => format!("<mxCell id=\"l{i}\" value=\"Layer {i}\" parent=\"0\"/>{}", vertex_of(format!("v{i}"), "", "", &format!("l{i}"))),
        "edgelabel" => format!(
            "{}<mxCell id=\"t{i}\" value=\"l{i}\" style=\"edgeLabel;\" vertex=\"1\" connectable=\"0\" parent=\"v{i}\"><mxGeometry x=\"0.5\" relative=\"1\" as=\"geometry\"/></mxCell>",
            edge(format!("v{i}"), "", "", &ends)
        ),
        "styled" => vertex(
            &format!("styled {i}"),
            "fontSize=18;fontColor=#336699;fontStyle=7;fontFamily=Courier;align=left;verticalAlign=top;spacing=6;textOpacity=50;labelBackgroundColor=#eeeeee;",
        ),
        "glued" => format!(
            "{}{}{}",
            vertex_of(format!("a{i}"), "", "", "1"),
            vertex_of(format!("b{i}"), "", "", "1"),
            edge(format!("v{i}"), "", &format!("source=\"a{i}\" target=\"b{i}\""), "")
        ),
        "member" => format!(
            "{}<mxCell id=\"m{i}\" value=\"m{i}\" style=\"ellipse;\" vertex=\"1\" parent=\"v{i}\"><mxGeometry x=\"1\" y=\"1\" width=\"8\" height=\"4\" as=\"geometry\"/></mxCell>",
            vertex(&format!("g{i}"), "swimlane;")
        ),
        // A connector and a second one that floats on it: the first is given a connection point.
        "onto" => format!("{}{}", edge(format!("v{i}"), "", "", &ends), edge(format!("w{i}"), "", &format!("target=\"v{i}\""), &ends)),
        other => panic!("no kind {other}"),
    }
}

/// A file of `n` units of `kind` ([`COUNTED_KINDS`]): the cells of one page, or for `pages` the pages.
pub fn counted_file(kind: &str, n: usize) -> String {
    if kind == "pages" {
        let pages: Vec<String> = (0..n).map(|i| plain_page(&format!("p{i}"), &counted_unit(kind, i))).collect();
        return mxfile(&pages);
    }
    let cells: String = (0..n).map(|i| counted_unit(kind, i)).collect();
    mxfile(&[plain_page("P", &cells)])
}
