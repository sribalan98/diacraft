use diacraft_doc::data_sets::{Column, NewDataSet};

use super::*;

/// The rectangle of the first page, with the cells and rows every class counts.
pub(super) fn base_rect() -> ShapeBuilder {
    ShapeBuilder::new(1)
        .kind(ShapeType::Shape)
        .named("Rect", "Rect")
        .data(1, "d1")
        .links(Some(1), Some(1), Some(1))
        .cell_u("PinX", "2", "IN")
        .cell_u("PinY", "2", "IN")
        .cell_u("Width", "2", "IN")
        .cell_u("Height", "1", "IN")
        .formula("LocPinX", "Width*0.5", "1")
        .cell("FillForegnd", "#ff0000")
        .cell("LineColor", "#00ff00")
        .cell("BeginArrow", "3")
        .cell("FillGradientEnabled", "1")
        .cell("Mystery", "7")
        .row_formula("Geometry", Some(0), RowKey::Ix(1), "X", "Width*0", "0")
        .row_formula("Geometry", Some(0), RowKey::Ix(2), "X", "Width*1", "2")
        .row_cell("Geometry", Some(0), RowKey::Ix(2), "Y", "0")
        .row_cell("Character", None, RowKey::Ix(0), "Size", "0.2")
        .row_cell("Paragraph", None, RowKey::Ix(0), "HorzAlign", "1")
        .row_cell("Hyperlink", None, RowKey::name("Link1"), "Address", "http://example.org/")
        .row_cell("User", None, RowKey::name("Owner"), "Value", "Ann")
        .row_cell("Property", None, RowKey::name("Cost"), "Value", "12")
        .row_cell("Connection", None, RowKey::Ix(0), "X", "2")
        .row_cell("Field", None, RowKey::Ix(0), "Value", "12")
        .row_cell("FillGradient", None, RowKey::Ix(0), "GradientStopColor", "#ffffff")
        .text_parts(vec![
            TextPart::Chars(Arc::from("Hello ")),
            TextPart::Fld { ix: 0, text: Arc::from("12") },
            TextPart::Chars(Arc::from(" world\nsecond")),
        ])
}

/// The group of the first page and its child.
pub(super) fn base_group() -> ShapeBuilder {
    ShapeBuilder::new(2)
        .kind(ShapeType::Group)
        .cell_u("PinX", "6", "IN")
        .child(ShapeBuilder::new(3).kind(ShapeType::Shape).cell_u("PinX", "1", "IN").text("inner"))
}

/// The style sheet of the drawing.
pub(super) fn base_style() -> StyleBuilder {
    StyleBuilder::new()
        .name("Box")
        .cell("EnableLineProps", "1")
        .cell("EnableFillProps", "1")
        .cell("EnableTextProps", "1")
        .cell("FillForegnd", "#ff0000")
        .row_cell("Character", None, RowKey::Ix(0), "Size", "0.17")
}

/// The connection from the rectangle to the shape on the master.
pub(super) fn add_base_connection(doc: &mut Document) {
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    page.connects.push(Connect {
        from_sheet: 1,
        from_cell: Some(Arc::from("BeginX")),
        to_sheet: 6,
        to_cell: Some(Arc::from("PinX")),
        ..Connect::default()
    });
}

/// The document's own data: faces, title, properties, parts and OpenDocument definitions and layers.
pub(super) fn add_base_document_data(doc: &mut Document) {
    // Two faces with the attributes a VSDX file's faces hold, so that each says more than its name and is a font wherever it is lost.
    Arc::make_mut(&mut doc.fonts).extend([
        FaceName {
            name_u: Arc::from("Arial"),
            raw: RawAttrs::from_pairs([("UnicodeRanges", "1 2 3 4"), ("CharSets", "1 0")]),
            ext: Default::default(),
        },
        FaceName {
            name_u: Arc::from("Noto Sans"),
            raw: RawAttrs::from_pairs([("UnicodeRanges", "5 6 7 8"), ("CharSets", "1 0")]),
            ext: Default::default(),
        },
    ]);
    doc.title = Arc::from("A title");
    {
        let props = Arc::make_mut(&mut doc.props);
        props.creator = Some(Arc::from("Ann"));
        props.custom.push(CustomProp {
            format: Format::Vsdx,
            name: Arc::from("k"),
            value_type: Arc::from("lpwstr"),
            value: Arc::from("v"),
            raw: RawAttrs::new(),
        });
    }
    doc.parts.push(part("/visio/vbaProject.bin", PartRole::MacroProject, b"macro bytes"));
    doc.parts.push(part("/visio/embeddings/o1.bin", PartRole::Embedding, b"object bytes"));
    doc.parts.push(part("/customXml/item1.xml", PartRole::CustomXml, b"<x/>"));
    {
        let odf = &mut doc.ext.make_mut().odf;
        for (family, name) in [(DefFamily::Marker, "m1"), (DefFamily::Gradient, "g1"), (DefFamily::Hatch, "h1")] {
            odf.definitions.push(Definition { family, name: Arc::from(name), element: element("draw:x", &[("draw:name", name)]), bytes: None });
        }
        odf.layers.push(element("draw:layer", &[("draw:name", "layout")]));
        odf.layers.push(element("draw:layer", &[("draw:name", "controls")]));
    }
}

/// Adds a data set of one column and one row to `doc`.
pub(super) fn add_base_data_set(doc: &mut Document) {
    let columns = vec![Column::new("Item", "Item")];
    let set = NewDataSet { name: "Items".to_owned(), columns, rows: vec![vec![Some("A-1".into())]], ..NewDataSet::default() };
    Arc::make_mut(&mut doc.data_sets).add(set).unwrap();
}
