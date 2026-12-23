//! A BPMN model of as many shapes as a file may hold opens, each shape with all its members and its Shape Data, and one that could not be held is refused before anything of it is made.

use std::fmt::Write as _;

use diacraft_doc::{CellAddr, Document, Lookup, RowKey, Shape};
use diacraft_engine::stencil::store::{self, Provider, with_provider};
use diacraft_engine::{EngineError, Session};
use serde_json::json;

use crate::{run, support::native_common::Dir};

const HEADER: &str = r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:d="http://www.omg.org/spec/BPMN/20100524/DI" xmlns:c="http://www.omg.org/spec/DD/20100524/DC" id="d" targetNamespace="x">"#;

/// A process of `count` tasks with no diagram, each joined to the next.
fn chain(count: usize) -> String {
    let mut text = process(count);
    for at in 1..count {
        write!(text, r#"<sequenceFlow id="f{at}" sourceRef="t{}" targetRef="t{at}"/>"#, at - 1).unwrap();
    }
    text + "</process></definitions>"
}

/// `count` tasks with places in a diagram, each as wide as `width` says and 80 high.
fn placed(count: usize, width: impl Fn(usize) -> String) -> String {
    let mut text = process(count);
    text += r#"</process><d:BPMNDiagram><d:BPMNPlane bpmnElement="p">"#;
    for at in 0..count {
        let (x, y, width) = (at % 70 * 200, at / 70 * 150, width(at));
        write!(text, r#"<d:BPMNShape bpmnElement="t{at}"><c:Bounds x="{x}" y="{y}" width="{width}" height="80"/></d:BPMNShape>"#).unwrap();
    }
    text + "</d:BPMNPlane></d:BPMNDiagram></definitions>"
}

/// The start of a file of one process, open, with `count` tasks in it.
fn process(count: usize) -> String {
    let mut text = format!(r#"{HEADER}<process id="p">"#);
    for at in 0..count {
        write!(text, r#"<task id="t{at}" name="Task {at}"/>"#).unwrap();
    }
    text
}

fn members(shape: &Shape) -> usize {
    shape.children.iter().map(|member| 1 + members(member)).sum()
}

fn datum(shape: &Shape, row: &str) -> String {
    let Lookup::Found(cell) = shape.sheet.lookup(&CellAddr::in_row("Property", None, RowKey::name(row), "Value")) else { panic!("no {row}") };
    cell.value.as_ref().unwrap().text().to_owned()
}

/// Opens `text`, a model of `count` tasks with `flows` between them, and looks at each.
fn opens(text: &str, count: usize, flows: usize) {
    let dir = Dir::new();
    let path = dir.path("tasks.bpmn");
    std::fs::write(&path, text).unwrap();
    let mut s = Session::isolated();
    let open = run(&mut s, "file.open", json!({"path": path}));
    assert_eq!(open["file"]["variant"], "bpmn");
    let doc: &Document = s.document().unwrap();
    let page = doc.page(1).unwrap();
    let (tasks, connectors): (Vec<_>, Vec<_>) = page.shapes.iter().partition(|shape| !shape.children.is_empty());
    assert_eq!((tasks.len(), connectors.len(), page.connects.len()), (count, flows, 2 * flows));
    let each = members(tasks[0]);
    assert!(each > 1, "a task is a figure of members");
    for (at, task) in tasks.iter().enumerate() {
        assert_eq!((members(task), datum(task, "BpmnId"), datum(task, "BpmnName")), (each, format!("t{at}"), format!("Task {at}")));
    }
}

#[test]
fn two_thousand_tasks_open() {
    opens(&placed(2_000, |_| "100".to_owned()), 2_000, 0);
}

#[test]
fn as_many_tasks_as_a_file_may_hold_open_with_their_flows() {
    opens(&chain(5_000), 5_000, 4_999);
}

/// In the browser a model waits for the stencil of its shapes, which is asked for as the first of them is made: one that is too large is refused and asks for nothing.
#[test]
fn a_model_too_large_for_the_memory_is_refused_before_a_shape_is_made() {
    let dir = Dir::new();
    let path = dir.path("sizes.bpmn");
    let open = |count: usize| {
        // No two of one size.
        std::fs::write(&path, placed(count, |at| format!("{}.{:02}", 96 + at / 100, at % 100))).unwrap();
        let mut s = Session::isolated();
        let refusal = s.execute("file.open", &json!({"path": path})).unwrap_err();
        assert!(s.document().is_none());
        (refusal, store::take_wanted().len())
    };
    with_provider(&Provider::fetched(), || {
        let (refusal, wanted) = open(5_000);
        assert!(refusal.to_string().contains("the drawing needs more memory than is left"), "{refusal}");
        assert_eq!(wanted, 0);
        // The control: one that fits asks for its stencil.
        let (refusal, wanted) = open(50);
        assert!(matches!(refusal, EngineError::NotLoaded { .. }), "{refusal}");
        assert_eq!(wanted, 1);
    });
}
