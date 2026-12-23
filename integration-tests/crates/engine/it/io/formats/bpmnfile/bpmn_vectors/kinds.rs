//! What each element of a model is drawn as, and the Shape Data that says it.

use super::*;

const DATA: &str = r#"<bpmn:ioSpecification><bpmn:dataInput id="in1" name="Request"/><bpmn:inputSet/><bpmn:outputSet/></bpmn:ioSpecification>
    <bpmn:dataObject id="do" isCollection="true"/>
    <bpmn:dataObjectReference id="dr" name="Order" dataObjectRef="do"><bpmn:dataState id="ds1" name="approved"/></bpmn:dataObjectReference>
    <bpmn:dataStoreReference id="sr" dataStoreRef="st"/>"#;

const STORE: &str = r#"<bpmn:dataStore id="st" name="CRM"/>"#;

/// `n` boxes in a row for the elements `of`, each 100 by 80.
#[expect(clippy::cast_precision_loss, reason = "the element list is a small count, exact in f64")]
fn boxes(of: &[&str]) -> String {
    of.iter().enumerate().map(|(at, of)| shape(of, [at as f64 * 150.0, 0.0, 100.0, 80.0])).collect()
}

fn placed(roots: &str, body: &str, diagram_body: &str) -> Opened {
    open(&defs(&format!(r#"{roots}<bpmn:process id="p">{body}</bpmn:process>{}"#, diagram(diagram_body))))
}

#[test]
fn v4_each_type_of_task_is_a_task_that_says_it() {
    let o = open(&process(
        r#"<bpmn:task id="a1"/><bpmn:serviceTask id="a2"/><bpmn:sendTask id="a3"/><bpmn:receiveTask id="a4"/><bpmn:receiveTask id="a5" instantiate="true"/>
        <bpmn:userTask id="a6"/><bpmn:manualTask id="a7"/><bpmn:scriptTask id="a8"><bpmn:script>x = 1</bpmn:script></bpmn:scriptTask><bpmn:businessRuleTask id="a9"/>"#,
    ));
    let wanted = ["None", "Service", "Send", "Receive", "Instantiating Receive", "User", "Manual", "Script", "Business Rule"];
    for (at, word) in (1..).zip(wanted) {
        let of = format!("a{at}");
        assert_eq!((o.master(o.of(&of)), o.rows(&of, ["BpmnTaskType"])), ("Task".to_owned(), strings([word])));
    }
    assert_eq!((o.rows("a5", ["BpmnInstantiate"]), o.rows("a4", ["BpmnInstantiate"])), (strings(["1"]), strings(["0"])));
    assert_eq!(o.rows("a8", ["BpmnScript"]), ["x = 1"]);
}

#[test]
fn v5_the_marks_of_an_activity_are_its_rows() {
    let o = open(&process(
        r#"<bpmn:task id="a"><bpmn:standardLoopCharacteristics/></bpmn:task><bpmn:task id="b"><bpmn:multiInstanceLoopCharacteristics/></bpmn:task>
        <bpmn:task id="c"><bpmn:multiInstanceLoopCharacteristics isSequential="true"/></bpmn:task><bpmn:task id="d" isForCompensation="true"/>"#,
    ));
    let rows = ["BpmnLoopType", "BpmnIsForCompensation"];
    assert_eq!(o.rows("a", rows), ["Standard", "0"]);
    assert_eq!(o.rows("b", rows), ["Parallel MultiInstance", "0"]);
    assert_eq!(o.rows("c", rows), ["Sequential MultiInstance", "0"]);
    assert_eq!(o.rows("d", rows), ["None", "1"]);
}

#[test]
fn v6_a_sub_process_is_drawn_closed_unless_the_diagram_opens_it() {
    let o = open(&process(
        r#"<bpmn:subProcess id="sp1"><bpmn:task id="x"/></bpmn:subProcess><bpmn:subProcess id="sp2" triggeredByEvent="true"/><bpmn:transaction id="tr"/>
        <bpmn:adHocSubProcess id="ah" ordering="Sequential"/>"#,
    ));
    assert_eq!(["sp1", "sp2", "tr", "ah"].map(|of| o.master(o.of(of))), strings(["Sub-Process"; 4]));
    assert_eq!(o.rows("sp2", ["BpmnBoundaryType"]), ["Event"]);
    assert_eq!(o.rows("tr", ["BpmnBoundaryType", "BpmnIsATransaction"]), ["Transaction", "1"]);
    assert_eq!(o.rows("ah", ["BpmnAdHoc", "BpmnAdHocOrdering"]), ["1", "Sequential"]);
    assert!(o.try_of("x").is_none());
    o.assert_noted("bpmn_subprocess_content_hidden", 1, &["sp1"]);
    let diagram = [shape_with("sp1", [100.0, 100.0, 300.0, 200.0], r#"isExpanded="true""#), shape("x", [150.0, 150.0, 100.0, 80.0])];
    let o = placed("", r#"<bpmn:subProcess id="sp1"><bpmn:task id="x"/></bpmn:subProcess>"#, &diagram.concat());
    assert_eq!((o.master(o.of("sp1")), o.master(o.of("x"))), ("Expanded Sub-Process".to_owned(), "Task".to_owned()));
    assert!(o.of("x") > o.of("sp1"), "what is inside is in front of it");
}

#[test]
fn v7_a_call_says_what_it_calls() {
    let body = r#"<bpmn:globalUserTask id="g"/><bpmn:process id="p"><bpmn:callActivity id="c1"/><bpmn:callActivity id="c2" calledElement="g"/>
        <bpmn:callActivity id="c3" calledElement="p2"/><bpmn:callActivity id="c4" calledElement="o:x"/></bpmn:process><bpmn:process id="p2"/>"#;
    let o = open(&defs(body).replace("<bpmn:definitions ", r#"<bpmn:definitions xmlns:o="urn:other" "#));
    assert_eq!(["c1", "c2", "c3", "c4"].map(|of| o.master(o.of(of))), strings(["Call Activity"; 4]));
    let rows = ["BpmnActivityType", "BpmnTaskType"];
    assert_eq!((o.rows("c1", rows), o.rows("c2", rows)), (strings(["Task", "None"]), strings(["Task", "User"])));
    for of in ["c3", "c4"] {
        assert_eq!(o.rows(of, ["BpmnActivityType"]), ["Sub-Process"]);
    }
    assert_eq!(o.noted("bpmn_reference_unresolved").0, 0);
}

#[test]
fn v8_a_start_event_shows_what_starts_it() {
    let (message, signal) = ("<bpmn:messageEventDefinition/>", "<bpmn:signalEventDefinition/>");
    let o = open(&process(&format!(
        r#"<bpmn:startEvent id="s1"/><bpmn:startEvent id="s2">{message}</bpmn:startEvent>
        <bpmn:startEvent id="s3" isInterrupting="false"><bpmn:timerEventDefinition/></bpmn:startEvent><bpmn:startEvent id="s4"><bpmn:conditionalEventDefinition/></bpmn:startEvent>
        <bpmn:startEvent id="s5">{message}{signal}</bpmn:startEvent><bpmn:startEvent id="s6" parallelMultiple="true">{message}{signal}</bpmn:startEvent>
        <bpmn:startEvent id="s7"><bpmn:terminateEventDefinition/></bpmn:startEvent>"#
    )));
    let wanted = ["None", "Message", "Timer", "Conditional", "Multiple", "Parallel Multiple", "None"];
    for (at, trigger) in (1..).zip(wanted) {
        let kind = if at == 3 { "Start (Non-Interrupting)" } else { "Start" };
        assert_eq!(o.rows(&format!("s{at}"), ["BpmnEventType", "BpmnTriggerOrResult"]), [kind, trigger], "s{at}");
    }
    o.assert_noted("bpmn_event_definition_unsupported", 1, &["s7: Terminate"]);
}

/// The events, the last with the reference `reference`.
fn v9(reference: &str) -> Opened {
    open(&defs(&format!(
        r#"<bpmn:signal id="sig"/><bpmn:signalEventDefinition id="sd"/><bpmn:process id="p"><bpmn:task id="t"/>
        <bpmn:intermediateCatchEvent id="i1"><bpmn:timerEventDefinition/></bpmn:intermediateCatchEvent>
        <bpmn:intermediateThrowEvent id="i2"><bpmn:signalEventDefinition/></bpmn:intermediateThrowEvent>
        <bpmn:intermediateCatchEvent id="i3"><bpmn:linkEventDefinition/></bpmn:intermediateCatchEvent>
        <bpmn:boundaryEvent id="b1" attachedToRef="t" cancelActivity="false"><bpmn:messageEventDefinition/></bpmn:boundaryEvent>
        <bpmn:boundaryEvent id="b2" attachedToRef="t"><bpmn:errorEventDefinition/></bpmn:boundaryEvent>
        <bpmn:endEvent id="e1"><bpmn:terminateEventDefinition/></bpmn:endEvent><bpmn:endEvent id="e2"><bpmn:escalationEventDefinition/></bpmn:endEvent>
        <bpmn:endEvent id="e3"><bpmn:cancelEventDefinition/></bpmn:endEvent><bpmn:endEvent id="e4"><bpmn:compensateEventDefinition/></bpmn:endEvent>
        <bpmn:endEvent id="e5"><bpmn:eventDefinitionRef>{reference}</bpmn:eventDefinitionRef></bpmn:endEvent></bpmn:process>"#
    )))
}

#[test]
fn v9_an_event_says_where_it_is_and_what_it_is_for() {
    let o = v9("sd");
    for (of, kind, trigger) in [
        ("i1", "Intermediate", "Timer"),
        ("i2", "Intermediate (Throwing)", "Signal"),
        ("i3", "Intermediate", "Link"),
        ("b1", "Intermediate (Non-Interrupting)", "Message"),
        ("b2", "Intermediate", "Error"),
        ("e1", "End", "Terminate"),
        ("e2", "End", "Escalation"),
        ("e3", "End", "Cancel"),
        ("e4", "End", "Compensation"),
        ("e5", "End", "Signal"),
    ] {
        assert_eq!(o.rows(of, ["BpmnEventType", "BpmnTriggerOrResult"]), [kind, trigger], "{of}");
    }
    let [x, y, _, h] = o.nums("t", ["PinX", "PinY", "Width", "Height"]);
    assert_all_near("b1", &o.nums("b1", ["PinX", "PinY"]), &[x - 0.25, y - h / 2.0]);
    assert_all_near("b2", &o.nums("b2", ["PinX", "PinY"]), &[x + 0.25, y - h / 2.0]);
    o.assert_noted("bpmn_boundary_unattached", 2, &["b1", "b2"]);
}

#[test]
fn v40_an_event_whose_definition_is_not_there_has_no_mark() {
    let o = v9("nope");
    assert_eq!(o.rows("e5", ["BpmnTriggerOrResult"]), ["None"]);
    o.assert_noted("bpmn_reference_unresolved", 1, &["e5: eventDefinitionRef"]);
}

#[test]
#[expect(clippy::cast_precision_loss, reason = "the test's eight gateways are exact in f64")]
fn v10_each_gateway_is_of_its_kind() {
    let body = r#"<bpmn:exclusiveGateway id="g1"/><bpmn:exclusiveGateway id="g2"/><bpmn:inclusiveGateway id="g3"/><bpmn:parallelGateway id="g4"/>
        <bpmn:complexGateway id="g5"/><bpmn:eventBasedGateway id="g6"/><bpmn:eventBasedGateway id="g7" instantiate="true"/>
        <bpmn:eventBasedGateway id="g8" instantiate="true" eventGatewayType="Parallel"/>"#;
    let ids = ["g1", "g2", "g3", "g4", "g5", "g6", "g7", "g8"];
    let shown = ids.iter().enumerate().map(|(at, of)| {
        let more = if *of == "g2" { r#"isMarkerVisible="true""# } else { "" };
        shape_with(of, [at as f64 * 100.0, 0.0, 50.0, 50.0], more)
    });
    let o = placed("", body, &shown.collect::<String>());
    let wanted =
        ["Exclusive", "Exclusive", "Inclusive", "Parallel", "Complex", "Exclusive", "Exclusive Event (Instantiate)", "Parallel Event (Instantiate)"];
    assert_eq!(ids.map(|of| o.rows(of, ["BpmnGatewayType"])[0].clone()), strings(wanted));
    let rows = ["BpmnExclusiveType", "BpmnMarkerVisible"];
    assert_eq!(
        [o.rows("g1", rows), o.rows("g2", rows), o.rows("g6", rows)],
        [strings(["Data", "0"]), strings(["Data", "1"]), strings(["Event", "0"])]
    );
}

#[test]
fn v11_data_has_the_name_and_the_state_the_model_gives_it() {
    let o = placed(STORE, DATA, &boxes(&["in1", "dr", "sr"]));
    assert_eq!(["in1", "dr", "sr"].map(|of| o.master(o.of(of))), ["Data Object", "Data Object", "Data Store"]);
    assert_eq!(["in1", "dr", "sr"].map(|of| o.text(of)), ["Request", "Order\n[approved]", "CRM"]);
    assert_eq!(o.rows("dr", ["BpmnState", "BpmnCollection"]), ["approved", "1"]);
    assert_eq!(o.rows("in1", ["BpmnDataRole", "BpmnCollection"]), ["Input", "0"]);
}

#[test]
fn v12_data_goes_to_and_from_the_activity_that_uses_it() {
    let task = r#"<bpmn:task id="t"><bpmn:ioSpecification><bpmn:dataInput id="ti"/><bpmn:inputSet/><bpmn:outputSet/></bpmn:ioSpecification>
        <bpmn:dataInputAssociation id="a1"><bpmn:sourceRef>dr</bpmn:sourceRef><bpmn:targetRef>ti</bpmn:targetRef></bpmn:dataInputAssociation>
        <bpmn:dataOutputAssociation id="a2"><bpmn:targetRef>sr</bpmn:targetRef></bpmn:dataOutputAssociation></bpmn:task>"#;
    let edges = [edge("a1", &[(250.0, 40.0), (450.0, 40.0)]), edge("a2", &[(450.0, 60.0), (400.0, 60.0)])];
    let o = placed(STORE, &format!("{DATA}{task}"), &format!("{}{}", boxes(&["in1", "dr", "sr", "t"]), edges.concat()));
    for (of, from, to) in [("a1", "dr", "t"), ("a2", "t", "sr")] {
        assert_eq!((o.master(o.of(of)), o.ends(of)), ("Data Association".to_owned(), o.whole(from, to)));
        assert_eq!(o.rows(of, ["BpmnDirection"]), ["One"]);
    }
}

#[test]
fn v13_notes_and_groups_say_their_words() {
    let file = |category: &str, direction: &str| {
        placed(
            &format!(r#"<bpmn:category id="c" {category}><bpmn:categoryValue id="cv" value="Q1"/></bpmn:category>"#),
            &format!(
                r#"<bpmn:task id="t"/><bpmn:textAnnotation id="n"><bpmn:text>Check stock</bpmn:text></bpmn:textAnnotation>
                <bpmn:association id="as" sourceRef="n" targetRef="t" associationDirection="{direction}"/><bpmn:group id="gr" categoryValueRef="cv"/>"#
            ),
            &format!("{}{}", boxes(&["t", "n", "gr"]), edge("as", &[(150.0, 40.0), (100.0, 40.0)])),
        )
    };
    let o = file(r#"name="Review""#, "One");
    assert_eq!(["n", "as", "gr"].map(|of| o.master(o.of(of))), ["Text Annotation", "Association", "Group"]);
    assert_eq!((o.text("n"), o.rows("n", ["BpmnText"])), ("Check stock".to_owned(), strings(["Check stock"])));
    assert_eq!((o.ends("as"), o.rows("as", ["BpmnDirection"])), (o.whole("n", "t"), strings(["One"])));
    assert_eq!((o.text("gr"), o.rows("gr", ["BpmnCategoryRef"])), ("Review.Q1".to_owned(), strings(["Review.Q1"])));
    let o = file("", "both");
    assert_eq!((o.text("gr"), o.rows("as", ["BpmnDirection"])), ("Q1".to_owned(), strings(["Both"])));
}

#[test]
fn v14_a_flow_is_conditional_where_it_leaves_an_activity_and_default_where_its_source_says() {
    let condition = "<bpmn:conditionExpression>x &gt; 1</bpmn:conditionExpression>";
    let o = open(&process(&format!(
        r#"<bpmn:task id="a"/><bpmn:exclusiveGateway id="g" default="f2"/><bpmn:task id="b"/><bpmn:task id="c"/><bpmn:task id="d"/><bpmn:task id="e"/>
        <bpmn:task id="a2" default="f4"/><bpmn:sequenceFlow id="f0" sourceRef="a" targetRef="g"/>
        <bpmn:sequenceFlow id="f1" name="yes" sourceRef="g" targetRef="b">{condition}</bpmn:sequenceFlow><bpmn:sequenceFlow id="f2" sourceRef="g" targetRef="c"/>
        <bpmn:sequenceFlow id="f3" sourceRef="a2" targetRef="d">{condition}</bpmn:sequenceFlow><bpmn:sequenceFlow id="f4" sourceRef="a2" targetRef="e"/>"#
    )));
    let found = ["f0", "f1", "f2", "f3", "f4"].map(|of| o.rows(of, ["BpmnConditionType"])[0].clone());
    assert_eq!(found, ["None", "None", "Default", "Expression", "Default"]);
    assert_eq!(o.text("f1"), "yes");
    o.assert_noted("bpmn_expression_not_kept", 2, &["f1", "f3"]);
}
