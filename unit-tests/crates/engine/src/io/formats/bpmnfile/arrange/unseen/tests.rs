use std::fmt::Write as _;

use super::super::super::{Drawing, blank, build, name_pages};
use super::super::{Arranged, Built, join, place, work_out};
use super::*;
use crate::graphpage::Meter;
use crate::graphpage::arrange::within;

const DIAGRAM: &str = r#"xmlns:d="http://www.omg.org/spec/BPMN/20100524/DI" xmlns:c="http://www.omg.org/spec/DD/20100524/DC""#;

fn definitions(body: &str) -> String {
    format!(r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" {DIAGRAM}>{body}</definitions>"#)
}

/// One element of each kind, most with a mark or a line of their own, by the order they are joined in.
fn kinds() -> Vec<(String, String)> {
    let loops =
        ["", "<standardLoopCharacteristics/>", r#"<multiInstanceLoopCharacteristics isSequential="true"/>"#, "<multiInstanceLoopCharacteristics/>"];
    let triggers = ["", "<timerEventDefinition/>", "<messageEventDefinition/>", "<errorEventDefinition/>", "<signalEventDefinition/>"];
    let mut all = Vec::new();
    for (at, tag) in ["task", "manualTask", "userTask", "serviceTask", "scriptTask", "callActivity", "subProcess", "transaction"].iter().enumerate() {
        let body = loops[at % loops.len()];
        all.push((*tag, format!(r#"isForCompensation="{}""#, at % 3 == 1), body));
    }
    for (tag, trigger) in [("startEvent", 1), ("intermediateCatchEvent", 2), ("intermediateThrowEvent", 4), ("endEvent", 3), ("endEvent", 0)] {
        all.push((tag, String::new(), triggers[trigger]));
    }
    for tag in ["exclusiveGateway", "parallelGateway", "inclusiveGateway", "eventBasedGateway", "complexGateway"] {
        all.push((tag, String::new(), ""));
    }
    let one = |(at, (tag, more, body)): (usize, (&str, String, &str))| {
        (format!("n{at}"), format!(r#"<{tag} id="n{at}" name="The {at}th of the names" {more}>{body}</{tag}>"#))
    };
    all.into_iter().enumerate().map(one).collect()
}

/// A process of every kind, with flows from each to the next and from some to several, a note on a flow, and two events on the edge of a task.
fn process(id: &str) -> String {
    let kinds = kinds();
    let mut body = String::new();
    for (own, element) in &kinds {
        body += &element.replace(&format!(r#"id="{own}""#), &format!(r#"id="{id}{own}""#));
    }
    let mut flow = |at: usize, from: usize, to: usize| {
        write!(body, r#"<sequenceFlow id="{id}f{at}" name="flow {at}" sourceRef="{id}n{from}" targetRef="{id}n{to}"/>"#).unwrap();
    };
    (1..kinds.len()).for_each(|at| flow(at, at - 1, at));
    [(0, 5), (0, 9), (3, 15), (14, 2), (6, 6), (1, 2)].into_iter().enumerate().for_each(|(at, (from, to))| flow(100 + at, from, to));
    for (at, trigger) in ["timerEventDefinition", "errorEventDefinition"].iter().enumerate() {
        write!(body, r#"<boundaryEvent id="{id}e{at}" attachedToRef="{id}n2"><{trigger}/></boundaryEvent>"#).unwrap();
    }
    write!(body, r#"<sequenceFlow id="{id}g" sourceRef="{id}e0" targetRef="{id}n7"/>"#).unwrap();
    write!(body, r#"<textAnnotation id="{id}a"><text>Of a flow</text></textAnnotation>"#).unwrap();
    write!(body, r#"<association id="{id}b" sourceRef="{id}a" targetRef="{id}f3"/>"#).unwrap();
    write!(body, r#"<dataObjectReference id="{id}d" name="Paper"/><dataStoreReference id="{id}s" name="Shelf"/>"#).unwrap();
    format!(r#"<process id="{id}">{body}</process>"#)
}

/// The same elements with places in a diagram, a little off each other's lines so that the ends of their connectors slant, and no path for a flow.
fn placed() -> String {
    let process = process("p");
    let mut shapes = String::new();
    for at in 0..kinds().len() {
        let (x, y) = (at % 5 * 190 + at * 7, at / 5 * 150 + at * 11 % 40);
        write!(shapes, r#"<d:BPMNShape bpmnElement="pn{at}"><c:Bounds x="{x}" y="{y}" width="{}" height="{}"/></d:BPMNShape>"#, 60 + at, 60).unwrap();
    }
    definitions(&format!(r#"{process}<d:BPMNDiagram><d:BPMNPlane bpmnElement="p">{shapes}</d:BPMNPlane></d:BPMNDiagram>"#))
}

/// Two processes, each in a pool of its own, with messages between them and to the pools.
fn pools() -> String {
    let part = |id: &str| format!(r#"<participant id="{id}w" name="Of {id}" processRef="{id}"/>"#);
    let message = |at: usize, from: &str, to: &str| format!(r#"<messageFlow id="m{at}" sourceRef="{from}" targetRef="{to}"/>"#);
    let flows = message(0, "pn2", "qn4") + &message(1, "qn3", "pw") + &message(2, "qw", "pn1");
    definitions(&format!(r#"<collaboration id="c">{}{}{flows}</collaboration>{}{}"#, part("p"), part("q"), process("p"), process("q")))
}

/// The pages of the model `text` with all their shapes on them, before anything is arranged.
fn built(text: &str) -> (Document, Vec<Built>) {
    let Drawing { pages, mut notes } = diacraft_bpmn::read(text.as_bytes(), 1 << 30).unwrap();
    let mut meter = Meter { left: 1 << 30 };
    let mut doc = blank(false).unwrap();
    let ids = name_pages(&mut doc, &pages);
    let built = ids.iter().zip(&pages).map(|(id, page)| build(&mut doc, *id, page, &mut meter, &mut notes).unwrap()).collect();
    (doc, built)
}

/// Arranges with every member on the page all the time.
fn arrange_all(doc: &mut Document, built: &Built) -> Option<Arranged> {
    let mut drawn = built.drawn();
    let refused = if built.blocks.is_empty() { None } else { place(doc, built, &mut drawn) };
    work_out(doc, built.page)?;
    join(doc, built, &drawn, refused)
}

fn ids(shapes: &ShapeList) -> Vec<(u32, Vec<u32>)> {
    shapes.iter().map(|shape| (shape.id, shape.children.iter().map(|member| member.id).collect())).collect()
}

#[test]
fn a_page_is_arranged_as_it_is_with_every_member_on_it() {
    for (what, text) in [("no diagram", definitions(&process("p"))), ("places", placed()), ("pools", pools())] {
        let (start, pages) = built(&text);
        assert_eq!(pages.len(), 1);
        let (mut whole, mut less) = (start.clone(), start);
        let all = within(&mut whole, 1 << 30, |doc| arrange_all(doc, &pages[0])).unwrap();
        let seen = within(&mut less, 1 << 30, |doc| super::super::arrange(doc, &pages[0])).unwrap();
        assert_eq!((seen.refused, seen.left_unrouted), (all.refused, all.left_unrouted), "{what}");
        let page = pages[0].page;
        let (whole, less) = (&whole.page(page).unwrap().shapes, &less.page(page).unwrap().shapes);
        assert_eq!(ids(less), ids(whole), "{what}");
        for (a, b) in less.iter().zip(whole.iter()) {
            assert_eq!(a, b, "{what}: shape {}", a.id);
        }
    }
}

#[test]
fn the_members_that_draw_nothing_are_off_the_page_during_the_work_and_all_are_back_after_it() {
    let (mut doc, pages) = built(&definitions(&process("p")));
    let page = pages[0].page;
    work_out(&mut doc, page).unwrap();
    let start = doc.clone();
    let places = pages[0].pools.1..pages[0].links.first;
    without(&mut doc, page, places, |doc| {
        let count = |doc: &Document| doc.page(page).unwrap().shapes.iter().map(|shape| shape.children.len()).sum::<usize>();
        let task = |doc: &Document| doc.page(page).unwrap().shapes.get(0).unwrap().children.len();
        assert!(task(doc) * 2 < task(&start), "{} of the {} members of a task stay", task(doc), task(&start));
        assert!(count(doc) < count(&start), "{} of {} members stay", count(doc), count(&start));
        // A member that stays may be written to, and keeps what is written.
        let name = Arc::make_mut(page_mut(doc, page).unwrap().shapes.get_mut(0).unwrap()).children.get_mut(0).unwrap();
        Arc::make_mut(name).name = Some("Written".into());
    });
    assert_eq!(ids(&doc.page(page).unwrap().shapes), ids(&start.page(page).unwrap().shapes));
    let written = |doc: &Document| {
        doc.page(page).unwrap().shapes.iter().flat_map(|shape| shape.children.iter()).filter(|one| one.name.as_deref() == Some("Written")).count()
    };
    assert_eq!((written(&start), written(&doc)), (0, 1));
}
