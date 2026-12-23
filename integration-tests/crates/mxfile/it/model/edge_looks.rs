//! A connector whose style names a shape other than draw.io's own `connector` (S-R10 and S-R13).

use crate::model::mapping_vectors::shapes_model::{S, read_cells, top, warning};

#[test]
fn a_connector_of_a_shape_with_no_outline_here_is_counted_by_the_name_of_its_shape() {
    for name in ["flexArrow", "link"] {
        let read = read_cells(&format!(
            "<mxCell id=\"e\" style=\"shape={name};fillColor=#ff0000;\" edge=\"1\" parent=\"1\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"100\" y=\"100\" as=\"sourcePoint\"/><mxPoint x=\"500\" y=\"100\" as=\"targetPoint\"/></mxGeometry></mxCell>"
        ));
        assert_eq!(warning(&read, "drawio_shape_approximated"), (1, vec![format!("{name} 1")]), "{name}");
    }
}

#[test]
fn a_connector_of_a_shape_with_no_outline_here_keeps_its_name_its_widths_and_its_colour() {
    let flex = "shape=flexArrow;endArrow=classic;fillColor=#ff0000;width=40;endWidth=30;startWidth=x;";
    for (style, rows) in [(flex, [Some("flexArrow"), Some("width=40;endWidth=30")]), ("shape=link;", [Some("link"), None])] {
        let read = read_cells(&format!(
            "<mxCell id=\"e\" style=\"{style}\" edge=\"1\" parent=\"1\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"100\" y=\"100\" as=\"sourcePoint\"/><mxPoint x=\"500\" y=\"100\" as=\"targetPoint\"/></mxGeometry></mxCell>"
        ));
        let connector = top(&read)[0].clone();
        let s = S(&connector);
        let user = s.user();
        assert_eq!([user.get("drawio_shape"), user.get("drawio_arrow_values")].map(|v| v.map(String::as_str)), rows, "{style}");
        assert_eq!(s.o("FillPattern"), Some(0.0), "{style}: nothing is filled");
        if style == flex {
            assert_eq!(s.t("FillForegnd").as_deref(), Some("#FF0000"), "{style}");
        } else {
            assert_eq!((s.o("BeginArrow").unwrap_or(0.0), s.o("EndArrow").unwrap_or(0.0)), (0.0, 0.0), "{style}: a link has no arrowheads");
        }
    }
}
