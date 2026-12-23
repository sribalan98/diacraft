use std::sync::Arc;

use diacraft_doc::{
    CellName, ContentTypeRow, CustomProp, DefFamily, Definition, DocProps, Format, KeptStyle, Page, Part, PartRole, Rel, Row, Section, Text, Value,
    VsdxHeld,
};

use super::*;

/// A megabyte: what each test of the slots adds to a place and expects the figures to grow by, at the least.
const BIG: u64 = 1 << 20;

fn shape_with(id: u32, cells: &[(&str, &str)], text: Option<&str>) -> Shape {
    let mut shape = Shape::new(id);
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, value) in cells {
        sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text(value)));
    }
    shape.text = text.map(|t| Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(t))], ..Default::default() }));
    shape
}

#[test]
fn the_figures_are_the_shapes_cells_and_bytes_of_text_the_document_holds() {
    let mut doc = Document::empty();
    let mut page = Page::new(0, "pg");
    let mut group = shape_with(1, &[("A", "12345")], Some("hello"));
    group.children.push(Arc::new(shape_with(2, &[("B", "xy"), ("C", "z")], None)));
    page.shapes.push(Arc::new(group));
    page.shapes.push(Arc::new(shape_with(3, &[], None)));
    doc.pages.push(Arc::new(page));
    let f = of(&doc);
    assert_eq!((f.shapes, f.cells), (3, 3), "a group's member and the shape after the group are counted");
    // 5 + 2 + 1 bytes of values, 1 + 1 + 1 of the cells' names, 5 of the text, and the page's name and universal name of 2 each.
    assert_eq!(f.text_bytes, 5 + 2 + 1 + 3 + 5 + 2 + 2);
    // Each shape, cell and text part is a step.
    assert_eq!(f.steps, 3 + 3 + 1);
}

#[test]
fn the_growth_of_a_cells_text_is_in_the_figures_and_nothing_else_moves() {
    let mut doc = Document::empty();
    let mut page = Page::new(0, "p");
    page.shapes.push(Arc::new(shape_with(1, &[("A", "1")], None)));
    doc.pages.push(Arc::new(page));
    let before = of(&doc);
    let Some(page) = doc.pages.get_mut(0) else { panic!("no page") };
    let Some(shape) = Arc::make_mut(page).shapes.get_mut(0) else { panic!("no shape") };
    let sheet = Arc::make_mut(&mut Arc::make_mut(shape).sheet);
    let Some(cell) = sheet.cells.get_mut("A") else { panic!("no cell") };
    cell.value = Some(Value::from_text(&"x".repeat(1_000)));
    let after = of(&doc);
    assert_eq!((after.shapes, after.cells), (before.shapes, before.cells));
    assert_eq!(after.text_bytes - before.text_bytes, 999);
}

#[test]
fn a_document_nested_past_the_walk_is_counted_as_past_every_cap() {
    let mut doc = Document::empty();
    let mut page = Page::new(0, "p");
    let mut inner = Shape::new(1);
    for id in 2..(MOST_DEPTH as u32 + 10) {
        let mut outer = Shape::new(id);
        outer.children.push(Arc::new(inner));
        inner = outer;
    }
    page.shapes.push(Arc::new(inner));
    doc.pages.push(Arc::new(page));
    assert_eq!(of(&doc), Figures::saturated());
}

/// A document with one page of one shape, and `grow` made of that shape.
fn grown(grow: impl FnOnce(&mut Shape)) -> Figures {
    let mut doc = Document::empty();
    let mut page = Page::new(0, "p");
    let mut shape = shape_with(1, &[("A", "1")], None);
    grow(&mut shape);
    page.shapes.push(Arc::new(shape));
    doc.pages.push(Arc::new(page));
    of(&doc)
}

