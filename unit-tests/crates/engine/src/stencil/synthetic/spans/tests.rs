use serde_json::{Value, json};

use super::*;
use crate::Session;

fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

/// A metric page, at `drawing` millimetres to a paper millimetre.
fn page(drawing: f64) -> (Session, u32) {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({}));
    let page = s.document().unwrap().pages.iter().next().unwrap().id;
    run(&mut s, "page.scale", json!({"page": page, "paper": 1, "paper_unit": "mm", "drawing": drawing, "drawing_unit": "mm"}));
    (s, page)
}

/// A cell of the shape in millimetres.
fn mm(s: &mut Session, page: u32, id: u64, cell: &str) -> f64 {
    let answer = run(s, "sheet.cell", json!({"id": id, "page": page, "cell": cell}));
    let value = answer["value"].as_f64().unwrap();
    match answer["unit"].as_str() {
        Some("MM") => value,
        _ => value * 25.4,
    }
}

/// A one-dimensional master drops along its own span, centred on the drop: leftward, slanted, routed or not, and upright.
#[test]
fn a_line_drops_along_its_masters_span_centred_on_the_drop() {
    let _fixture = install();
    for (master, (across, up)) in [
        (LEFT, (-26.0, 0.0)),
        ("connectors.dynamic-connector", (30.0, -30.0)),
        ("connectors.line-curve-connector", (-20.0, -20.0)),
        ("graph-math.multi-line", (26.0, 26.0)),
        ("blocks-perspective.1d-up-down-arrow", (0.0, 40.0)),
    ] {
        let (mut s, p) = page(1.0);
        let id = run(&mut s, "shape.drop", json!({"master": master, "page": p, "x": 4, "y": 4}))["id"].as_u64().unwrap();
        let [bx, by, ex, ey] = ["BeginX", "BeginY", "EndX", "EndY"].map(|c| mm(&mut s, p, id, c));
        assert!((ex - bx - across).abs() < 1e-4 && (ey - by - up).abs() < 1e-4, "{master}: ({bx}, {by}) to ({ex}, {ey})");
        assert!(((bx + ex) / 2.0 - 101.6).abs() < 1e-4 && ((by + ey) / 2.0 - 101.6).abs() < 1e-4, "{master}: about the drop");
    }
}

/// A routed master's own connection points take the drop scale once beyond the range of eight and none within it: a fixed distance from its begin, and a share of the width, which
/// follows the width the drop gave.
#[test]
fn a_routed_masters_points_take_the_drop_scale_once() {
    let _fixture = install();
    for (k, factor) in [(1.0, 1.0), (4.0, 1.0), (20.0, 20.0)] {
        let (mut s, p) = page(k);
        let id = run(&mut s, "shape.drop", json!({"master": ROUTED, "page": p, "x": 4, "y": 4}))["id"].as_u64().unwrap();
        let x = mm(&mut s, p, id, "Connections.X1");
        assert!((x - 5.0 * factor).abs() < 1e-3, "1:{k}: the point {x} mm from the begin");
        let (share, width) = (mm(&mut s, p, id, "Connections.X2"), mm(&mut s, p, id, "Width"));
        assert!((share - width * 0.25).abs() < 1e-3, "1:{k}: the point {share} mm along a width of {width} mm");
    }
}

/// A figure with a thickness and the connector's frame keeps its height, inherited at 1:1, and on a page at 1:20 both its length and its height keep their paper size.
#[test]
fn a_thick_figure_keeps_its_height_and_its_paper_size_beyond_the_range() {
    let _fixture = install();
    for k in [1.0, 20.0] {
        let (mut s, p) = page(k);
        let answer = run(&mut s, "shape.drop", json!({"master": THICK, "page": p, "x": 4.0 * k, "y": 4.0 * k}));
        let id = answer["id"].as_u64().unwrap();
        let (width, height) = (mm(&mut s, p, id, "Width"), mm(&mut s, p, id, "Height"));
        assert!((width - 25.4 * k).abs() < 1e-3 && (height - 10.0 * k).abs() < 1e-3, "1:{k}: {width} by {height}");
    }
}
