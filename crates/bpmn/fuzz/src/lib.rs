//! The law of the BPMN reader for any bytes, and the files the fuzzer's bytes stand for. The crate's tests include this file (`integration-tests/crates/bpmn/it/fuzz.rs`).
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]
#![allow(clippy::panic, reason = "a broken law must fail the run")]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "the case count is bounded and fits in a u64"
)]

use diacraft_bpmn::model::{End, Frame, Label, Page, Place, Point};
use diacraft_bpmn::{
    CASES_KEPT, Drawing, ErrorKind, MAX_COORDINATE, MAX_LANES, MAX_LINKS, MAX_NODES, MAX_PAGES, MAX_POOLS, MAX_TEXT_CHARS, MAX_WAYPOINTS_EACH, read,
};

/// What a read may hold: enough for any small file, so that a refusal for memory is a finding.
const ROOM: usize = 256 << 20;

const HEAD: &str = r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:d="http://www.omg.org/spec/BPMN/20100524/DI" xmlns:c="http://www.omg.org/spec/DD/20100524/DC" xmlns:i="http://www.omg.org/spec/DD/20100524/DI" xmlns:o="urn:o">"#;

/// The pieces a byte below their number stands for: elements of every kind, whose ids are few so that references meet, and tags that open and close.
pub const PIECES: &[&str] = &[
    "<process id=\"p\">",
    "<process id=\"q\" name=\"Q\">",
    "</process>",
    "<collaboration id=\"k\">",
    "</collaboration>",
    "<participant id=\"P\" name=\"Shop\" processRef=\"p\"/>",
    "<participant id=\"R\" processRef=\"q\"><participantMultiplicity/></participant>",
    "<participant id=\"N\"/>",
    "<messageFlow id=\"m\" sourceRef=\"a\" targetRef=\"N\"/>",
    "<laneSet><lane id=\"L\" name=\"L\"><flowNodeRef>a</flowNodeRef></lane><lane id=\"M\"><flowNodeRef>b</flowNodeRef></lane></laneSet>",
    "<laneSet><lane id=\"L\"><childLaneSet><lane id=\"M\"/></childLaneSet></lane></laneSet>",
    "<task id=\"a\" name=\"A\"/>",
    "<userTask id=\"b\" default=\"f\"><documentation>why</documentation></userTask>",
    "<scriptTask id=\"a\"><script>x</script></scriptTask>",
    "<receiveTask id=\"b\" instantiate=\"true\"/>",
    "<subProcess id=\"s\">",
    "</subProcess>",
    "<transaction id=\"s\"/>",
    "<adHocSubProcess id=\"s\" ordering=\"Sequential\"/>",
    "<callActivity id=\"b\" calledElement=\"q\"/>",
    "<globalUserTask id=\"b\"/>",
    "<startEvent id=\"a\"><timerEventDefinition/></startEvent>",
    "<startEvent id=\"a\"><eventDefinitionRef>z</eventDefinitionRef></startEvent>",
    "<signalEventDefinition id=\"z\"/>",
    "<endEvent id=\"b\"><terminateEventDefinition/><messageEventDefinition/></endEvent>",
    "<boundaryEvent id=\"e\" attachedToRef=\"a\" cancelActivity=\"0\"/>",
    "<boundaryEvent id=\"e\" attachedToRef=\"e\"/>",
    "<exclusiveGateway id=\"g\" default=\"f\"/>",
    "<eventBasedGateway id=\"g\" instantiate=\"1\" eventGatewayType=\"Parallel\"/>",
    "<dataObject id=\"o\" isCollection=\"true\"/>",
    "<dataObjectReference id=\"r\" name=\"R\" dataObjectRef=\"o\"><dataState name=\"old\"/></dataObjectReference>",
    "<dataStore id=\"y\" name=\"Y\"/>",
    "<dataStoreReference id=\"r\" dataStoreRef=\"y\"/>",
    "<task id=\"b\"><dataInputAssociation id=\"h\"><sourceRef>r</sourceRef><targetRef>none</targetRef></dataInputAssociation></task>",
    "<textAnnotation id=\"n\"><text>Look</text></textAnnotation>",
    "<association id=\"h\" sourceRef=\"n\" targetRef=\"f\" associationDirection=\"Both\"/>",
    "<association id=\"h\" sourceRef=\"h\" targetRef=\"a\"/>",
    "<category name=\"C\"><categoryValue id=\"v\" value=\"V\"/></category>",
    "<group id=\"g\" categoryValueRef=\"v\"/>",
    "<sequenceFlow id=\"f\" sourceRef=\"a\" targetRef=\"b\" name=\"go\"/>",
    "<sequenceFlow id=\"f\" sourceRef=\"b\" targetRef=\"a\"><conditionExpression>x</conditionExpression></sequenceFlow>",
    "<sequenceFlow id=\"f\" sourceRef=\"a\" targetRef=\"a\"/>",
    "<sequenceFlow id=\"f\" sourceRef=\"g\" targetRef=\"o:a\"/>",
    "<d:BPMNDiagram name=\"D\"><d:BPMNPlane bpmnElement=\"p\">",
    "<d:BPMNDiagram resolution=\"72\"><d:BPMNPlane bpmnElement=\"k\">",
    "<d:BPMNDiagram resolution=\"1e9\"><d:BPMNPlane bpmnElement=\"s\">",
    "</d:BPMNPlane></d:BPMNDiagram>",
    "<d:BPMNShape id=\"Sa\" bpmnElement=\"a\"><c:Bounds x=\"1\" y=\"2\" width=\"30\" height=\"40\"/></d:BPMNShape>",
    "<d:BPMNShape id=\"Sb\" bpmnElement=\"b\"><c:Bounds x=\"-1e6\" y=\"1e6\" width=\"1e6\" height=\"0\"/></d:BPMNShape>",
    "<d:BPMNShape bpmnElement=\"b\"><c:Bounds x=\"NaN\" y=\"9\" width=\"inf\" height=\"-3\"/></d:BPMNShape>",
    "<d:BPMNShape id=\"Ss\" bpmnElement=\"s\" isExpanded=\"true\"><c:Bounds x=\"0\" y=\"0\" width=\"99\" height=\"99\"/></d:BPMNShape>",
    "<d:BPMNShape bpmnElement=\"P\" isHorizontal=\"false\"><c:Bounds x=\"0\" y=\"0\" width=\"300\" height=\"90\"/></d:BPMNShape>",
    "<d:BPMNShape bpmnElement=\"L\"><c:Bounds x=\"30\" y=\"0\" width=\"270\" height=\"40\"/></d:BPMNShape>",
    "<d:BPMNShape bpmnElement=\"M\"><c:Bounds x=\"30\" y=\"40\" width=\"270\" height=\"50\"/></d:BPMNShape>",
    "<d:BPMNShape bpmnElement=\"none\"/>",
    "<d:BPMNEdge id=\"Ef\" bpmnElement=\"f\" sourceElement=\"Sa\"><i:waypoint x=\"0\" y=\"0\"/><i:waypoint x=\"9\" y=\"0\"/><i:waypoint x=\"9\" y=\"9\"/></d:BPMNEdge>",
    "<d:BPMNEdge bpmnElement=\"f\"><i:waypoint x=\"0\" y=\"z\"/></d:BPMNEdge>",
    "<d:BPMNEdge bpmnElement=\"h\" targetElement=\"Ef\"><i:waypoint x=\"0\" y=\"0\"/><i:waypoint x=\"0\" y=\"0\"/></d:BPMNEdge>",
    "<d:BPMNEdge bpmnElement=\"m\" messageVisibleKind=\"initiating\"/>",
    "<extensionElements><o:x/></extensionElements>",
    "<choreography id=\"w\"/>",
    "<import location=\"x\"/>",
    "<multiInstanceLoopCharacteristics><loopCardinality>3</loopCardinality></multiInstanceLoopCharacteristics>",
    "text &amp; more ",
];