/// What the walk did not see. Each place a model holds text, grown by a megabyte, is a megabyte more in the figures:
/// a row's name, its local name and type, a section's name, a cell's name, the attributes kept beside a shape's fields, the elements kept
/// whole (a deep one too), a shape's data and names, a picture (once for the shapes that show it).
#[test]
fn every_place_a_model_holds_text_is_counted_byte_for_byte() {
    let mb = "m".repeat(1 << 20);
    let base = grown(|_| {});
    let with = |f: &dyn Fn(&mut Shape, &str)| {
        let g = grown(|s| f(s, &mb));
        (g.text_bytes - base.text_bytes, g.media_bytes - base.media_bytes)
    };
    let big = 1u64 << 20;
    let row = |name: Option<&str>, local: Option<&str>, kind: Option<&str>, s: &mut Shape| {
        let mut section = Section::new("User", None);
        section.rows.push(Arc::new(Row {
            name: name.map(Arc::from),
            local_name: local.map(Arc::from),
            row_type: kind.map(Arc::from),
            ..Row::default()
        }));
        Arc::make_mut(&mut s.sheet).sections.push(Arc::new(section));
    };
    assert_eq!(with(&|s, t| row(Some(t), None, None, s)).0, big + "User".len() as u64, "a row's name");
    assert_eq!(with(&|s, t| row(None, Some(t), None, s)).0, big + 4);
    assert_eq!(with(&|s, t| row(None, None, Some(t), s)).0, big + 4);
    assert_eq!(with(&|s, t| Arc::make_mut(&mut s.sheet).sections.push(Arc::new(Section::new(t, None)))).0, big);
    assert_eq!(with(&|s, t| drop(Arc::make_mut(&mut s.sheet).cells.insert(CellName::new(t), Cell::new()))).0, big);
    assert_eq!(with(&|s, t| s.raw.push("k", t)).0, big + 1, "an attribute kept: its name and value");
    assert_eq!(with(&|s, t| s.name = Some(Arc::from(t))).0, big);
    assert_eq!(with(&|s, t| s.data2 = Some(Arc::from(t))).0, big);
    assert_eq!(with(&|s, t| s.passthrough.push(0, RawNode::Text(Arc::from(t)))).0, big);
    assert_eq!(with(&|s, t| s.passthrough.push(0, RawNode::Comment(Arc::from(t)))).0, big);
    // An element kept whole, with the text three levels down.
    let deep = |t: &str| {
        let leaf = RawNode::Text(Arc::from(t));
        let mid = RawNode::Element(diacraft_doc::RawElement { name: Arc::from("m"), attrs: RawAttrs::new(), children: vec![leaf] });
        RawNode::Element(diacraft_doc::RawElement { name: Arc::from("o"), attrs: RawAttrs::new(), children: vec![mid] })
    };
    assert_eq!(with(&|s, t| s.passthrough.push(0, deep(t))).0, big + 2, "the names of the elements and the text");
    // A picture's bytes, once for two shapes that show it.
    let picture =
        Arc::new(diacraft_doc::Media { part: Arc::from("p.png"), content_type: Arc::from("image/png"), bytes: Arc::from(vec![0u8; 1 << 20]) });
    let foreign = |s: &mut Shape| {
        s.foreign = Some(Arc::new(diacraft_doc::ForeignData { picture: Some(Arc::clone(&picture)), ..diacraft_doc::ForeignData::default() }));
    };
    let g = with(&|s, _| foreign(s));
    assert_eq!(g.1, big, "a picture's bytes");
    let mut doc = Document::empty();
    let mut page = Page::new(0, "p");
    for id in 1..=2 {
        let mut shape = Shape::new(id);
        foreign(&mut shape);
        page.shapes.push(Arc::new(shape));
    }
    doc.pages.push(Arc::new(page));
    assert_eq!(of(&doc).media_bytes, big, "a picture two shapes show is counted once");
}

