//! The size of a page in a `.drawio` file a save wrote, when a shape ends on the edge of the page.

use diacraft_doc::{CellAddr, Resolver, SheetRef};
use serde_json::json;

use crate::Session;

/// The width of the first page in inches, as its sheet holds it.
fn page_width(s: &Session) -> f64 {
    let doc = s.document().unwrap();
    let sheet = SheetRef::Page(doc.pages.iter().next().unwrap().id);
    let found = Resolver::new(doc).resolve(&sheet, &CellAddr::direct("PageWidth")).unwrap();
    found.value.cell.and_then(|c| c.value.as_ref().and_then(|v| v.number())).unwrap()
}

#[test]
fn a_page_is_written_large_enough_for_the_shapes_that_end_on_its_edge() {
    // The scale of the drawing, the shape's left end in mm of the drawing and what the file holds. The right end is on the page's edge, 210 mm on paper.
    let cases: [(f64, f64, &[&str]); 3] = [
        (1.0, 15.0, &["x=\"59.06\"", "width=\"767.72\"", "pageWidth=\"826.78\" pageHeight=\"1169.29\""]),
        (1.0, 10.0, &["x=\"39.37\"", "width=\"787.4\"", "pageWidth=\"826.77\""]),
        (50.0, 500.0, &["pageScale=\"50\"", "x=\"1968.5\"", "width=\"39370.08\"", "pageWidth=\"826.78\""]),
    ];
    crate::memfs::use_on_this_thread(true);
    for (scale, from, want) in cases {
        let mut s = Session::new();
        s.execute("file.new", &json!({ "units": "metric" })).unwrap();
        if scale != 1.0 {
            s.execute("page.scale", &json!({ "page": 1, "paper": 1, "paper_unit": "mm", "drawing": scale, "drawing_unit": "mm" })).unwrap();
        }
        let inches = |mm: f64| mm / 25.4;
        // `shape.draw` takes inches of the paper.
        let points = json!([[inches(from / scale), inches(227.0)], [inches(210.0), inches(277.0)]]);
        s.execute("shape.draw", &json!({ "page": 1, "tool": "rectangle", "points": points })).unwrap();
        s.execute("file.save_as", &json!({ "path": "/web/written.drawio" })).unwrap();
        let text = String::from_utf8(crate::memfs::take(std::path::Path::new("/web/written.drawio")).unwrap()).unwrap();
        for part in want {
            assert!(text.contains(part), "from {from} mm at 1:{scale}: no {part} in {text}");
        }
    }
    crate::memfs::use_on_this_thread(false);
}

#[test]
fn a_page_with_a_shape_that_ends_on_its_edge_keeps_its_width_in_a_drawio_file() {
    crate::memfs::use_on_this_thread(true);
    let mut wrong = Vec::new();
    for from in [10.0, 15.0, 20.0, 25.0_f64] {
        let mut s = Session::new();
        s.execute("file.new", &json!({ "units": "metric" })).unwrap();
        let points = json!([[from / 25.4, 1.0], [210.0 / 25.4, 3.0]]);
        s.execute("shape.draw", &json!({ "page": 1, "tool": "rectangle", "points": points })).unwrap();
        let held = page_width(&s);
        s.execute("file.save_as", &json!({ "path": "/web/edge.drawio" })).unwrap();
        s.execute("file.open", &json!({ "path": "/web/edge.drawio" })).unwrap();
        let back = page_width(&s);
        if (back - held).abs() > 0.01 {
            wrong.push(format!("a rectangle from {from} mm to the edge at 210 mm: {held:.2} in is {back:.2} in"));
        }
    }
    crate::memfs::use_on_this_thread(false);
    assert_eq!(wrong, Vec::<String>::new());
}
