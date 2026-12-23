//! A model with no diagram is laid out: every flow begins and ends on the outlines of the shapes it joins, and goes there without a loop.

use super::*;
use crate::draw::shapes::edit::geometry;

/// How far off an outline an end may be, in inches.
const ON: f64 = 0.01;

/// The outline an end is measured against.
#[derive(Clone, Copy)]
enum Outline {
    Circle,
    Diamond,
    /// A box with corners of this radius, in inches.
    Box(f64),
}

impl Opened {
    /// How far the point `at` is off the outline of the shape `id`, in inches.
    fn off_outline(&self, id: u32, at: (f64, f64)) -> f64 {
        let [x, y, w, h] = ["PinX", "PinY", "Width", "Height"].map(|cell| self.num(id, cell));
        let (dx, dy, a, b) = ((at.0 - x).abs(), (at.1 - y).abs(), w / 2.0, h / 2.0);
        match outline_of(&self.master(id)) {
            Outline::Circle => (dx.hypot(dy) - a).abs(),
            Outline::Diamond => (dx / a + dy / b - 1.0).abs() * a * b / a.hypot(b),
            Outline::Box(r) if dx > a - r && dy > b - r => ((dx - a + r).hypot(dy - b + r) - r).abs(),
            Outline::Box(_) if dx <= a && dy <= b => (a - dx).min(b - dy),
            Outline::Box(_) => (dx - a).max(0.0).hypot((dy - b).max(0.0)),
        }
    }

    /// The length of the path of the connector `id`, in inches.
    fn path_length(&self, id: u32) -> f64 {
        let rows = geometry(self.doc(), id);
        rows.windows(2).map(|pair| (pair[1].1 - pair[0].1).hypot(pair[1].2 - pair[0].2)).sum()
    }

    fn end_of(&self, id: u32, end: &str) -> (f64, f64) {
        (self.num(id, &format!("{end}X")), self.num(id, &format!("{end}Y")))
    }

    /// Every end of every connector is on the outline of the shape it is glued to. → how many ends.
    fn assert_ends_on_shapes(&self) -> usize {
        let connects = &self.doc().pages.get(0).unwrap().connects;
        let mut ends = 0;
        for row in connects.iter() {
            let end = row.from_cell.as_deref().unwrap().strip_suffix('X').unwrap();
            let at = self.end_of(row.from_sheet, end);
            let off = self.off_outline(row.to_sheet, at);
            let (flow, shape) = (self.data(row.from_sheet, "BpmnId"), self.data(row.to_sheet, "BpmnId"));
            assert!(off <= ON, "{flow} {end} at {at:?} is {off} in off the outline of {shape}");
            ends += 1;
        }
        ends
    }

    /// Each of `flows` goes to its end square and without turning back, so round nothing.
    fn assert_no_loop(&self, flows: &[&str]) {
        for flow in flows {
            let id = self.of(flow);
            let (from, to) = (self.end_of(id, "Begin"), self.end_of(id, "End"));
            let (length, square) = (self.path_length(id), (to.0 - from.0).abs() + (to.1 - from.1).abs());
            assert!(length <= square + ON, "{flow} goes {length} in to cover {square} in: {:?}", geometry(self.doc(), id));
        }
    }
}

fn outline_of(master: &str) -> Outline {
    match master {
        "Gateway" => Outline::Diamond,
        master if master.ends_with("Event") => Outline::Circle,
        // An activity is a rounded box.
        "Task" => Outline::Box(0.1),
        _ => Outline::Box(0.0),
    }
}

#[test]
fn v1_the_flows_of_a_model_without_a_diagram_end_on_their_shapes() {
    let o = open(&defs(V1));
    assert_eq!(o.assert_ends_on_shapes(), 4);
    o.assert_no_loop(&["f1", "f2"]);
}

/// The columns at the left hold only shapes narrower than a task, the events and a data object, and a gateway stands between.
#[test]
fn the_flows_of_narrow_shapes_of_two_sizes_and_a_gateway_end_on_their_shapes() {
    let body = r#"<bpmn:startEvent id="s"/><bpmn:exclusiveGateway id="g"/>
        <bpmn:task id="t"><bpmn:dataOutputAssociation id="a"><bpmn:targetRef>d</bpmn:targetRef></bpmn:dataOutputAssociation></bpmn:task>
        <bpmn:dataObjectReference id="d" dataObjectRef="o"/><bpmn:endEvent id="e"/><bpmn:dataObject id="o"/>
        <bpmn:sequenceFlow id="f1" sourceRef="s" targetRef="g"/><bpmn:sequenceFlow id="f2" sourceRef="g" targetRef="t"/>
        <bpmn:sequenceFlow id="f3" sourceRef="t" targetRef="e"/>"#;
    let o = open(&process(body));
    assert_eq!(o.assert_ends_on_shapes(), 8);
    o.assert_no_loop(&["f1", "f2", "f3"]);
}

/// Each area is moved under the one before it after it is laid out.
#[test]
fn the_flows_of_a_second_process_end_on_their_shapes() {
    let second = V1.replace("id=\"p\"", "id=\"q\"").replace("id=\"s\"", "id=\"s2\"").replace("id=\"t\"", "id=\"t2\"");
    let second = second.replace("id=\"e\"", "id=\"e2\"").replace("id=\"f1\"", "id=\"g1\"").replace("id=\"f2\"", "id=\"g2\"");
    let second = second.replace("Ref=\"s\"", "Ref=\"s2\"").replace("Ref=\"t\"", "Ref=\"t2\"").replace("Ref=\"e\"", "Ref=\"e2\"");
    let o = open(&defs(&format!("{V1}{second}")));
    assert_eq!(o.assert_ends_on_shapes(), 8);
    o.assert_no_loop(&["f1", "f2", "g1", "g2"]);
}

/// A boundary event is put on its activity after the layout, and what leaves it starts at the event.
#[test]
fn the_flow_of_a_boundary_event_starts_on_the_event() {
    let body = r#"<bpmn:startEvent id="s"/><bpmn:task id="t"/><bpmn:task id="u"/>
        <bpmn:boundaryEvent id="b" attachedToRef="t"><bpmn:timerEventDefinition/></bpmn:boundaryEvent><bpmn:task id="v"/>
        <bpmn:sequenceFlow id="f1" sourceRef="s" targetRef="t"/><bpmn:sequenceFlow id="f2" sourceRef="t" targetRef="u"/>
        <bpmn:sequenceFlow id="f3" sourceRef="b" targetRef="v"/>"#;
    let o = open(&process(body));
    assert_eq!(o.assert_ends_on_shapes(), 6);
    o.assert_no_loop(&["f1", "f2"]);
}