/// The rest of a document: the names of styles, the connections of a page, the names and the shapes of masters; and a master nested past the walk
/// is past every cap too, as a page is (each of the figures, saturated, and no steps).
#[test]
fn styles_connections_and_masters_are_in_the_figures_and_a_master_nested_past_the_walk_saturates() {
    let mb = "m".repeat(1 << 20);
    let big = 1u64 << 20;
    let base = of(&Document::empty());
    let mut doc = Document::empty();
    doc.styles.push(Arc::new(diacraft_doc::Style { name: Some(Arc::from(mb.as_str())), ..diacraft_doc::Style::default() }));
    let f = of(&doc);
    assert_eq!((f.text_bytes - base.text_bytes, f.nodes - base.nodes), (big, 1), "a style's name");
    let mut doc = Document::empty();
    let mut page = Page::new(0, "p");
    let page_only = {
        let mut d = Document::empty();
        d.pages.push(Arc::new(page.clone()));
        of(&d)
    };
    page.connects =
        diacraft_doc::Connects::from_vec(vec![diacraft_doc::Connect { from_cell: Some(Arc::from(mb.as_str())), ..diacraft_doc::Connect::default() }]);
    doc.pages.push(Arc::new(page));
    let f = of(&doc);
    assert_eq!((f.text_bytes - page_only.text_bytes, f.nodes - page_only.nodes), (big, 1), "a connection of a page");
    let mut doc = Document::empty();
    let mut master = diacraft_doc::Master { name: Some(Arc::from(mb.as_str())), ..diacraft_doc::Master::default() };
    master.shapes.push(Arc::new(shape_with(1, &[("A", "1")], None)));
    doc.masters.push(Arc::new(master));
    let f = of(&doc);
    assert_eq!((f.shapes, f.cells, f.nodes - base.nodes), (1, 1, 1), "a master's shape, its cell and the master");
    assert!(f.text_bytes - base.text_bytes >= big, "a master's name");
    assert_ne!(f, Figures::saturated());
    // A master nested past the walk.
    let mut inner = Shape::new(1);
    for id in 2..(MOST_DEPTH as u32 + 10) {
        let mut outer = Shape::new(id);
        outer.children.push(Arc::new(inner));
        inner = outer;
    }
    let mut master = diacraft_doc::Master::default();
    master.shapes.push(Arc::new(inner));
    let mut doc = Document::empty();
    doc.masters.push(Arc::new(master));
    let most = u64::MAX / 4;
    let f = of(&doc);
    assert_eq!((f.shapes, f.cells, f.nodes, f.text_bytes, f.media_bytes, f.steps), (most, most, most, most, most, 0));
}

fn kept_with(t: &str) -> diacraft_doc::Kept {
    diacraft_doc::Kept {
        raw: RawAttrs::from_pairs([("k", t)]),
        kept: Passthrough::from_nodes(vec![Placed { after: 0, node: RawNode::Text(Arc::from("")) }]),
    }
}

fn node(t: &str) -> RawNode {
    RawNode::Comment(Arc::from(t))
}

fn element(t: &str) -> Arc<RawElement> {
    Arc::new(RawElement { name: Arc::from("e"), attrs: RawAttrs::new(), children: vec![RawNode::Text(Arc::from(t))] })
}

/// A held value with nothing in it.
fn plain_held() -> Held {
    Held { group: diacraft_doc::HeldGroup::Fill, stamp: None, attrs: RawAttrs::new(), kept: Passthrough::new() }
}

/// The text a megabyte more makes in the figures of a shape that `f` has changed, beside the plain shape's.
fn on_shape(f: &dyn Fn(&mut Shape, &str)) -> u64 {
    let mb = "m".repeat(BIG as usize);
    let (base, with) = (grown(|_| {}), grown(|s| f(s, &mb)));
    with.text_bytes - base.text_bytes
}

/// The same for a document `f` has changed.
fn on_doc(f: &dyn Fn(&mut Document, &str)) -> u64 {
    let mb = "m".repeat(BIG as usize);
    let mut doc = Document::empty();
    f(&mut doc, &mb);
    of(&doc).text_bytes - of(&Document::empty()).text_bytes
}

