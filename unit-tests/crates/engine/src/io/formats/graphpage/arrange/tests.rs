use super::super::cells::put;
use super::*;
use diacraft_doc::{Cell, Value};

/// A drawing with a frame and its members, labels on nodes and on edges, and edges glued to whole shapes and to points.
pub(super) fn drawing() -> Document {
    let mut body = String::new();
    for at in 0..12 {
        body.push_str(&format!(
            r#"<node id="n{at}"><data key="ng"><y:ShapeNode><y:Geometry x="{}" y="{}" width="60" height="30"/><y:NodeLabel>a label wider than node {at}</y:NodeLabel><y:Shape type="ellipse"/></y:ShapeNode></data></node>"#,
            at * 90,
            at % 4 * 70
        ));
    }
    for at in 0..30 {
        body.push_str(&format!(
            r#"<edge source="n{}" target="n{}"><data key="eg"><y:PolyLineEdge><y:Path sx="{}" sy="3" tx="0" ty="0"><y:Point x="{}" y="200"/></y:Path><y:EdgeLabel>edge {at}</y:EdgeLabel></y:PolyLineEdge></data></edge>"#,
            at % 12,
            at * 5 % 12,
            at % 3,
            at * 31
        ));
    }
    let text = format!(
        r#"<graphml xmlns:y="http://www.yworks.com/xml/graphml"><key id="ng" for="node" yfiles.type="nodegraphics"/><key id="eg" for="edge" yfiles.type="edgegraphics"/>
        <graph><node id="g" yfiles.foldertype="group"><data key="ng"><y:GroupNode><y:Geometry x="-20" y="-40" width="1200" height="320"/></y:GroupNode></data><graph>{body}</graph></node></graph></graphml>"#
    );
    crate::graphmlfile::read_unattended(text.as_bytes(), "a.graphml").unwrap().unwrap().0
}

/// `doc` with no value in the cells of the shapes on page 1 that a formula gives.
fn without_values(doc: &Document) -> Document {
    let mut doc = doc.clone();
    let page = draw::page_mut(&mut doc, 1).unwrap();
    let emptied = page.shapes.iter().map(|shape| {
        let mut shape = Shape::clone(shape);
        let sheet = Arc::make_mut(&mut shape.sheet);
        for name in ["BeginX", "BeginY", "EndX", "EndY", "Width", "Angle", "LocPinX", "LocPinY", "TxtWidth", "TxtAngle"] {
            if let Some(cell) = sheet.cell(name).filter(|cell| cell.formula != diacraft_doc::FormulaSlot::default()) {
                let cell = Cell { value: Some(Value::from_text("0")), ..cell.clone() };
                put(sheet, name, cell);
            }
        }
        Arc::new(shape)
    });
    page.shapes = ShapeList::from_vec(emptied.collect());
    doc
}

#[test]
fn a_page_worked_out_in_parts_holds_what_it_holds_worked_out_whole() {
    let drawing = drawing();
    let bare = without_values(&drawing);
    assert_ne!(bare, drawing);
    let mut whole = bare.clone();
    work_out_in_parts(&mut whole, 1, usize::MAX).unwrap();
    for together in [1, 7, 30, 42] {
        let mut parts = bare.clone();
        work_out_in_parts(&mut parts, 1, together).unwrap();
        assert_eq!(parts, whole, "{together} at a time");
    }
}
