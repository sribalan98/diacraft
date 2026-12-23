use super::*;
use crate::model::{Condition, Direction, End, Form, Kind, LinkKind, Page, Place, Task, Trigger};
use crate::notes::class;

const HEAD: &str = r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:d="http://www.omg.org/spec/BPMN/20100524/DI"
    xmlns:c="http://www.omg.org/spec/DD/20100524/DC" xmlns:i="http://www.omg.org/spec/DD/20100524/DI" xmlns:t="urn:t" targetNamespace="urn:t">"#;

fn try_read(body: &str) -> Result<Drawing, Error> {
    read(format!("{HEAD}{body}</definitions>").as_bytes(), 1 << 30)
}

fn drawn(body: &str) -> Drawing {
    try_read(body).unwrap_or_else(|error| panic!("{error}"))
}

/// The count and the cases of `class`.
fn noted(drawing: &Drawing, class: &str) -> (u64, Vec<String>) {
    drawing.notes.get(class).map_or((0, Vec::new()), |noted| (noted.count, noted.cases.clone()))
}

fn only(drawing: &Drawing) -> &Page {
    assert_eq!(drawing.pages.len(), 1);
    &drawing.pages[0]
}

fn diagram(body: &str) -> String {
    format!(r#"<d:BPMNDiagram><d:BPMNPlane bpmnElement="p">{body}</d:BPMNPlane></d:BPMNDiagram>"#)
}

fn shape(of: &str, (x, y, width, height): (f64, f64, f64, f64)) -> String {
    format!(r#"<d:BPMNShape id="S_{of}" bpmnElement="{of}"><c:Bounds x="{x}" y="{y}" width="{width}" height="{height}"/></d:BPMNShape>"#)
}

#[test]
fn a_model_and_its_diagram_are_read_whatever_prefixes_the_file_uses() {
    let drawing = drawn(
        r#"<process id="p"><startEvent id="start"><timerEventDefinition/></startEvent>
        <userTask id="task" name="Inspect"><documentation>Original notes</documentation><documentation>and more</documentation></userTask>
        <sequenceFlow id="go" sourceRef="start" targetRef="task" name="Continue"/></process>
        <d:BPMNDiagram><d:BPMNPlane bpmnElement="p">
          <d:BPMNShape bpmnElement="start"><c:Bounds x="24" y="14" width="36" height="36"/></d:BPMNShape>
          <d:BPMNShape bpmnElement="task"><c:Bounds x="96" y="12" width="72" height="48"/></d:BPMNShape>
          <d:BPMNEdge bpmnElement="go"><i:waypoint x="60" y="32"/><i:waypoint x="96" y="32"/></d:BPMNEdge>
        </d:BPMNPlane></d:BPMNDiagram>"#,
    );
    let page = only(&drawing);
    assert!(matches!(page.nodes[0].kind, Kind::Event { trigger: Trigger::Timer, .. }));
    assert_eq!(page.nodes[1].label.documentation.as_ref(), "Original notes\nand more");
    let Place::At(frame) = page.nodes[1].place else { panic!("{:?}", page.nodes[1]) };
    assert_eq!(frame.size, (0.75, 0.5));
    assert_eq!((page.links[0].from, page.links[0].to, page.links[0].path.len()), (End::Node(0), End::Node(1), 2));
    let classes: Vec<_> = drawing.notes.iter().map(|(class, _)| class).collect();
    assert_eq!(classes, [class::UNITS_USED]);
}

#[test]
fn a_file_is_refused_for_what_is_wrong_with_it() {
    let refused = |text: &str| read(text.as_bytes(), 1 << 30).unwrap_err();
    for (text, kind) in [
        ("<definitions xmlns=\"urn:not-bpmn\"/>", ErrorKind::NotAModel),
        ("<definitions/>", ErrorKind::NotAModel),
        ("no markup", ErrorKind::NotXml),
        ("<a>\n<b></a>", ErrorKind::NotXml),
        ("<!DOCTYPE d [<!ENTITY a \"a\">]><d>&a;</d>", ErrorKind::DocumentType),
        ("<!DOCTYPE d SYSTEM \"http://example.invalid/x.dtd\"><d/>", ErrorKind::DocumentType),
        ("<?xml version=\"1.0\" encoding=\"ISO-8859-1\"?><d/>", ErrorKind::NotXml),
    ] {
        assert_eq!(refused(text).kind, kind, "{text}");
    }
    assert_eq!(refused("<a>\n<b></a>").line, Some(2));
    let utf16: Vec<u8> = "<a/>".encode_utf16().flat_map(u16::to_le_bytes).collect();
    let error = read(&[&[0xFF, 0xFE], utf16.as_slice()].concat(), 1 << 30).unwrap_err();
    assert!(error.kind == ErrorKind::NotXml && error.words.contains("UTF-8"), "{error}");
    assert!(read(&[&[0xEF, 0xBB, 0xBF], format!("{HEAD}</definitions>").as_bytes()].concat(), 1 << 30).is_ok(), "a byte order mark");
}

/// The line a refusal names is the line the person's editor shows: XML ends a line at a line feed, at a carriage return and a line feed, and at a carriage return alone
/// (Extensible Markup Language 1.0, 2.11), as the DOT reader counts them.
#[test]
fn a_refusal_names_its_line_whatever_ends_the_lines() {
    let refused = |text: &str| read(text.as_bytes(), 1 << 30).unwrap_err();
    for ending in ["\n", "\r\n", "\r"] {
        let text = format!("<a>{ending}<c/>{ending}<b></a>");
        assert_eq!(refused(&text).line, Some(3), "lines ended by {ending:?}");
    }
}

/// A byte order mark is no line of its own: it does not move the line a refusal names.
#[test]
fn a_byte_order_mark_does_not_move_the_line_a_refusal_names() {
    let marked = [&[0xEF, 0xBB, 0xBF], "<a>\n\n\n</b>".as_bytes()].concat();
    assert_eq!(read(&marked, 1 << 30).unwrap_err().line, Some(4));
}

#[test]
fn depth_memory_and_size_have_limits() {
    let deep = format!("{}{}", "<process>".repeat(200), "</process>".repeat(200));
    let error = try_read(&deep).unwrap_err();
    assert!(error.kind == ErrorKind::TooLarge && error.words.contains("levels deep"), "{error}");
    let many = format!("<process id=\"p\">{}</process>", "<task/>".repeat(400));
    let text = format!("{HEAD}{many}</definitions>");
    assert_eq!(read(text.as_bytes(), 64 << 10).unwrap_err().kind, ErrorKind::OutOfMemory);
    let long = vec![b' '; MAX_FILE_BYTES + 1];
    assert!(read(&long, 1 << 30).unwrap_err().words.contains("too large"));
}

#[test]
fn a_name_with_another_files_prefix_is_not_a_task_of_this_file() {
    let drawing = drawn(
        r#"<process id="p"><task id="a"/><task id="b"/><sequenceFlow id="good" sourceRef="t:a" targetRef="b"/>
        <sequenceFlow id="external" xmlns:v="urn:vendor" sourceRef="v:a" targetRef="b"/><sequenceFlow id="none" sourceRef="a"/>
        <extensionElements><task id="hidden"/></extensionElements></process>"#,
    );
    let page = only(&drawing);
    assert_eq!((page.nodes.len(), page.links.len()), (2, 1));
    assert_eq!(page.links[0].label.id.as_ref(), "good");
    assert_eq!(noted(&drawing, class::REFERENCE_UNRESOLVED), (2, vec!["external: sourceRef".to_owned(), "none: targetRef".to_owned()]));
}

#[test]
fn the_data_of_an_activity_is_drawn_to_the_activity() {
    let drawing = drawn(
        r#"<process id="p"><dataObjectReference id="sample"/><dataStoreReference id="archive"/><dataObjectReference id="other"/>
        <userTask id="inspect">
          <ioSpecification><dataInput id="samplePort"/><dataOutput id="reportPort"/></ioSpecification>
          <dataInputAssociation id="take"><sourceRef xmlns:q="urn:t">q:sample</sourceRef><sourceRef>other</sourceRef><targetRef>samplePort</targetRef></dataInputAssociation>
          <dataOutputAssociation id="store"><sourceRef>reportPort</sourceRef><targetRef>archive</targetRef></dataOutputAssociation>
          <dataInputAssociation id="nothing"/>
        </userTask></process>"#,
    );
    let page = only(&drawing);
    assert_eq!(page.nodes.len(), 4, "the ports of an activity are no shapes");
    let links: Vec<_> = page.links.iter().map(|link| (link.label.id.as_ref(), link.from, link.to)).collect();
    assert_eq!(links, [("take", End::Node(0), End::Node(3)), ("store", End::Node(3), End::Node(1))]);
    assert_eq!(noted(&drawing, class::DATA_ASSOCIATION_EXTRA_SOURCES), (1, vec!["take".to_owned()]));
    assert_eq!(noted(&drawing, class::NOT_DEPICTED), (1, vec!["nothing".to_owned()]));
}

#[test]
fn events_find_definitions_that_come_later_and_tell_one_from_all() {
    let drawing = drawn(
        r#"<process id="p"><startEvent id="single"><eventDefinitionRef>timer</eventDefinitionRef></startEvent>
        <intermediateCatchEvent id="all" parallelMultiple="1"><timerEventDefinition/><signalEventDefinition/></intermediateCatchEvent>
        <intermediateCatchEvent id="any"><timerEventDefinition/><eventDefinitionRef>t:timer</eventDefinitionRef></intermediateCatchEvent>
        <endEvent id="lost"><eventDefinitionRef>single</eventDefinitionRef></endEvent></process><timerEventDefinition id="timer"/>"#,
    );
    let triggers: Vec<_> =
        only(&drawing).nodes.iter().map(|node| if let Kind::Event { trigger, .. } = node.kind { trigger } else { panic!() }).collect();
    assert_eq!(triggers, [Trigger::Timer, Trigger::ParallelMultiple, Trigger::Multiple, Trigger::None]);
    assert_eq!(noted(&drawing, class::REFERENCE_UNRESOLVED), (1, vec!["lost: eventDefinitionRef".to_owned()]));
}

#[test]
fn expressions_with_no_place_in_the_drawing_are_counted_where_they_say_something() {
    let drawing = drawn(
        r#"<process id="p"><task id="t"><multiInstanceLoopCharacteristics><loopCardinality>3</loopCardinality><completionCondition>done</completionCondition>
        <loopDataInputRef>x</loopDataInputRef></multiInstanceLoopCharacteristics></task>
        <task id="u"><standardLoopCharacteristics><loopCondition>again</loopCondition></standardLoopCharacteristics></task>
        <task id="v"><standardLoopCharacteristics><loopCondition> </loopCondition></standardLoopCharacteristics></task>
        <adHocSubProcess id="w"><completionCondition>all</completionCondition></adHocSubProcess>
        <sequenceFlow id="f" sourceRef="t" targetRef="u"><conditionExpression/></sequenceFlow></process>"#,
    );
    let cases = ["t: loopCardinality", "t: completionCondition", "u: loopCondition", "w: completionCondition"];
    assert_eq!(noted(&drawing, class::EXPRESSION_NOT_KEPT), (4, cases.map(str::to_owned).to_vec()));
    assert_eq!(only(&drawing).links[0].kind, LinkKind::Sequence(Condition::Expression), "a condition with no text is one all the same");
}

#[test]
fn what_no_row_reads_is_counted_by_its_name_and_the_plumbing_is_not() {
    let drawing = drawn(
        r#"<itemDefinition id="i"/><signal id="s"/><relationship/><conversationFlow/><process id="p" name="P"><documentation>Why</documentation>
        <task id="a"><incoming>f</incoming><property id="x"/><rendering/><performer/></task><choreographyTask id="c"/><choreographyTask id="e"/></process>"#,
    );
    assert_eq!(noted(&drawing, class::ELEMENT_UNSUPPORTED), (4, ["conversationFlow", "rendering", "choreographyTask"].map(str::to_owned).to_vec()));
    assert_eq!(noted(&drawing, class::NOT_CARRIED), (1, vec!["p: documentation".to_owned()]));
}

#[test]
fn a_call_shows_the_kind_of_what_it_calls() {
    let drawing = drawn(
        r#"<globalScriptTask id="g"/><process id="p"><callActivity id="a" calledElement="t:g"/><callActivity id="b"/><callActivity id="c" calledElement="q"/>
        <callActivity id="d" calledElement="nowhere"/></process><process id="q"/>"#,
    );
    let forms: Vec<_> =
        only(&drawing).nodes.iter().map(|node| if let Kind::Activity { form, .. } = &node.kind { form.clone() } else { panic!() }).collect();
    assert_eq!(forms, [Form::CallOfTask(Task::Script), Form::CallOfTask(Task::Plain), Form::CallOfProcess, Form::CallOfProcess]);
    assert_eq!(noted(&drawing, class::REFERENCE_UNRESOLVED).0, 0);
}

#[test]
fn an_edge_is_drawn_between_what_it_says_itself_first() {
    let body = format!(
        r#"<process id="p"><task id="a"/><task id="b"/><task id="e"/><sequenceFlow id="f" sourceRef="a" targetRef="b"/><association id="g" sourceRef="e" targetRef="f"/></process>{}"#,
        diagram(&format!(
            r#"{}{}{}<d:BPMNEdge id="E_f" bpmnElement="f" sourceElement="S_e" targetElement="S_none"><i:waypoint x="0" y="0"/><i:waypoint x="9" y="9"/></d:BPMNEdge>
            <d:BPMNEdge id="E_g" bpmnElement="g"><i:waypoint x="0" y="0"/><i:waypoint x="5" y="5"/></d:BPMNEdge>
            <d:BPMNEdge id="E_n" sourceElement="S_a" targetElement="E_f"><i:waypoint x="0" y="0"/><i:waypoint x="5" y="5"/></d:BPMNEdge>"#,
            shape("a", (0.0, 0.0, 9.0, 9.0)),
            shape("b", (20.0, 0.0, 9.0, 9.0)),
            shape("e", (40.0, 0.0, 9.0, 9.0)),
        ))
    );
    let drawing = drawn(&body);
    let links: Vec<_> = only(&drawing).links.iter().map(|link| (link.from, link.to)).collect();
    assert_eq!(links, [(End::Node(2), End::Node(1)), (End::Node(2), End::Free)]);
    assert_eq!(noted(&drawing, class::DI_UNRESOLVED), (1, vec!["E_f".to_owned()]));
    assert_eq!(noted(&drawing, class::END_UNGLUED), (1, vec!["g".to_owned()]));
    assert_eq!(noted(&drawing, class::NOT_CARRIED), (1, vec!["data association to a sequence flow".to_owned()]));
}

#[test]
fn a_boundary_event_listed_before_its_activity_is_in_front_of_it() {
    let boxed = |of: &str| shape(of, (0.0, 0.0, 9.0, 9.0));
    let body = format!(
        r#"<process id="p"><boundaryEvent id="b" attachedToRef="t"/><task id="t"/><task id="u"/></process>{}"#,
        diagram(&format!("{}{}{}", boxed("b"), boxed("t"), boxed("u")))
    );
    let drawing = drawn(&body);
    let ids: Vec<_> = only(&drawing).nodes.iter().map(|node| node.label.id.as_ref()).collect();
    assert_eq!(ids, ["t", "b", "u"]);
    assert_eq!(noted(&drawing, class::BOUNDARY_UNATTACHED), (1, vec!["b".to_owned()]));
}

#[test]
fn pages_past_the_limit_are_counted_by_name_and_their_elements_are_not_missing() {
    let one = |at: usize| format!(r#"<d:BPMNDiagram name=" D{at} "><d:BPMNPlane>{}</d:BPMNPlane></d:BPMNDiagram>"#, shape("a", (0.0, 0.0, 9.0, 9.0)));
    let body = format!(
        r#"<process id="p"><task id="a"/><task id="b"/></process>{}<d:BPMNDiagram name="last"><d:BPMNPlane>{}</d:BPMNPlane></d:BPMNDiagram>"#,
        (0..MAX_PAGES).map(one).collect::<String>(),
        shape("b", (0.0, 0.0, 9.0, 9.0))
    );
    let drawing = drawn(&body);
    assert_eq!((drawing.pages.len(), drawing.pages[0].name.as_str()), (MAX_PAGES, "D0"));
    assert_eq!(noted(&drawing, class::DIAGRAMS_DROPPED), (1, vec!["last".to_owned()]));
    assert_eq!(noted(&drawing, class::NOT_DEPICTED).0, 0);
}

#[test]
fn a_path_is_read_up_to_its_limit_and_a_bad_point_is_left_out() {
    let edge = |points: String| {
        let shapes = format!("{}{}", shape("a", (0.0, 0.0, 9.0, 9.0)), shape("b", (20.0, 0.0, 9.0, 9.0)));
        let flow = r#"<process id="p"><task id="a"/><task id="b"/><sequenceFlow id="f" sourceRef="a" targetRef="b"/></process>"#;
        drawn(&format!("{flow}{}", diagram(&format!(r#"{shapes}<d:BPMNEdge bpmnElement="f">{points}</d:BPMNEdge>"#))))
    };
    let point = r#"<i:waypoint x="1" y="1"/>"#;
    for (points, kept, count) in [
        (point.repeat(2), 2, 0),
        (point.to_owned(), 0, 1),
        (point.repeat(MAX_WAYPOINTS_EACH), MAX_WAYPOINTS_EACH, 0),
        (point.repeat(MAX_WAYPOINTS_EACH + 1), 0, 1),
        (format!(r#"{point}<i:waypoint x="inf" y="1"/>{point}"#), 2, 1),
        (format!(r#"{point}<i:waypoint x="1e7" y="1"/>"#), 0, 1),
    ] {
        let drawing = edge(points);
        assert_eq!((only(&drawing).links[0].path.len(), noted(&drawing, class::EDGE_PATH_INVALID).0), (kept, count));
    }
}

#[test]
fn associations_point_the_way_their_word_says_in_any_case() {
    let one = |at: usize, word: &str| format!(r#"<association id="a{at}" sourceRef="n" targetRef="t" associationDirection="{word}"/>"#);
    let words = ["One", "both", "NONE", "sideways"];
    let body = words.iter().enumerate().map(|(at, word)| one(at, word)).collect::<String>();
    let drawing = drawn(&format!(r#"<process id="p"><task id="t"/><textAnnotation id="n"><text>Look</text></textAnnotation>{body}</process>"#));
    let page = only(&drawing);
    let kinds: Vec<_> = page.links.iter().map(|link| link.kind).collect();
    assert_eq!(kinds, [Direction::One, Direction::Both, Direction::None, Direction::None].map(LinkKind::Association));
    assert_eq!(page.nodes[1].label.text.as_ref(), "Look");
}

#[test]
fn lanes_that_hold_lanes_give_way_to_the_innermost() {
    let set = |inner: &str| format!(r#"<childLaneSet>{inner}</childLaneSet>"#);
    let nested = (0..20).fold(r#"<lane id="in"/>"#.to_owned(), |inner, at| format!(r#"<lane id="l{at}">{}</lane>"#, set(&inner)));
    let error = try_read(&format!(r#"<process id="p"><laneSet>{nested}</laneSet></process>"#)).unwrap_err();
    assert!(error.words.contains("lanes are nested"), "{error}");
    let drawing = drawn(
        r#"<process id="p"><laneSet><lane id="a"><childLaneSet/></lane><lane id="b" name="B"><childLaneSet><lane id="c"/><lane id="d"/></childLaneSet></lane></laneSet>
        <laneSet id="more"><lane id="e"/></laneSet></process>"#,
    );
    let ids: Vec<_> = only(&drawing).pools[0].lanes.iter().map(|lane| lane.label.id.as_ref()).collect();
    assert_eq!(ids, ["a", "c", "d"]);
    assert_eq!(noted(&drawing, class::LANE_NESTING_FLATTENED), (1, vec!["B".to_owned()]));
    assert_eq!(noted(&drawing, class::LANE_SETS_EXTRA), (1, vec!["p".to_owned()]));
    assert_eq!(noted(&drawing, class::POOL_ADDED), (1, vec!["p".to_owned()]));
}

/// The rank of each step of the one process `body` is, by its id.
fn ranks_of(body: &str) -> Vec<(String, usize)> {
    let drawing = drawn(&format!(r#"<process id="p">{body}</process>"#));
    let page = only(&drawing);
    page.areas[0].steps.iter().map(|step| (page.nodes[step.node].label.id.to_string(), step.rank)).collect()
}

fn flow(id: &str, from: &str, to: &str) -> String {
    format!(r#"<sequenceFlow id="{id}" sourceRef="{from}" targetRef="{to}"/>"#)
}

/// What an event on the edge of an activity leads to is ranked after the activity, and the event itself has no place.
#[test]
fn a_flow_from_an_event_on_an_activity_counts_as_one_from_the_activity() {
    let steps = |attached: &str| {
        format!(
            r#"<startEvent id="s"/><task id="a"/><task id="b"/><task id="c"/><task id="d"/><boundaryEvent id="late" attachedToRef="{attached}"/>"#
        )
    };
    let chain = [flow("f1", "s", "a"), flow("f2", "a", "b")].concat();
    let ranks = |wanted: &[(&str, usize)]| wanted.iter().map(|(id, rank)| ((*id).to_owned(), *rank)).collect::<Vec<_>>();
    let after = format!("{}{chain}{}{}", steps("b"), flow("f3", "late", "c"), flow("f4", "c", "d"));
    assert_eq!(ranks_of(&after), ranks(&[("s", 0), ("a", 1), ("b", 2), ("c", 3), ("d", 4)]));
    // Back to the activity itself, at once and by way of another step: each closes a cycle and is left out.
    let again = format!("{}{chain}{}{}{}", steps("b"), flow("f3", "late", "b"), flow("f4", "late", "c"), flow("f5", "c", "b"));
    assert_eq!(ranks_of(&again), ranks(&[("s", 0), ("a", 1), ("b", 2), ("c", 3), ("d", 0)]));
    // The activity it names is not there: the event is a step, and the flow its own.
    let lost = format!("{}{chain}{}", steps("nothing"), flow("f3", "late", "c"));
    assert_eq!(ranks_of(&lost), ranks(&[("s", 0), ("a", 1), ("b", 2), ("c", 1), ("d", 0), ("late", 0)]));
}

/// The flow has the place of the activity's own in the file, which is what says which flow of a cycle is left out.
#[test]
fn a_flow_from_an_event_is_walked_where_the_file_has_it() {
    let steps = r#"<task id="b"/><task id="c"/><task id="d"/><boundaryEvent id="late" attachedToRef="b"/>"#;
    let (by_event, own) = (flow("f1", "late", "c"), flow("f2", "b", "d"));
    let cycle = [flow("f3", "c", "d"), flow("f4", "d", "c")].concat();
    let rank = |found: &[(String, usize)], id: &str| found.iter().find(|(of, _)| of == id).unwrap().1;
    let first = ranks_of(&format!("{steps}{by_event}{own}{cycle}"));
    assert_eq!((rank(&first, "c"), rank(&first, "d")), (1, 2));
    let last = ranks_of(&format!("{steps}{own}{by_event}{cycle}"));
    assert_eq!((rank(&last, "c"), rank(&last, "d")), (2, 1));
}

/// What shows more pools than a drawing may hold is refused while its shapes are sorted: what is in a pool is looked for pool by pool, so a file of a hundred thousand would take long to refuse.
#[test]
fn a_diagram_of_too_many_pools_is_refused_at_the_first_too_many() {
    let tasks: String = (0..=MAX_NODES).map(|at| format!(r#"<task id="t{at}"/>"#)).collect();
    let many_tasks: String = (0..=MAX_NODES).map(|at| format!(r#"<d:BPMNShape bpmnElement="t{at}"/>"#)).collect();
    let pools = |make: fn(usize) -> String| (0..=MAX_POOLS).map(make).collect::<String>();
    let participants = pools(|at| format!(r#"<participant id="o{at}"/>"#));
    let lanes = pools(|at| format!(r#"<process id="q{at}"><laneSet><lane id="o{at}"/></laneSet></process>"#));
    let shapes = pools(|at| format!(r#"<d:BPMNShape bpmnElement="o{at}"/>"#));
    for owners in [format!("<collaboration>{participants}</collaboration>"), lanes] {
        let file = format!(r#"<process id="p">{tasks}</process>{owners}{}"#, diagram(&format!("{shapes}{many_tasks}")));
        let error = try_read(&file).unwrap_err();
        assert_eq!((error.kind, error.words.as_str()), (ErrorKind::TooLarge, "the drawing would hold more than 256 pools"));
    }
}

/// The pools of the participants and those round the lanes of other processes count together, over all pages.
#[test]
fn as_many_pools_as_a_drawing_may_hold_are_read() {
    let half = MAX_POOLS / 2;
    let participants: String = (0..half).map(|at| format!(r#"<participant id="o{at}" processRef="q{at}"/>"#)).collect();
    let processes: String = (0..MAX_POOLS).map(|at| format!(r#"<process id="q{at}"><laneSet><lane id="l{at}"/></laneSet></process>"#)).collect();
    let shown = |of: &str, places: std::ops::Range<usize>| places.map(|at| format!(r#"<d:BPMNShape bpmnElement="{of}{at}"/>"#)).collect::<String>();
    let model = format!("<collaboration>{participants}</collaboration>{processes}");
    let all = format!("{}{}", shown("o", 0..half), shown("l", 0..MAX_POOLS));
    assert_eq!(only(&drawn(&format!("{model}{}", diagram(&all)))).pools.len(), MAX_POOLS);
    let error = try_read(&format!("{model}{}{}", diagram(&all), diagram(&shown("l", 0..1)))).unwrap_err();
    assert_eq!(error.words, "the drawing would hold more than 256 pools");
}

/// The flows of a file stand in any order and in any process. Each counts for the process that both its ends are in, and one between two processes for none.
#[test]
fn the_steps_of_a_process_are_ranked_by_its_own_flows() {
    let process = |id: &str, flows: &str| format!(r#"<process id="{id}"><task id="{id}1"/><task id="{id}2"/><task id="{id}3"/>{flows}</process>"#);
    let first = process("a", &[flow("f1", "b1", "b2"), flow("f2", "a2", "a3"), flow("f3", "b3", "a2")].concat());
    let second = process("b", &[flow("f4", "a1", "a2"), flow("f5", "b2", "b3"), flow("f6", "a3", "b1")].concat());
    let drawing = drawn(&format!("{first}{second}"));
    let page = only(&drawing);
    let ranks: Vec<Vec<usize>> = page.areas.iter().map(|area| area.steps.iter().map(|step| step.rank).collect()).collect();
    assert_eq!(ranks, [[0, 1, 2], [0, 1, 2]]);
    assert_eq!(page.links.len(), 6);
}