/// A model that holds 100 MB of kept text in its extension slots must not pass the gate of a save, which would then abort. **Every place a slot holds
/// text is counted byte for byte**, whichever side of the slot holds it (the `.odg`'s, the VSDX elements', a newer build's), on
/// every object that has one, and so is every kept part of a shape's text; and the parts of the package, the custom properties and the VSDX held data.
#[test]
fn every_extension_slot_of_a_shape_and_its_sheet_is_counted_byte_for_byte() {
    // A shape's slot: each side, the names it holds, its held values and its units.
    assert!(on_shape(&|s, t| s.ext.make_mut().odf.kept.raw.push("k", t)) >= BIG, "the shape's ODF attributes");
    assert!(on_shape(&|s, t| s.ext.make_mut().odf.kept.kept.push(0, node(t))) >= BIG, "the shape's ODF children");
    assert!(on_shape(&|s, t| s.ext.make_mut().odf.style_name = Some(Arc::from(t))) >= BIG, "the style name the shape named");
    assert!(on_shape(&|s, t| s.ext.make_mut().odf.units.push("k", t)) >= BIG, "the units");
    assert!(
        on_shape(&|s, t| s.ext.make_mut().odf.held.push(Held { attrs: RawAttrs::from_pairs([("a", t)]), ..plain_held() })) >= BIG,
        "a held value's attributes"
    );
    assert!(
        on_shape(&|s, t| s
            .ext
            .make_mut()
            .odf
            .held
            .push(Held { kept: Passthrough::from_nodes(vec![Placed { after: 0, node: node(t) }]), ..plain_held() }))
            >= BIG,
        "a held value's nodes"
    );
    assert!(on_shape(&|s, t| s.ext.make_mut().native = kept_with(t)) >= BIG, "a newer build's content");
    assert!(on_shape(&|s, t| s.ext.make_mut().vsdx.0.push((Arc::from("Rest"), kept_with(t)))) >= BIG, "the VSDX elements");
    // The cells' and the sheet's.
    assert!(on_shape(&|s, t| Arc::make_mut(&mut s.sheet).ext.make_mut().odf = kept_with(t)) >= BIG, "a sheet's slot");
    assert!(
        on_shape(&|s, t| {
            let mut section = Section::new("User", None);
            section.ext.make_mut().odf = kept_with(t);
            Arc::make_mut(&mut s.sheet).sections.push(Arc::new(section));
        }) >= BIG,
        "a section's slot"
    );
    assert!(
        on_shape(&|s, t| {
            let mut section = Section::new("User", None);
            let mut row = Row::default();
            row.ext.make_mut().odf.kept = kept_with(t);
            section.rows.push(Arc::new(row));
            Arc::make_mut(&mut s.sheet).sections.push(Arc::new(section));
        }) >= BIG,
        "a row's ODF data"
    );
    assert!(
        on_shape(&|s, t| {
            let mut section = Section::new("Connection", None);
            let mut row = Row::default();
            row.ext.make_mut().odf.held = Some(Held { attrs: RawAttrs::from_pairs([("a", t)]), ..plain_held() });
            section.rows.push(Arc::new(row));
            Arc::make_mut(&mut s.sheet).sections.push(Arc::new(section));
        }) >= BIG,
        "a glue point held on a row"
    );
    assert!(
        on_shape(&|s, t| {
            let mut cell = Cell::new();
            let mut extra = diacraft_doc::CellExtra::default();
            extra.ext.make_mut().odf = kept_with(t);
            cell.extra = Some(Arc::new(extra));
            Arc::make_mut(&mut s.sheet).cells.insert(CellName::new("Z"), cell);
        }) >= BIG,
        "a cell's slot"
    );
    assert!(
        on_shape(&|s, t| s.foreign = Some(Arc::new(diacraft_doc::ForeignData {
            ext: {
                let mut e = Ext::default();
                e.make_mut().odf = kept_with(t);
                e
            },
            ..Default::default()
        }))) >= BIG,
        "a picture's slot"
    );
}

