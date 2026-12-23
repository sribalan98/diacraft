use std::sync::Arc;

use diacraft_doc::{
    Document, Format, Kept, OdfShape, OdfStyle, Page, Part, PartRole, Passthrough, Placed, RawAttrs, RawElement, RawNode, Shape, ShapeList, Style,
    VsdxHeld, VsdxRest,
};

pub(super) fn document_with_every_wrapper() -> Document {
    let raw = |name: &str| Arc::new(RawElement { name: Arc::from(name), attrs: RawAttrs::new(), children: Vec::new() });
    let bag = || RawAttrs::from_pairs([("a", "1")]);
    let mut d = Document::empty();
    {
        let data = d.ext.make_mut();
        data.odf.settings = Some(raw("settings"));
        data.odf.layers = vec![raw("layer")];
        data.odf.meta = Passthrough::from_nodes(vec![Placed { after: 0, node: RawNode::Comment(Arc::from("c")) }]);
        data.vsdx = VsdxRest(vec![(Arc::from("k"), Kept::default())]);
    }
    d.vsdx = Some(Arc::new(VsdxHeld {
        rels: Vec::new(),
        content_types: Vec::new(),
        props_rest: vec![(Arc::from("k"), Kept::default())],
        windows: Some(raw("Windows")),
        shape_data_sets_unread: false,
    }));
    Arc::make_mut(&mut d.sheet).ext.make_mut().odf = Kept { raw: bag(), kept: Passthrough::new() };
    let mut style = Style::default();
    style.ext.make_mut().odf = OdfStyle { unmapped: bag(), units: bag(), ..OdfStyle::default() };
    d.styles.push(Arc::new(style));
    d.parts.push(Arc::new(Part {
        format: Format::Native,
        name: Arc::from("/x"),
        media_type: Arc::from("a/b"),
        role: PartRole::Thumbnail,
        manifest: bag(),
        rels: Arc::new(Vec::new()),
        bytes: Arc::from(&b"x"[..]),
    }));
    let mut page = Page::new(1, "P");
    {
        let odf = &mut page.ext.make_mut().odf;
        odf.drawing_page_style = Some(raw("style"));
        odf.units = bag();
        odf.master_page_attrs = bag();
        odf.layout_props = bag();
    }
    let mut shape = Shape::new(1);
    shape.ext.make_mut().odf = OdfShape { units: bag(), ..OdfShape::default() };
    page.shapes = ShapeList::from_vec(vec![Arc::new(shape)]);
    d.pages.push(Arc::new(page));
    d
}
