//! What a new shape holds that this save does not write, and the attributes a new element writes itself. A kept attribute is named as the reader keeps it, under the usual
//! prefix of its namespace (`read/values/names.rs`); a kept child element is named as the file named it, and is told by its namespace and local name.

use std::borrow::Cow;

use diacraft_doc::{Document, RawAttrs, RawElement, RawNode};

use super::{Kind, beside_text, local_of};
use crate::write::markup::kept;

/// Which of a group's kept children are its title and its description: **the first plain `svg:title` and `svg:desc`**, which the reader made rows of the shape
/// (`read/elements/alt.rs`) and which [`super::Editor::put_alt_text`] writes from the rows. Any other one is markup this writer has no place for. The rule is the reader's
/// (`title_text` and `find` there): change both together.
#[derive(Default)]
pub(super) struct AltRows {
    title: bool,
    description: bool,
}

impl AltRows {
    /// Whether `el`, in the namespace `uri`, is one of the two: asked for every child, in order.
    pub(super) fn takes(&mut self, el: &RawElement, uri: Option<&str>) -> bool {
        let slot = match local_of(&el.name) {
            "title" => &mut self.title,
            "desc" => &mut self.description,
            _ => return false,
        };
        // Plain: no attribute but a declaration, and character data and nothing else, at least one character of it.
        let plain = uri == Some(crate::ns::SVG)
            && el.attrs.iter().all(|(name, _)| kept::declared_by(name).is_some() || name == "xmlns")
            && el.children.iter().all(|node| matches!(node, RawNode::Text(_)))
            && el.children.iter().any(|node| matches!(node, RawNode::Text(t) if !t.is_empty()));
        plain && !std::mem::replace(slot, true)
    }
}

/// `name` as the lists here spell it: under `draw`, `svg`, `text` or `xml` when `uri` is that namespace, whatever prefix the file bound it to; else as it is.
pub(super) fn usual_name<'a>(name: &'a str, uri: Option<&str>) -> Cow<'a, str> {
    let usual = match uri {
        Some(crate::ns::DRAW) => "draw",
        Some(crate::ns::SVG) => "svg",
        Some(crate::ns::TEXT) => "text",
        Some(kept::XML_URI) => "xml",
        _ => return Cow::Borrowed(name),
    };
    match name.split_once(':') {
        Some((prefix, _)) if prefix != usual => Cow::Owned(format!("{usual}:{}", local_of(name))),
        _ => Cow::Borrowed(name),
    }
}

/// The namespace the prefix of the kept name `name` stood for where it was read: `own`, the declarations kept beside it (or on its element), else what the root of
/// `content.xml` binds. `None` for a name with no prefix or a prefix nothing binds.
fn read_uri<'d>(doc: &'d Document, own: &'d RawAttrs, name: &str) -> Option<&'d str> {
    let (prefix, _) = name.split_once(':')?;
    if prefix == "xml" {
        return Some(kept::XML_URI);
    }
    let declaration = format!("xmlns:{prefix}");
    own.get(&declaration).or_else(|| {
        let (_, root) = doc.ext.get()?.odf.roots.iter().find(|(part, _)| &**part == "content.xml")?;
        root.get(&declaration)
    })
}

