use super::*;

/// The most that the model holds for a further shape of a figure and a size it has already.
const FURTHER_BYTES: u64 = 20_480;

fn process(body: &str) -> String {
    format!(r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL"><process id="p">{body}</process></definitions>"#)
}

fn drawn(text: &str) -> (Document, Imported) {
    read(text.as_bytes(), "models/Plan one.BPMN", 1 << 30).unwrap_or_else(|refusal| panic!("{refusal:?}"))
}

#[test]
fn a_model_is_told_by_the_end_of_its_name() {
    for yes in ["a.bpmn", "/x/y.BPMN", "C:\\a.b.Bpmn"] {
        assert!(is_named(yes) && is_ours(yes, b"<a/>") && !is_ours(yes, b"PK\x03\x04"), "{yes}");
        assert_eq!(crate::import::file_limit(yes, b""), Some(diacraft_bpmn::MAX_FILE_BYTES as u64));
    }
    for no in ["bpmn", ".bpmn", "a.bpmnx", "a.bpmn.xml", "", "a.drawio"] {
        assert!(!is_named(no), "{no}");
    }
}

#[test]
fn the_drawing_is_called_after_its_file_and_the_card_names_it() {
    let (doc, imported) = drawn(&process(r#"<task id="a"/>"#));
    assert_eq!((doc.title.as_ref(), imported.name.as_str()), ("Plan one", "Plan one.BPMN"));
}

#[test]
fn a_model_that_draws_nothing_is_the_drawing_a_person_starts_with() {
    let (doc, imported) = drawn(&process(""));
    assert_eq!((doc.pages.len(), doc.pages.get(0).unwrap().shapes.len()), (1, 0));
    assert!(imported.notes.iter().all(|note| note.class != class::LAYOUT_REFUSED), "{imported:?}");
}

#[test]
fn a_file_with_another_name_is_left_to_the_next_reader() {
    let text = process(r#"<task id="a"/>"#);
    assert!(read_unattended(text.as_bytes(), "a.xml").unwrap().is_none());
    assert!(read_unattended(b"PK\x03\x04", "a.bpmn").unwrap().is_none());
    assert!(read_unattended(text.as_bytes(), "a.bpmn").unwrap().is_some());
}

#[test]
fn a_refusal_says_the_file_and_the_trouble_in_the_words_for_it() {
    let refused = |text: &str| read_unattended(text.as_bytes(), "in/a.bpmn").unwrap_err();
    assert!(refused("<a>\n<b></a>").starts_with("a.bpmn is not a BPMN file DiaCraft can read: line 2: "), "{}", refused("<a>\n<b></a>"));
    assert_eq!(
        refused("<!DOCTYPE d><a/>"),
        "a.bpmn holds a document type or an entity declaration, which DiaCraft never reads, so it was not opened."
    );
    assert_eq!(refused("<a/>"), "a.bpmn is not a BPMN 2.0 model: its root is not a BPMN definitions element.");
    let many = refused(&process(&"<task/>".repeat(diacraft_bpmn::MAX_NODES + 1)));
    assert!(many.starts_with("a.bpmn is a BPMN model DiaCraft cannot read: ") && many.contains("5000"), "{many}");
}

#[test]
fn a_model_the_memory_left_cannot_hold_is_refused_in_words() {
    let text = process(&r#"<task id="a"/>"#.repeat(500));
    let refusal = read(text.as_bytes(), "a.bpmn", 4 << 20).unwrap_err();
    assert!(matches!(refusal.why, Why::File(ErrorKind::OutOfMemory, _)), "{refusal:?}");
    assert!(refusal.said(&HeldMemory::default(), 0).starts_with("a.bpmn is a BPMN model DiaCraft cannot read: "));
    let beside = HeldMemory { drawing: 700, stencils: 30, process: 900 };
    assert!(refusal.said(&beside, 0).contains("not enough memory beside what is open (bpmn_out_of_memory)"));
    assert!(matches!(refusal.problem(&beside), OpenProblem::OutOfMemory) && matches!(refusal.problem(&HeldMemory::default()), OpenProblem::TooBig));
}

/// What is charged for a drawing before it is made is at least what the model is counted to hold, for the shapes, the pools, the connectors, their texts and their paths.
#[test]
#[expect(clippy::cast_precision_loss, reason = "the test drawing's charged and held byte counts are small, exact in f64")]
fn the_charge_is_at_least_what_the_drawing_holds() {
    let repeat = |count: usize, one: &dyn Fn(usize) -> String| (0..count).map(one).collect::<String>();
    let word = "word ".repeat(400);
    let lanes = |count: usize| {
        let lanes = repeat(count, &|at| format!(r#"<lane id="l{at}" name="{word}"><flowNodeRef>t{at}</flowNodeRef></lane>"#));
        format!("<laneSet>{lanes}</laneSet>{}", repeat(count, &|at| format!(r#"<task id="t{at}"/>"#)))
    };
    let cases = [
        ("tasks", repeat(200, &|at| format!(r#"<userTask id="t{at}" name="Check {at}"/>"#))),
        (
            "marks",
            ["task", "manualTask", "userTask", "serviceTask", "sendTask", "receiveTask", "businessRuleTask"]
                .iter()
                .enumerate()
                .flat_map(|(kind, tag)| {
                    ["", "<standardLoopCharacteristics/>", "<multiInstanceLoopCharacteristics/>"]
                        .iter()
                        .enumerate()
                        .map(move |(of, body)| format!(r#"<{tag} id="t{kind}{of}" isForCompensation="{}">{body}</{tag}>"#, (kind + of) % 2 == 0))
                })
                .collect(),
        ),
        ("gateways", repeat(200, &|at| format!(r#"<complexGateway id="t{at}" name="Check {at}"/>"#))),
        ("events", repeat(200, &|at| format!(r#"<startEvent id="t{at}" name="Check {at}"><timerEventDefinition/></startEvent>"#))),
        ("data", repeat(200, &|at| format!(r#"<dataObjectReference id="t{at}" name="Check {at}"/>"#))),
        (
            "texts",
            repeat(50, &|at| {
                format!(r#"<scriptTask id="t{at}" name="{word}"><documentation>{word}</documentation><script>{word}</script></scriptTask>"#)
            }),
        ),
        (
            "flows",
            format!(
                r#"<task id="a"/><task id="b"/>{}"#,
                repeat(200, &|at| format!(r#"<sequenceFlow id="f{at}" name="{at}" sourceRef="a" targetRef="b"/>"#))
            ),
        ),
        ("sub-processes", repeat(200, &|at| format!(r#"<transaction id="t{at}" name="Check {at}"/>"#))),
        ("calls", repeat(200, &|at| format!(r#"<callActivity id="t{at}" name="Check {at}" calledElement="p"/>"#))),
        ("stores", repeat(200, &|at| format!(r#"<dataStoreReference id="t{at}" name="Check {at}"/>"#))),
        ("notes", repeat(200, &|at| format!(r#"<textAnnotation id="t{at}"><text>Check {at}</text></textAnnotation>"#))),
        ("lanes", lanes(100)),
        ("one lane", lanes(1)),
    ];
    let mut short = Vec::new();
    for (kind, body) in cases {
        let Drawing { pages, mut notes } = diacraft_bpmn::read(process(&body).as_bytes(), 1 << 30).unwrap();
        let mut meter = Meter { left: u64::MAX };
        let mut doc = Document::new_blank();
        let empty = diacraft_sheetxml::model::held_bytes_of([&doc], u64::MAX);
        build(&mut doc, 1, &pages[0], &mut meter, &mut notes).unwrap();
        let charged = u64::MAX - meter.left;
        let held = diacraft_sheetxml::model::held_bytes_of([&doc], u64::MAX) - empty;
        println!("{kind}: charged {charged}, held {held} ({:.2})", held as f64 / charged as f64);
        if charged < held {
            short.push(kind);
        }
    }
    assert!(short.is_empty(), "more is held than was charged for {short:?}");
}

/// A figure is a dozen shapes with the paths of all its marks, hidden ones too, which each of its shapes has the same: a further shape holds what is its own and no copy of them.
#[test]
fn a_further_shape_of_a_figure_holds_no_copy_of_the_paths_of_the_first() {
    let held = |tag: &str, count: usize| {
        let body: String = (0..count).map(|at| format!(r#"<{tag} id="t{at}" name="Check {at}"/>"#)).collect();
        diacraft_sheetxml::model::held_bytes_of([&drawn(&process(&body)).0], u64::MAX)
    };
    for tag in ["task", "userTask", "startEvent", "exclusiveGateway", "subProcess"] {
        let further = (held(tag, 101) - held(tag, 1)) / 100;
        println!("{tag}: {further} bytes for each further shape");
        assert!(further <= FURTHER_BYTES, "{tag}: {further} bytes for each further shape");
    }
}
