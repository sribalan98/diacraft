use std::sync::Arc;

use super::super::cells::put;
use super::*;
use diacraft_doc::{Cell, Shape, ShapeList, Value};

/// What the evaluator may remember of a part of the shapes, in bytes: with nothing each shape is a part, and without a bound the page is one.
const PARTS: [u64; 5] = [0, 50_000, 200_000, 1 << 20, u64::MAX];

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

/// `doc` with no value in the cells of the shapes on page 1, and of their members, that a formula gives.
fn without_values(doc: &Document) -> Document {
    let mut doc = doc.clone();
    let page = draw::page_mut(&mut doc, 1).unwrap();
    page.shapes = emptied(&page.shapes);
    doc
}

fn emptied(shapes: &ShapeList) -> ShapeList {
    let one = |shape: &Arc<Shape>| {
        let mut shape = Shape::clone(shape);
        shape.children = emptied(&shape.children);
        let sheet = Arc::make_mut(&mut shape.sheet);
        for name in ["BeginX", "BeginY", "EndX", "EndY", "PinX", "PinY", "Width", "Height", "Angle", "LocPinX", "LocPinY", "TxtWidth", "TxtAngle"] {
            if let Some(cell) = sheet.cell(name).filter(|cell| cell.formula != diacraft_doc::FormulaSlot::default()) {
                let cell = Cell { value: Some(Value::from_text("0")), ..cell.clone() };
                put(sheet, name, cell);
            }
        }
        Arc::new(shape)
    };
    ShapeList::from_vec(shapes.iter().map(one).collect())
}

/// A BPMN model with a pool of two lanes, tasks of two sizes with members, a boundary event, a gateway and flows between them.
fn model() -> Document {
    let tasks: String = (0..6).map(|at| format!(r#"<userTask id="t{at}" name="Check {at}"/>"#)).collect();
    let flows: String = (1..6).map(|at| format!(r#"<sequenceFlow id="f{at}" name="{at}" sourceRef="t{}" targetRef="t{at}"/>"#, at - 1)).collect();
    let text = format!(
        r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL"><collaboration id="c"><participant id="w" name="Workshop" processRef="p"/></collaboration><process id="p">
        <laneSet><lane id="a" name="Bench"><flowNodeRef>t0</flowNodeRef><flowNodeRef>t1</flowNodeRef></lane><lane id="b" name="Store"><flowNodeRef>t2</flowNodeRef></lane></laneSet>
        {tasks}<exclusiveGateway id="g" name="Sound?"/><boundaryEvent id="e" attachedToRef="t1"><timerEventDefinition/></boundaryEvent>
        <subProcess id="s" name="A longer piece of work"/>{flows}<sequenceFlow id="x" sourceRef="t5" targetRef="g"/></process></definitions>"#
    );
    crate::bpmnfile::read_unattended(text.as_bytes(), "a.bpmn").unwrap().unwrap().0
}

#[test]
fn a_page_worked_out_in_parts_holds_what_it_holds_worked_out_whole() {
    for (kind, drawing) in [("graphml", drawing()), ("bpmn", model())] {
        let bare = without_values(&drawing);
        assert_ne!(bare, drawing);
        let mut whole = bare.clone();
        work_out_in_parts(&mut whole, 1, u64::MAX).unwrap();
        for remembered in PARTS {
            let mut parts = bare.clone();
            work_out_in_parts(&mut parts, 1, remembered).unwrap();
            assert_eq!(parts, whole, "{kind}: as many shapes at a time as are remembered in {remembered} bytes");
        }
    }
}

#[test]
fn a_part_ends_before_the_shape_that_is_past_what_it_may_hold_and_holds_one_at_the_least() {
    let doc = model();
    let count = doc.page(1).unwrap().shapes.len();
    let estimate = |from: usize, to: usize| commit_scratch_estimate(&doc, Scope::Shapes { page: 1, from, to });
    assert_eq!(end_of_part(&doc, 1, 0..count, 0), 1);
    assert_eq!(end_of_part(&doc, 1, 0..count, u64::MAX), count);
    assert_eq!(end_of_part(&doc, 1, 2..5, u64::MAX), 5);
    assert_eq!(end_of_part(&doc, 1, 2..5, estimate(2, 4)), 4);
    assert_eq!(end_of_part(&doc, 1, 2..5, estimate(2, 4) - 1), 3);
    assert_eq!(end_of_part(&doc, 1, 3..3, 0), 3);
}

/// Every shape of a page that was worked out holds the sheets and sections of the shapes before it where they are equal, whatever part of the page it was in.
#[test]
fn equal_sheets_are_one_allocation_after_a_page_is_worked_out() {
    let bare = without_values(&model());
    for remembered in PARTS {
        let mut doc = bare.clone();
        work_out_in_parts(&mut doc, 1, remembered).unwrap();
        let mut met: Vec<Arc<diacraft_doc::Sheet>> = Vec::new();
        let mut shapes: Vec<Arc<Shape>> = doc.page(1).unwrap().shapes.iter().cloned().collect();
        while let Some(shape) = shapes.pop() {
            shapes.extend(shape.children.iter().cloned());
            if let Some(same) = met.iter().find(|sheet| **sheet == shape.sheet) {
                assert!(Arc::ptr_eq(same, &shape.sheet), "shape {} holds a copy, with {remembered} bytes remembered", shape.id);
            } else {
                met.push(Arc::clone(&shape.sheet));
            }
        }
    }
}