/// The body the fuzzer's bytes stand for: a piece for a byte below their number, else the byte.
pub fn spelled(data: &[u8]) -> Vec<u8> {
    let mut text = Vec::new();
    for byte in data.iter().take(1_024) {
        match PIECES.get(usize::from(*byte)) {
            Some(piece) => text.extend_from_slice(piece.as_bytes()),
            None => text.push(*byte),
        }
    }
    text
}

/// The files `data` stands for: the bytes themselves, and behind a first byte that picks the place, their pieces at the root of a model or in a process before its diagrams.
pub fn files(data: &[u8]) -> Vec<Vec<u8>> {
    let mut files = vec![data.to_vec()];
    if let Some((place, rest)) = data.split_first() {
        let (before, after) = match place % 3 {
            0 => ("", ""),
            1 => ("<process id=\"p\">", "</process>"),
            _ => ("<process id=\"p\"><task id=\"a\"/><task id=\"b\"/></process><d:BPMNDiagram><d:BPMNPlane>", "</d:BPMNPlane></d:BPMNDiagram>"),
        };
        files.push([HEAD.as_bytes(), before.as_bytes(), &spelled(rest), after.as_bytes(), b"</definitions>"].concat());
    }
    files
}

pub fn exercise(data: &[u8]) {
    files(data).iter().for_each(|file| check(file));
}

