//! A figure that sits on a connector: a child cell with a shape, a size and a fill of its own.

use std::sync::Arc;

use diacraft_doc::Shape;

use crate::model::mapping_vectors::shapes_model::{S, read_cells, top};

/// A figure `id` of 30 by 30 px on the connector `e`, at `x` along it, with `style` and the text `value`.
fn figure(id: &str, value: &str, style: &str, x: f64) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"{value}\" style=\"{style}\" vertex=\"1\" parent=\"e\"><mxGeometry x=\"{x}\" width=\"30\" height=\"30\" relative=\"1\" as=\"geometry\"><mxPoint x=\"-15\" y=\"-15\" as=\"offset\"/></mxGeometry></mxCell>"
    )
}

#[test]
fn a_filled_figure_on_a_connector_keeps_its_fill_with_a_text_and_without_one() {
    let edge = "<mxCell id=\"e\" style=\"\" edge=\"1\" parent=\"1\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"100\" y=\"100\" as=\"sourcePoint\"/><mxPoint x=\"500\" y=\"100\" as=\"targetPoint\"/></mxGeometry></mxCell>";
    let cells = format!(
        "{edge}{}{}{}",
        figure("a", "1", "shape=ellipse;fillColor=#ff0000;", 0.0),
        figure("b", "2", "shape=ellipse;fillColor=#00ff00;", 0.5),
        figure("c", "", "shape=ellipse;fillColor=#0000ff;", -0.5)
    );
    let mut shapes: Vec<Arc<Shape>> = top(&read_cells(&cells));
    let mut fills = Vec::new();
    while let Some(shape) = shapes.pop() {
        shapes.extend(shape.children.iter().cloned());
        let s = S(&shape);
        if s.o("FillPattern") == Some(1.0) && !s.has("BeginX") {
            fills.extend(s.t("FillForegnd"));
        }
    }
    fills.sort();
    assert_eq!(fills, ["#0000FF", "#00FF00", "#FF0000"], "the fill of each figure on the connector");
}