/// The kept parts of a shape's text, of each kind, and the text's own slot, with the style each paragraph and each run named.
#[test]
fn every_kept_part_of_a_text_and_its_slot_is_counted_byte_for_byte() {
    use diacraft_doc::{OdfParagraph, OdfRun, OdfText, OdfTextStyle, Text};
    // The text: the parts of every kind a kept node is, and its slot.
    let text_of = |parts: Vec<TextPart>, ext: Ext<OdfText>| Some(Arc::new(Text { parts, ext }));
    assert!(on_shape(&|s, t| s.text = text_of(vec![TextPart::Raw(node(t))], Ext::default())) >= BIG, "a kept VSDX node of a text");
    assert!(on_shape(&|s, t| s.text = text_of(vec![TextPart::OdfRaw(Box::new(node(t)))], Ext::default())) >= BIG, "a kept ODF node of a text");
    assert!(
        on_shape(&|s, t| s.text = text_of(vec![TextPart::NativeRaw(Box::new(node(t)))], Ext::default())) >= BIG,
        "a newer build's node of a text"
    );
    assert!(
        on_shape(&|s, t| {
            let mut ext: Ext<OdfText> = Ext::default();
            ext.make_mut().odf.kept = kept_with(t);
            s.text = text_of(Vec::new(), ext);
        }) >= BIG,
        "the text's slot"
    );
    assert!(
        on_shape(&|s, t| {
            let style = OdfTextStyle { name: Some(Arc::from(t)), ..Default::default() };
            let mut ext: Ext<OdfText> = Ext::default();
            ext.make_mut().odf.paragraphs =
                vec![OdfParagraph { style: style.clone(), runs: vec![OdfRun { style, ..Default::default() }], ..Default::default() }];
            s.text = text_of(Vec::new(), ext);
        }) >= 2 * BIG,
        "the style each paragraph and each run named, each its own"
    );
}

/// The document's own ODF data, its parts, its custom properties and the VSDX data it holds.
#[test]
fn every_slot_and_part_of_the_document_is_counted_byte_for_byte() {
    let doc = sample_document();
    document_slots_are_counted();
    fill_image_media_bytes_of_a_document(doc);
    style_and_custom_property_slots_are_counted();
    part_slots_are_counted();
    held_vsdx_slots_are_counted();
    face_and_sheet_slots_are_counted();
}

/// The document's own ODF data, its definitions and its media.
fn sample_document() -> Document {
    let mb = "m".repeat(1 << 20);
    let mut doc = Document::empty();
    doc.ext.make_mut().odf.definitions.push(Definition {
        family: DefFamily::FillImage,
        name: Arc::from("n"),
        element: element(""),
        bytes: Some(Arc::from(mb.as_bytes())),
    });
    doc
}

/// The document, its pages, masters, styles, connections and faces, and its parts.
fn document_slots_are_counted() {
    assert!(on_doc(&|d, t| d.ext.make_mut().odf.kept = kept_with(t)) >= BIG, "the document's ODF data");
    assert!(on_doc(&|d, t| d.ext.make_mut().odf.mimetype = Some(Arc::from(t))) >= BIG, "the mimetype");
    assert!(
        on_doc(&|d, t| d.ext.make_mut().odf.roots.push((Arc::from("content.xml"), RawAttrs::from_pairs([("a", t)])))) >= BIG,
        "a root's attributes"
    );
    assert!(on_doc(&|d, t| d.ext.make_mut().odf.manifest_rows.push((Arc::from("x"), RawAttrs::from_pairs([("a", t)])))) >= BIG, "a manifest row");
    assert!(on_doc(&|d, t| d.ext.make_mut().odf.meta.push(0, node(t))) >= BIG, "meta.xml's fields");
    assert!(on_doc(&|d, t| d.ext.make_mut().odf.settings = Some(element(t))) >= BIG, "settings.xml");
    assert!(on_doc(&|d, t| d.ext.make_mut().odf.layers.push(element(t))) >= BIG, "a layer");
    assert!(
        on_doc(&|d, t| d.ext.make_mut().odf.definitions.push(Definition {
            family: DefFamily::Hatch,
            name: Arc::from("n"),
            element: element(t),
            bytes: None
        })) >= BIG,
        "a definition"
    );
    assert!(
        on_doc(&|d, t| d.ext.make_mut().odf.definitions.push(Definition {
            family: DefFamily::FillImage,
            name: Arc::from("n"),
            element: element(""),
            bytes: Some(Arc::from(t.as_bytes()))
        })) < 64,
        "a fill image's bytes are media, not text"
    );
}

fn fill_image_media_bytes_of_a_document(mut doc: Document) {
    assert_eq!(of(&doc).media_bytes, BIG, "and are counted as media");
    let mb = "m".repeat(1 << 20);
    let shared: Arc<[u8]> = Arc::from(mb.as_bytes());
    for name in ["a", "b"] {
        doc.ext.make_mut().odf.definitions.push(Definition {
            family: DefFamily::FillImage,
            name: Arc::from(name),
            element: element(""),
            bytes: Some(Arc::clone(&shared)),
        });
    }
    assert_eq!(of(&doc).media_bytes, 2 * BIG, "once for the bytes two definitions share");
}

