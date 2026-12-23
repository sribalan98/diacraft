//! A label cell with `visible="0"` on a connector.

use crate::model::mapping_vectors::shapes_model::{S, read_cells, top};

#[test]
fn a_hidden_label_cell_is_no_shown_text_of_its_connector() {
    let read = read_cells(concat!(
        "<mxCell id=\"e\" style=\"\" edge=\"1\" parent=\"1\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"100\" y=\"100\" as=\"sourcePoint\"/><mxPoint x=\"500\" y=\"100\" as=\"targetPoint\"/></mxGeometry></mxCell>",
        "<mxCell id=\"l\" value=\"Hidden\" style=\"edgeLabel;\" vertex=\"1\" visible=\"0\" connectable=\"0\" parent=\"e\"><mxGeometry relative=\"1\" as=\"geometry\"/></mxCell>"
    ));
    for shape in top(&read).iter().filter(|shape| shape.text.is_some()) {
        assert_eq!(S(shape).o("HideText"), Some(1.0), "shape {} shows the text of a hidden label", shape.id);
    }
}