/// The attributes of the file's own, by the name the reader keeps them under, that a new element of this kind has no place for **and does not
/// miss**: the ones this writer writes itself (so the shape has them, as its own) and the ids it never copies (an id names one element; a copy has
/// the id of the shape it was copied from, and the writer gives a new shape one only when a connector names it).
pub(super) fn written_attributes(kind: Kind) -> &'static [&'static str] {
    const CUSTOM: &[&str] =
        &["draw:style-name", "draw:text-style-name", "draw:layer", "draw:name", "xml:id", "draw:id", "svg:width", "svg:height", "svg:x", "svg:y"];
    const LINE: &[&str] =
        &["draw:style-name", "draw:text-style-name", "draw:layer", "draw:name", "xml:id", "draw:id", "svg:x1", "svg:y1", "svg:x2", "svg:y2"];
    const CONNECTOR: &[&str] = &[
        "draw:style-name",
        "draw:text-style-name",
        "draw:layer",
        "draw:name",
        "xml:id",
        "draw:id",
        "draw:type",
        "draw:start-shape",
        "draw:start-glue-point",
        "draw:end-shape",
        "draw:end-glue-point",
        "svg:x1",
        "svg:y1",
        "svg:x2",
        "svg:y2",
        "svg:d",
        "svg:viewBox",
        // Of the route, written back with it (`AsRead::route`), and taken out with it when DiaCraft routes the connector anew.
        "draw:line-skew",
    ];
    const GROUP: &[&str] = &["draw:name", "xml:id", "draw:id", "draw:z-index"];
    const POLY: &[&str] = &[
        "draw:style-name",
        "draw:text-style-name",
        "draw:layer",
        "draw:name",
        "xml:id",
        "draw:id",
        "svg:x",
        "svg:y",
        "svg:width",
        "svg:height",
        "svg:viewBox",
        "draw:points",
        "svg:d",
    ];
    // A callout and a scene have the corner and the size of a custom shape, a dimension line the ends of a line: the one list holds both.
    const OBJECT: &[&str] = &[
        "draw:style-name",
        "draw:text-style-name",
        "draw:layer",
        "draw:name",
        "xml:id",
        "draw:id",
        "svg:width",
        "svg:height",
        "svg:x",
        "svg:y",
        "svg:x1",
        "svg:y1",
        "svg:x2",
        "svg:y2",
    ];
    match kind {
        Kind::Poly => POLY,
        Kind::Object => OBJECT,
        Kind::Custom | Kind::Picture | Kind::Plain => CUSTOM,
        Kind::Line => LINE,
        Kind::Connector => CONNECTOR,
        Kind::Group => GROUP,
    }
}

/// Whether a node of a shape's kept children is something this writer writes in another form: the geometry element of a custom shape, which it
/// writes again from the shape's `Geometry` section.
fn written_element(doc: &Document, kind: Kind, node: &RawNode) -> bool {
    matches!((kind, node), (Kind::Custom, RawNode::Element(e)) if usual_name(&e.name, read_uri(doc, &e.attrs, &e.name)) == "draw:enhanced-geometry")
}

/// What a new shape holds that this save does not write, as a note, or `None` when it holds nothing of the kind: `links` of the attributes and nodes are of the hyperlinks round it.
/// `model_left` is, on the model path, what [`Editor::kept_markup`] left out of the markup the shape kept of its file (attributes, and elements and other nodes), which is all of it that
/// is not written there.
pub(super) fn unwritten(
    page: usize,
    shape: &diacraft_doc::Shape,
    doc: &Document,
    (kind, links): (Kind, (usize, usize)),
    model_left: Option<(usize, usize)>,
) -> Option<crate::SaveNote> {
    let written = written_attributes(kind);
    // (A declaration the shape kept beside an attribute is no attribute of its own.)
    let missing = |raw: &RawAttrs| raw.iter().filter(|(name, _)| !written.contains(name) && kept::declared_by(name).is_none()).count();
    let nodes = |kept: &diacraft_doc::Passthrough| {
        let mut rows = AltRows::default();
        kept.iter()
            .filter(|p| match &p.node {
                RawNode::Text(t) => !t.trim().is_empty(),
                RawNode::Element(e) if kind == Kind::Group && rows.takes(e, read_uri(doc, &e.attrs, &e.name)) => false,
                node => !written_element(doc, kind, node),
            })
            .count()
    };
    // What the shape keeps of an `.odg` it was copied from (its `odf` slot) is as unwritten as what a VSDX shape keeps in `raw` and `passthrough`.
    // (The model path writes back what the shape keeps of the file it was read from, and counts what it left out: `Editor::kept_markup`.)
    let (attributes, elements) = match model_left {
        Some(left) => left,
        None => {
            let kept = [shape.ext.get().map(|d| &d.odf.kept), beside_text::kept_of(shape)];
            kept.into_iter().flatten().fold((0, 0), |(attrs, elements), k| (attrs + missing(&k.raw), elements + nodes(&k.kept)))
        }
    };
    // What the VSDX file held of the shape that no ODF markup says (its attributes and elements, `Data1` to `Data3`, its foreign data) rides in the shape's own style, and is no
    // part of what the file leaves out: only what the shape keeps of an `.odg` it was copied from is.
    let (attributes, elements) = (attributes.saturating_add(links.0), elements.saturating_add(links.1));
    let (data, foreign) = (false, false);
    (attributes > 0 || elements > 0).then_some(crate::SaveNote::NewShapeUnwritten { page, shape: shape.id, attributes, elements, data, foreign })
}
