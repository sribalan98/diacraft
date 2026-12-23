//! `labelBorderColor`, the border round a label, on a shape and on a connector's own label (M-LOST).

use crate::model::mapping_vectors::shapes_model::{S, read_cells, top, vtx, warning};

#[test]
fn the_border_round_a_label_is_drawn_or_counted() {
    let shape = vtx("s", "1", "labelBorderColor=#ff0000;", 40.0, 40.0, 100.0, 60.0).replace("value=\"\"", "value=\"Boxed\"");
    let connector = "<mxCell id=\"e\" value=\"Boxed\" style=\"labelBorderColor=#ff0000;\" edge=\"1\" parent=\"1\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"40\" y=\"200\" as=\"sourcePoint\"/><mxPoint x=\"240\" y=\"200\" as=\"targetPoint\"/></mxGeometry></mxCell>";
    for cells in [shape.as_str(), connector] {
        let read = read_cells(cells);
        let drawn = top(&read).iter().any(|shape| S(shape).t("LineColor").as_deref() == Some("#FF0000"));
        assert!(drawn || !read.report.warnings.is_empty(), "the border is gone and nothing says so: {cells}");
    }
}

#[test]
fn the_border_round_a_label_is_named_and_kept_for_a_save_and_none_is_not_kept() {
    let shape = |id: &str, colour: &str| {
        vtx(id, "1", &format!("labelBorderColor={colour};"), 40.0, 40.0, 100.0, 60.0).replace("value=\"\"", "value=\"Boxed\"")
    };
    let connector = "<mxCell id=\"e\" value=\"Boxed\" style=\"labelBorderColor=#ff0000;\" edge=\"1\" parent=\"1\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"40\" y=\"200\" as=\"sourcePoint\"/><mxPoint x=\"240\" y=\"200\" as=\"targetPoint\"/></mxGeometry></mxCell>";
    for (cells, colour) in [(shape("s", "#ff0000"), "#FF0000"), (shape("s", "default"), "#000000"), (connector.to_owned(), "#FF0000")] {
        let read = read_cells(&cells);
        assert_eq!(warning(&read, "drawio_style_keys_ignored").1, ["labelBorderColor 1"], "{cells}");
        assert_eq!(S(&top(&read)[0]).user().get("drawio_label_border").map(String::as_str), Some(colour), "{cells}");
    }
    let read = read_cells(&shape("s", "none"));
    assert_eq!(warning(&read, "drawio_style_keys_ignored"), (0, Vec::new()));
    assert_eq!(S(&top(&read)[0]).user().get("drawio_label_border"), None);
}
