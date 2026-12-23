//! The fuzz target `model_open` of `crates/engine/fuzz` run here: its law (`fuzz/src/model.rs`, included below) held to crafted files and to models made of random elements.

#[path = "../../../../../../../crates/engine/fuzz/src/model.rs"]
mod law;

#[test]
fn the_law_holds_for_crafted_files() {
    for text in [
        "",
        "<a/>",
        r#"<task id="a"/><task id="a"/><sequenceFlow sourceRef="a" targetRef="a"/>"#,
        r#"<laneSet><lane id="l"><flowNodeRef>a</flowNodeRef></lane></laneSet><task id="a"/><boundaryEvent attachedToRef="a"/>"#,
        "PK\u{3}\u{4}",
        "<svg content=\"",
        "<!DOCTYPE a><a/>",
    ] {
        for first in [0, 1, 16, 17, 255] {
            law::model_open(&[&[first], text.as_bytes()].concat());
        }
    }
}

/// A root, elements of a process and shapes of its diagram, chosen at random.
#[test]
fn the_law_holds_for_models_made_of_elements() {
    const ELEMENTS: [&str; 20] = [
        r#"<task id="a" name="Check"/>"#,
        r#"<userTask id="b" default="f"/>"#,
        r#"<exclusiveGateway id="c" name="Is it there?"/>"#,
        r#"<startEvent id="d"><timerEventDefinition/></startEvent>"#,
        r#"<boundaryEvent id="e" attachedToRef="a"><messageEventDefinition/></boundaryEvent>"#,
        r#"<boundaryEvent attachedToRef="b"/>"#,
        r#"<subProcess id="s"><task id="x"/><sequenceFlow sourceRef="x" targetRef="a"/></subProcess>"#,
        r#"<textAnnotation id="n"><text>Look</text></textAnnotation>"#,
        r#"<group id="g"/>"#,
        r#"<dataObjectReference id="r" name="Order"/>"#,
        r#"<dataStoreReference id="t" name="Store"/>"#,
        r#"<sequenceFlow id="f" sourceRef="a" targetRef="b" name="go"/>"#,
        r#"<sequenceFlow sourceRef="b" targetRef="c"/>"#,
        r#"<sequenceFlow sourceRef="c" targetRef="a" name="again"/>"#,
        r#"<sequenceFlow sourceRef="a" targetRef="a"/>"#,
        r#"<sequenceFlow sourceRef="e" targetRef="b"/>"#,
        r#"<association id="h" sourceRef="n" targetRef="f"/>"#,
        r#"<association sourceRef="r" targetRef="h"/>"#,
        r#"<association sourceRef="t" targetRef="b" associationDirection="Both"/>"#,
        r#"<task><dataInputAssociation><sourceRef>r</sourceRef></dataInputAssociation></task>"#,
    ];
    const LANES: &str = r#"<laneSet><lane id="l" name="One"><flowNodeRef>a</flowNodeRef><flowNodeRef>c</flowNodeRef></lane><lane><flowNodeRef>b</flowNodeRef></lane></laneSet>"#;
    const PLANE: &str = r#"<d:BPMNDiagram><d:BPMNPlane>
        <d:BPMNShape bpmnElement="l"><c:Bounds x="0" y="0" width="400" height="90"/></d:BPMNShape><d:BPMNShape bpmnElement="a"><c:Bounds x="50" y="5" width="80" height="60"/></d:BPMNShape>
        <d:BPMNShape bpmnElement="b"><c:Bounds x="200" y="5" width="80" height="60"/></d:BPMNShape><d:BPMNShape bpmnElement="n"/>
        <d:BPMNEdge bpmnElement="f"><i:waypoint x="130" y="35"/><i:waypoint x="200" y="35"/></d:BPMNEdge><d:BPMNEdge bpmnElement="h"/></d:BPMNPlane></d:BPMNDiagram>"#;
    let mut state = 0x2545_F491_4F6C_DD1D_u64;
    for round in 0..40 {
        let mut text = String::from(
            r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:d="http://www.omg.org/spec/BPMN/20100524/DI" xmlns:c="http://www.omg.org/spec/DD/20100524/DC" xmlns:i="http://www.omg.org/spec/DD/20100524/DI"><process id="p">"#,
        );
        if round % 2 == 0 {
            text.push_str(LANES);
        }
        for _ in 0..12 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            text.push_str(ELEMENTS[usize::try_from(state % 20).unwrap()]);
        }
        text.push_str("</process>");
        if round % 3 == 0 {
            text.push_str(PLANE);
        }
        text.push_str("</definitions>");
        law::model_open(&[&[0], text.as_bytes()].concat());
        assert!(diacraft_engine::bpmnfile::read_unattended(text.as_bytes(), "a.bpmn").unwrap().is_some(), "{text}");
    }
}