/// What holds for every file: it is read the same twice, a refusal is in words, and a drawing is inside the limits with every place a number and every end something that is there.
fn check(bytes: &[u8]) {
    let found = read(bytes, ROOM);
    assert_eq!(found, read(bytes, ROOM), "the same bytes are read the same");
    match found {
        Ok(drawing) => {
            assert!(!bytes.windows(9).any(|part| part == b"<!DOCTYPE") || bytes.windows(4).any(|part| part == b"<!--" || part == b"<![C"));
            check_drawing(&drawing);
        }
        Err(error) => assert!(!error.words.is_empty() && error.kind != ErrorKind::OutOfMemory, "{error}"),
    }
}

fn check_drawing(drawing: &Drawing) {
    assert!((1..=MAX_PAGES).contains(&drawing.pages.len()));
    assert!(drawing.pages.iter().map(|page| page.nodes.len()).sum::<usize>() <= MAX_NODES);
    assert!(drawing.pages.iter().map(|page| page.links.len()).sum::<usize>() <= MAX_LINKS);
    assert!(drawing.pages.iter().map(|page| page.pools.len()).sum::<usize>() <= MAX_POOLS);
    drawing.pages.iter().for_each(check_page);
    for (class, noted) in drawing.notes.iter() {
        assert!(noted.count >= noted.cases.len() as u64 && noted.cases.len() <= CASES_KEPT, "{class}: {noted:?}");
    }
}

fn check_page(page: &Page) {
    for pool in &page.pools {
        assert!((1..=MAX_LANES).contains(&pool.lanes.len()) && pool.strip.is_none_or(|strip| strip > 0.0 && strip.is_finite()));
        assert!(pool.lanes.iter().all(|lane| lane.thickness >= 0.0 && lane.thickness.is_finite()));
        check_place(pool.place);
        pool.lanes.iter().map(|lane| &lane.label).chain([&pool.label]).for_each(check_label);
    }
    for (at, node) in page.nodes.iter().enumerate() {
        check_label(&node.label);
        check_place(node.place);
        assert!(node.attached.is_none_or(|activity| activity < at), "an event is in front of its activity");
    }
    for (at, link) in page.links.iter().enumerate() {
        check_label(&link.label);
        assert!(link.path.len() != 1 && link.path.len() <= MAX_WAYPOINTS_EACH && link.path.iter().all(|point| is_place(*point)));
        for end in [link.from, link.to] {
            match end {
                End::Node(node) => assert!(node < page.nodes.len()),
                End::Pool(pool) => assert!(pool < page.pools.len()),
                End::Lane { pool, lane } => assert!(page.pools.get(pool).is_some_and(|pool| lane < pool.lanes.len())),
                End::Link(link) => assert!(link < page.links.len() && link != at),
                End::Free => {}
            }
        }
    }
    let mut stood = vec![false; page.nodes.len()];
    for area in &page.areas {
        let lanes = area.pool.map_or(1, |pool| page.pools.get(pool).map_or(0, |pool| pool.lanes.len()));
        for node in area.steps.iter().map(|step| step.node).chain(area.loose.iter().copied()) {
            assert!(!std::mem::replace(&mut stood[node], true), "a shape stands in one area");
        }
        assert!(area.steps.iter().all(|step| step.lane < lanes && step.rank <= page.nodes.len()));
    }
}

fn check_label(label: &Label) {
    // A state follows a name, and a category its value.
    assert!([&label.name, &label.documentation].iter().all(|text| text.chars().count() <= MAX_TEXT_CHARS));
    assert!(label.text.chars().count() <= 2 * MAX_TEXT_CHARS + 8);
}

/// Whether `point` is on a page that can be drawn.
fn is_place((x, y): Point) -> bool {
    // The least units to an inch is 1, so a length in inches is no larger than the file's, and the extent is two of the largest.
    let most = 4.0 * MAX_COORDINATE;
    x.is_finite() && y.is_finite() && x.abs() <= most && y.abs() <= most
}

fn check_place(place: Place) {
    match place {
        Place::At(Frame { centre, size }) => assert!(is_place(centre) && size.0 > 0.0 && size.1 > 0.0 && is_place(size)),
        Place::Corner(corner) => assert!(is_place(corner)),
        Place::Open => {}
    }
}
