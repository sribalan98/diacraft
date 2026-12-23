//! The data of the wrapper round a label cell that becomes the text of its connector.

use crate::model::mapping_vectors::shapes_model::{S, read_cells, top};

#[test]
fn the_wrapper_of_the_label_a_connector_takes_as_its_text_is_kept() {
    let read = read_cells(concat!(
        "<mxCell id=\"e\" style=\"\" edge=\"1\" parent=\"1\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"100\" y=\"100\" as=\"sourcePoint\"/><mxPoint x=\"500\" y=\"100\" as=\"targetPoint\"/></mxGeometry></mxCell>",
        "<UserObject label=\"Priced\" cost=\"12\" tooltip=\"a tip\" link=\"https://example.com/\" id=\"l\"><mxCell style=\"edgeLabel;\" vertex=\"1\" connectable=\"0\" parent=\"e\"><mxGeometry relative=\"1\" as=\"geometry\"/></mxCell></UserObject>"
    ));
    let shapes = top(&read);
    let rows = |section: &str| -> usize {
        shapes.iter().flat_map(|shape| shape.sheet.sections.iter()).filter(|s| s.name.as_str() == section).map(|s| s.rows.len()).sum()
    };
    let tips: Vec<String> = shapes.iter().filter_map(|shape| S(shape).t("Comment")).collect();
    assert_eq!((rows("Property"), rows("Hyperlink"), tips), (1, 1, vec!["a tip".to_owned()]), "the property, the link and the tooltip of the label");
}
