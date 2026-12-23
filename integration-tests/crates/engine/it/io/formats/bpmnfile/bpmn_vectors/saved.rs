//! The drawing of a model saved in each format DiaCraft writes and opened again: the shapes that hold equal members say what they said, each its own Shape Data and its own marks.

use diacraft_doc::SectionKey;

use super::*;

/// Shapes of one figure and size beside each other, some alike and some with other marks, and a task of a size of its own.
const BODY: &str = r#"<bpmn:userTask id="u1" name="Check"/><bpmn:userTask id="u2" name="Check"/><bpmn:serviceTask id="v" name="Bill"/><bpmn:task id="n" name="Rest"/>
    <bpmn:userTask id="l"><bpmn:standardLoopCharacteristics/></bpmn:userTask><bpmn:task id="c" isForCompensation="true"/><bpmn:task id="w" name="Wide"/>
    <bpmn:startEvent id="s"/><bpmn:startEvent id="t"><bpmn:timerEventDefinition/></bpmn:startEvent><bpmn:exclusiveGateway id="x"/><bpmn:parallelGateway id="p2"/>
    <bpmn:sequenceFlow id="f" sourceRef="u1" targetRef="u2" name="next"/>"#;

const SHAPES: [&str; 11] = ["u1", "u2", "v", "n", "l", "c", "w", "s", "t", "x", "p2"];

const ROWS: [&str; 7] = ["BpmnId", "BpmnName", "BpmnTaskType", "BpmnLoopType", "BpmnIsForCompensation", "BpmnTriggerOrResult", "BpmnGatewayType"];

/// Shapes that say or show other things than each other.
const UNLIKE: [(&str, &str); 6] = [("u1", "n"), ("u1", "v"), ("u1", "l"), ("n", "c"), ("s", "t"), ("x", "p2")];

type Said = (Vec<String>, Vec<(usize, u32)>, String);

/// The model with a place for each of its shapes and for its flow.
fn model() -> String {
    let mut placed = String::new();
    for (at, of) in (0_u32..).zip(SHAPES) {
        let size = match of {
            "w" => (160.0, 80.0),
            "s" | "t" => (36.0, 36.0),
            "x" | "p2" => (50.0, 50.0),
            _ => (100.0, 80.0),
        };
        placed += &shape(of, [f64::from(at % 4) * 200.0, f64::from(at / 4) * 150.0, size.0, size.1]);
    }
    placed += &edge("f", &[(100.0, 40.0), (200.0, 40.0)]);
    defs(&format!(r#"<bpmn:process id="p">{BODY}</bpmn:process>{}"#, diagram(&placed)))
}

/// The members of `shape` at every depth, in the order of the file.
fn members<'a>(shape: &'a Shape, into: &mut Vec<&'a Shape>) {
    for member in &shape.children {
        into.push(member);
        members(member, into);
    }
}

/// Which paths of the shape of `of` are shown, by the member that has each and its place in the member.
fn shown(o: &Opened, of: &str) -> Vec<(usize, u32)> {
    let mut all = vec![o.shape(o.of(of))];
    members(o.shape(o.of(of)), &mut all);
    let mut shown = Vec::new();
    for (at, member) in all.iter().enumerate() {
        for ix in (0..).take_while(|ix| member.sheet.section(&SectionKey::new("Geometry", Some(*ix))).is_some()) {
            let hidden = o.cell(member.id, &CellAddr::in_section("Geometry", Some(ix), "NoShow"));
            if !hidden.parse::<f64>().is_ok_and(|hidden| hidden != 0.0) {
                shown.push((at, ix));
            }
        }
    }
    shown
}

fn said(o: &Opened) -> Vec<Said> {
    SHAPES.iter().map(|of| (o.rows(of, ROWS).to_vec(), shown(o, of), o.text(of))).collect()
}

/// The model opened, saved as a file with the ending `extension`, and that file opened.
fn saved(extension: &str) -> (Opened, Opened) {
    let mut o = open(&model());
    let dir = Dir::new();
    let path = dir.path(&format!("saved.{extension}"));
    run(&mut o.s, "file.save_as", json!({"path": path, "force": true}));
    let mut s = Session::isolated();
    let result = run(&mut s, "file.open", json!({"path": path}));
    (o, Opened { s, result, _dir: dir })
}

fn stays(extension: &str) {
    let (o, again) = saved(extension);
    let before = said(&o);
    let of = |id: &str| SHAPES.iter().position(|of| *of == id).unwrap();
    assert_eq!(before[of("u1")].1, before[of("u2")].1, "two tasks alike show the same marks");
    for (one, other) in UNLIKE {
        assert_ne!(before[of(one)].1, before[of(other)].1, "{one} and {other} show other marks");
    }
    for ((id, before), after) in SHAPES.iter().zip(&before).zip(said(&again)) {
        assert_eq!(after, *before, "{id} in {extension}");
    }
    assert_eq!((o.connectors(), again.connectors()), (1, 1));
}

#[test]
fn a_model_saved_as_a_diacraft_file_keeps_its_data_and_marks() {
    stays("diacraft");
}

#[test]
fn a_model_saved_as_a_vsdx_file_keeps_its_data_and_marks() {
    stays("vsdx");
}

#[test]
fn a_model_saved_as_an_odg_file_keeps_its_data_and_marks() {
    stays("odg");
}

/// A draw.io file holds no hidden path and calls each row of the Shape Data by its label, so the shapes in it are told by those and by what each of their members draws.
#[test]
fn a_model_saved_as_a_drawio_file_keeps_its_data_and_marks() {
    let (o, again) = saved("drawio");
    let shape_of =
        |id: &str| again.page_shapes(0).into_iter().find(|shape| again.data(shape.id, "Id") == id).unwrap_or_else(|| panic!("no shape is of {id}"));
    let drawn = |id: &str| {
        let mut all = Vec::new();
        members(shape_of(id), &mut all);
        let look = |member: &&Shape| {
            (
                ["LinePattern", "FillPattern"].map(|cell| again.cell(member.id, &CellAddr::direct(cell))),
                format!("{:?}", member.sheet.section(&SectionKey::new("Geometry", Some(0)))),
            )
        };
        all.iter().map(look).collect::<Vec<_>>()
    };
    for id in SHAPES {
        let shape = shape_of(id).id;
        let words = o.rows(id, ROWS);
        for (row, before) in ROWS.iter().zip(words) {
            // A yes or no is written as a word.
            let before = if *row == "BpmnIsForCompensation" { before.replace('0', "FALSE").replace('1', "TRUE") } else { before };
            assert_eq!(again.data(shape, row.trim_start_matches("Bpmn")), before, "{row} of {id}");
        }
    }
    assert_eq!(drawn("u1"), drawn("u2"), "two tasks alike show the same marks");
    for (one, other) in UNLIKE {
        assert_ne!(drawn(one), drawn(other), "{one} and {other} show other marks");
    }
    assert_eq!((o.connectors(), again.connectors()), (1, 1));
}