fn style_and_custom_property_slots_are_counted() {
    assert!(
        on_doc(&|d, t| d.ext.make_mut().odf.styles.push(KeptStyle { family: Arc::from("f"), name: Arc::from("n"), element: element(t) })) >= BIG,
        "a style of another family"
    );
    assert!(
        on_doc(&|d, t| d.props = Arc::new(DocProps {
            custom: vec![CustomProp {
                format: Format::Odf,
                name: Arc::from("n"),
                value_type: Arc::from("string"),
                value: Arc::from(t),
                raw: RawAttrs::new()
            }],
            ..DocProps::default()
        })) >= BIG,
        "a custom property"
    );
}

fn part_slots_are_counted() {
    assert!(
        on_doc(&|d, t| d.parts.push(Arc::new(Part {
            format: Format::Odf,
            name: Arc::from(t),
            media_type: Arc::from(""),
            role: PartRole::Other,
            manifest: RawAttrs::new(),
            rels: Arc::new(Vec::new()),
            bytes: Arc::from(Vec::new())
        }))) >= BIG,
        "a part's name"
    );
    assert!(
        on_doc(&|d, t| d.parts.push(Arc::new(Part {
            format: Format::Odf,
            name: Arc::from("p"),
            media_type: Arc::from(""),
            role: PartRole::Other,
            manifest: RawAttrs::from_pairs([("a", t)]),
            rels: Arc::new(Vec::new()),
            bytes: Arc::from(Vec::new())
        }))) >= BIG,
        "a part's manifest row"
    );
}

fn held_vsdx_slots_are_counted() {
    assert!(
        on_doc(&|d, t| d.vsdx = Some(Arc::new(VsdxHeld {
            rels: vec![Rel { source: Arc::from("/"), id: Arc::from("rId1"), kind: Arc::from("k"), target: Arc::from(t), external: false }],
            ..VsdxHeld::default()
        }))) >= BIG,
        "a held relationship"
    );
    assert!(
        on_doc(&|d, t| d.vsdx = Some(Arc::new(VsdxHeld {
            content_types: vec![ContentTypeRow::Override { part: Arc::from(t), content_type: Arc::from("x") }],
            ..VsdxHeld::default()
        }))) >= BIG,
        "a held content-type row"
    );
    assert!(on_doc(&|d, t| d.vsdx = Some(Arc::new(VsdxHeld { windows: Some(element(t)), ..VsdxHeld::default() }))) >= BIG, "the held windows part");
    assert!(
        on_doc(&|d, t| d.vsdx = Some(Arc::new(VsdxHeld { props_rest: vec![(Arc::from("p"), kept_with(t))], ..VsdxHeld::default() }))) >= BIG,
        "the rest of a properties part"
    );
}

fn face_and_sheet_slots_are_counted() {
    assert!(
        on_doc(&|d, t| Arc::make_mut(&mut d.fonts).push(diacraft_doc::FaceName {
            name_u: Arc::from("F"),
            raw: RawAttrs::new(),
            ext: {
                let mut e = Ext::default();
                e.make_mut().odf = kept_with(t);
                e
            }
        })) >= BIG,
        "a font face's slot"
    );
    assert!(
        on_doc(&|d, t| d.sheet = Arc::new({
            let mut sh = Sheet::default();
            sh.ext.make_mut().odf = kept_with(t);
            sh
        })) >= BIG,
        "the document sheet's slot"
    );
}

