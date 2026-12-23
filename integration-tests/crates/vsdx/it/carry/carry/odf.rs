//! The parts of the ODF model the carry tests build.

use super::*;

pub(super) fn document(doc: &mut Document) {
    let slot = doc.ext.make_mut();
    slot.odf.mimetype = Some(Arc::from("application/vnd.oasis.opendocument.graphics"));
    slot.odf.roots = vec![(Arc::from("content.xml"), RawAttrs::from_pairs([("office:version", "1.3")]))];
    slot.odf.layers = vec![Arc::new(raw("draw:layer", &[("draw:name", "layout")]))];
    slot.odf.definitions = vec![Definition {
        family: DefFamily::FillImage,
        name: Arc::from("img"),
        element: Arc::new(raw("draw:fill-image", &[("draw:name", "img")])),
        bytes: Some(Arc::from(&b"fill image bytes"[..])),
    }];
    slot.native = kept(&[("later", "1")]);
}

pub(super) fn parts(doc: &mut Document) {
    doc.parts.push(part(Format::Odf, "Object 1/content.xml", "text/xml", PartRole::ObjectFile, b"<office:document-content/>"));
    doc.parts.push(part(Format::Odf, "Object 1/", "", PartRole::ObjectFile, b""));
    doc.parts.push(part(Format::Odf, "Basic/Standard/script-lb.xml", "text/xml", PartRole::MacroProject, b"<ooo:library/>"));
    doc.parts.push(part(Format::Odf, "Pictures/p.png", "image/png", PartRole::Other, &[0x89, b'P', b'N', b'G', 1, 2, 3]));
}

pub(super) fn property(doc: &mut Document) {
    Arc::make_mut(&mut doc.props).custom.push(CustomProp {
        format: Format::Odf,
        name: Arc::from("Field"),
        value_type: Arc::from("string"),
        value: Arc::from("v"),
        raw: RawAttrs::new(),
    });
}

pub(super) fn font(doc: &mut Document) {
    let fonts = Arc::make_mut(&mut doc.fonts);
    fonts.get_mut(1).unwrap().ext.make_mut().odf = kept(&[("svg:font-family", "Noto Sans")]);
}

pub(super) fn page(doc: &mut Document) {
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    page.ext.make_mut().odf = OdfPage { master_page: Some(Arc::from("Default")), layout: Some(Arc::from("PM1")), ..OdfPage::default() };
}

pub(super) fn master(doc: &mut Document) {
    Arc::make_mut(doc.masters.get_mut(0).unwrap()).ext.make_mut().native = kept(&[("later-master", "1")]);
}

pub(super) fn style(doc: &mut Document) {
    Arc::make_mut(doc.styles.iter().position(|s| s.name.as_deref() == Some("Fancy")).and_then(|i| doc.styles.get_mut(i)).unwrap())
        .ext
        .make_mut()
        .odf = OdfStyle { name: Some(Arc::from("Fancy")), family: Some(Arc::from("common:graphic")), ..OdfStyle::default() };
}

pub(super) fn first_shape(doc: &mut Document) {
    shape_mut(doc, 0, 1).ext.make_mut().odf = OdfShape {
        style_name: Some(Arc::from("gr1")),
        held: vec![Held {
            group: HeldGroup::Fill,
            stamp: Some(Stamp(0x1234)),
            attrs: RawAttrs::from_pairs([("draw:fill", "hatch")]),
            kept: Passthrough::new(),
        }],
        units: RawAttrs::from_pairs([("svg:width", "2cm")]),
        ..OdfShape::default()
    };
}

pub(super) fn glued_shape(doc: &mut Document) {
    let two = shape_mut(doc, 0, 2);
    two.ext.make_mut().odf.style_name = Some(Arc::from("gr2"));
    two.ext.make_mut().native = kept(&[("later-shape", "x")]);
    let sheet = Arc::make_mut(&mut two.sheet);
    let section = Arc::make_mut(sheet.sections.iter_mut().find(|s| s.name.as_str() == "Connection").unwrap());
    let row = Arc::make_mut(section.rows.get_mut(0).unwrap());
    row.ext.make_mut().odf = OdfRow {
        held: Some(Held {
            group: HeldGroup::Glue,
            stamp: None,
            attrs: RawAttrs::from_pairs([("draw:escape-direction", "horizontal")]),
            kept: Passthrough::new(),
        }),
        ..OdfRow::default()
    };
    two.text = Some(Arc::new(Text {
        parts: vec![
            TextPart::Chars(Arc::from("ab")),
            TextPart::OdfRaw(Box::new(RawNode::Element(raw("text:bookmark", &[("text:name", "b")])))),
            TextPart::Chars(Arc::from("cd")),
        ],
        ext: {
            let mut ext = diacraft_doc::Ext::default();
            ext.make_mut().odf = OdfText { kept: kept(&[("text:style-name", "P1")]), ..OdfText::default() };
            ext
        },
    }));
}

pub(super) fn group_child(doc: &mut Document) {
    let group = shape_mut(doc, 0, 3);
    let child = Arc::make_mut(group.children.get_mut(0).unwrap());
    child.ext.make_mut().odf.style_name = Some(Arc::from("gr9"));
}
