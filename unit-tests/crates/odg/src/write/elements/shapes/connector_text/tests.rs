use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Row, Value};

use crate::write::{WriteError, WriteOptions, Written, write_with};

/// A flat drawing of two rectangles and the connector between them, straight up the page.
const DRAWING: &str = concat!(
    r#"<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" "#,
    r#"xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" "#,
    r#"xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.graphics">"#,
    r#"<office:automatic-styles><style:page-layout style:name="L"><style:page-layout-properties fo:page-width="20cm" fo:page-height="20cm"/></style:page-layout></office:automatic-styles>"#,
    r#"<office:master-styles><style:master-page style:name="M" style:page-layout-name="L"/></office:master-styles><office:body><office:drawing>"#,
    r#"<draw:page draw:name="p" draw:master-page-name="M"><draw:rect draw:id="a" svg:x="1cm" svg:y="1cm" svg:width="2cm" svg:height="2cm"/>"#,
    r#"<draw:rect draw:id="b" svg:x="1cm" svg:y="8cm" svg:width="2cm" svg:height="2cm"/>"#,
    r#"<draw:connector draw:start-shape="a" draw:end-shape="b" svg:x1="2cm" svg:y1="3cm" svg:x2="2cm" svg:y2="8cm" svg:d="M 2000 3000 v 5000" svg:viewBox="0 0 1 5001"/>"#,
    r#"</draw:page></office:drawing></office:body></office:document>"#
);

/// The drawing with an arc as the connector's one row after its move.
fn with_an_arc() -> Document {
    let (mut doc, _) = crate::read::read(DRAWING.as_bytes(), &crate::Limits::default()).unwrap_or_else(|e| panic!("not read: {e}"));
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let connector = Arc::make_mut(page.shapes.get_mut(2).unwrap());
    let section = Arc::make_mut(Arc::make_mut(&mut connector.sheet).sections.iter_mut().find(|s| s.name.as_str() == "Geometry").unwrap());
    let last: &mut Row = Arc::make_mut(section.rows.iter_mut().last().unwrap());
    last.row_type = Some(Arc::from("ArcTo"));
    last.cells.insert(CellName::new("A"), Cell::constant(Value::from_text("0.25")));
    doc
}

/// **A cell of the arc that is not in the file made is a refused save**: the check reads the file again and misses the rows the connector carries, whether they are lost or the shape has no `ID`.
#[test]
fn a_connector_whose_own_rows_are_not_in_the_file_made_is_not_saved() {
    let doc = with_an_arc();
    let save = |lost: Option<&'static str>| -> Result<Written, WriteError> {
        crate::fault::arm_lost(lost);
        let saved = write_with(&doc, None, &WriteOptions::default());
        crate::fault::arm_lost(None);
        saved
    };
    let whole = save(None).unwrap_or_else(|e| panic!("not saved: {e}"));
    let (back, _) = crate::read::read(&whole.bytes, &crate::Limits::default()).unwrap_or_else(|e| panic!("not read: {e}"));
    let kinds: Vec<Option<Arc<str>>> = back
        .pages
        .get(0)
        .unwrap()
        .shapes
        .get(2)
        .unwrap()
        .sheet
        .sections
        .iter()
        .find(|s| s.name.as_str() == "Geometry")
        .unwrap()
        .rows
        .iter()
        .map(|r| r.row_type.clone())
        .collect();
    assert_eq!(kinds, [Some(Arc::from("MoveTo")), Some(Arc::from("ArcTo"))]);
    let words = save(Some("s-Geometry-0")).map(|_| ()).unwrap_err().to_string();
    assert!(words.contains("not read back as the model has it"), "{words}");
}