/// The pages', masters', styles' and connections' slots.
#[test]
fn every_slot_of_a_page_a_master_a_style_and_a_connection_is_counted_byte_for_byte() {
    use diacraft_doc::OdfPage;
    let page = |t: &str| {
        let mut p = Page::new(0, "p");
        p.ext.make_mut().odf = OdfPage { master_page: Some(Arc::from(t)), ..Default::default() };
        p
    };
    assert!(on_doc(&|d, t| d.pages.push(Arc::new(page(t)))) >= BIG, "a page's master page name");
    assert!(
        on_doc(&|d, t| {
            let mut p = Page::new(0, "p");
            p.ext.make_mut().odf.drawing_page_style = Some(element(t));
            d.pages.push(Arc::new(p));
        }) >= BIG,
        "a page's drawing-page style"
    );
    assert!(
        on_doc(&|d, t| {
            let mut p = Page::new(0, "p");
            p.ext.make_mut().odf.layout_props.push("k", t);
            d.pages.push(Arc::new(p));
        }) >= BIG,
        "a page's layout properties"
    );
    assert!(
        on_doc(&|d, t| {
            let mut m = diacraft_doc::Master::default();
            m.ext.make_mut().odf = kept_with(t);
            d.masters.push(Arc::new(m));
        }) >= BIG,
        "a master's slot"
    );
    assert!(
        on_doc(&|d, t| {
            let mut st = diacraft_doc::Style::default();
            st.ext.make_mut().odf.unmapped.push("k", t);
            d.styles.push(Arc::new(st));
        }) >= BIG,
        "a style's unmapped properties"
    );
    assert!(
        on_doc(&|d, t| {
            let mut p = Page::new(0, "p");
            let mut c = diacraft_doc::Connect::default();
            c.ext.make_mut().odf = kept_with(t);
            p.connects = diacraft_doc::Connects::from_vec(vec![c]);
            d.pages.push(Arc::new(p));
        }) >= BIG,
        "a connection's slot"
    );
}

/// A slot that holds nothing costs nothing.
#[test]
fn a_slot_that_holds_nothing_costs_the_walk_nothing() {
    // A slot that holds nothing costs nothing: an untidied empty one is no figure.
    let empty = grown(|s| {
        s.ext.make_mut();
    });
    assert_eq!(empty, grown(|_| {}), "a slot of defaults is a null pointer to the walk");
}

/// The structure of a model is counted too, and the walk of an element kept whole does not recurse: a chain of two thousand elements.
#[test]
fn rows_sections_attributes_and_kept_nodes_are_nodes_and_a_deep_chain_is_walked_without_recursion() {
    let base = grown(|_| {});
    let g = grown(|s| {
        let mut section = Section::new("User", None);
        for k in 0..3 {
            section.rows.push(Arc::new(Row { ix: Some(k), ..Row::default() }));
        }
        Arc::make_mut(&mut s.sheet).sections.push(Arc::new(section));
        s.raw.push("a", "b");
    });
    assert_eq!(g.nodes - base.nodes, 1 + 3 + 1, "a section, its rows, an attribute");
    let mut chain = RawNode::Text(Arc::from("x"));
    for _ in 0..2_000 {
        chain = RawNode::Element(diacraft_doc::RawElement { name: Arc::from("e"), attrs: RawAttrs::new(), children: vec![chain] });
    }
    let deep = grown(|s| s.passthrough.push(0, chain));
    assert_eq!(deep.nodes - base.nodes, 2_001);
    assert_eq!(deep.text_bytes - base.text_bytes, 2_000 + 1);
}

/// What the document sheet keeps of a file's markup, and the comments of the document, are bytes the model holds, and the figures count them.
#[test]
fn the_document_sheets_kept_markup_and_the_comments_are_counted() {
    let sheet = on_doc(&|d, t| {
        d.sheet = Arc::new({
            let mut sheet = Sheet::default();
            sheet.passthrough.push(0, node(t));
            sheet
        });
    });
    // A comment holds at most 64 KiB of text: sixteen of them.
    let comments = on_doc(&|d, t| {
        let text = |k: usize| Arc::from(&t[k << 16..(k + 1) << 16]);
        let comment = |k: usize| diacraft_doc::Comment {
            id: u32::try_from(k).unwrap(),
            parent: None,
            page: 0,
            shape: None,
            author: 0,
            text: text(k),
            date: Arc::from("2031-03-07T20:05:09Z"),
            edit_date: None,
            done: false,
            raw: RawAttrs::new(),
        };
        d.comments = diacraft_doc::Comments::from_parts(None, RawAttrs::new(), Vec::new(), (0..16).map(comment).collect()).unwrap();
    });
    assert!(sheet >= BIG && comments >= BIG, "the figures grew by {sheet} for the markup and by {comments} for the comments, of {BIG} bytes each");
}
