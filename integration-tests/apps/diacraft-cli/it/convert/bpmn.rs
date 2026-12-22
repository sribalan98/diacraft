//! BPMN models through the command line itself. The files are written here.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::{TempDir, cli, json_lines, s, text};

/// A word that stands wherever a file can hold a text of its own, and in no output.
const SECRET: &str = "Zebrafish";

const NOTES: [(&str, u64); 4] = [("bpmn_not_depicted", 1), ("bpmn_units_used", 1), ("bpmn_reference_unresolved", 1), ("bpmn_extension_ignored", 1)];

/// A model with one diagram, that loses something of three kinds that name their cases by a text of the file.
fn source() -> Vec<u8> {
    format!(
        r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:di="http://www.omg.org/spec/BPMN/20100524/DI" xmlns:dc="http://www.omg.org/spec/DD/20100524/DC" xmlns:o="urn:{SECRET}" targetNamespace="urn:t">
<process id="{SECRET}" o:mark="{SECRET}"><task id="{SECRET}.a" name="{SECRET}"/><task id="{SECRET}.b" name="B"/><sequenceFlow id="f" sourceRef="{SECRET}.a" targetRef="{SECRET}.none"/></process>
<di:BPMNDiagram><di:BPMNPlane bpmnElement="{SECRET}"><di:BPMNShape bpmnElement="{SECRET}.a"><dc:Bounds x="0" y="0" width="96" height="96"/></di:BPMNShape></di:BPMNPlane></di:BPMNDiagram>
</definitions>"#
    )
    .into_bytes()
}

fn run(command: &str, input: &std::path::Path, out: &std::path::Path) -> Value {
    let r = cli(&[command, s(input), "--out", s(out)], None);
    assert!(r.status.success(), "{}", text(&r.stderr));
    assert!(!text(&r.stdout).contains(SECRET) && !text(&r.stderr).contains(SECRET), "{}{}", text(&r.stdout), text(&r.stderr));
    json_lines(&r.stdout).remove(0)
}

fn counted(line: &Value) -> Vec<(&str, u64)> {
    let notes = line["imported"]["notes"].as_array().unwrap();
    assert!(notes.iter().all(|note| note["cases"] == json!([])), "{}", line["imported"]);
    notes.iter().map(|note| (note["class"].as_str().unwrap(), note["count"].as_u64().unwrap())).collect()
}

/// What the open left out is told by class and count, and never in words of the file: the output of a run over many files holds nothing of them.
#[test]
fn a_conversion_tells_what_was_left_out_and_no_text_of_the_file() {
    let d = TempDir::new("bpmn-convert");
    let bytes = source();
    let input = d.write("order.BPMN", &bytes);
    for extension in ["diacraft", "vsdx", "odg"] {
        let out = d.path(&format!("out.{extension}"));
        let line = run("convert", &input, &out);
        assert_eq!((&line["in"], &line["format"]), (&json!("bpmn"), &json!(extension)));
        assert_eq!(counted(&line), NOTES, "{extension}");
        let said = cli(&["convert", s(&input), "--out", s(&out)], None);
        assert!(text(&said.stderr).contains("1 element of the model that no diagram shows is not drawn."), "{}", text(&said.stderr));
        let mut session = Session::new();
        let opened = session.execute("file.open", &json!({"path": out})).unwrap();
        assert!(opened.get("imported").is_none());
        assert_eq!(session.document().unwrap().pages.get(0).unwrap().shapes.len(), 1);
    }
    assert_eq!(std::fs::read(input).unwrap(), bytes);
}

#[test]
fn a_model_is_drawn_as_a_picture() {
    let d = TempDir::new("bpmn-pictures");
    let input = d.write("order.bpmn", &source());
    for command in ["export", "convert"] {
        for extension in ["png", "svg", "pdf"] {
            let line = run(command, &input, &d.path(&format!("{command}.{extension}")));
            assert_eq!(counted(&line), NOTES, "{command} {extension}");
        }
    }
    assert_eq!(counted(&run("export", &input, &d.path("page.html"))), NOTES);
}

#[test]
fn a_file_that_is_no_model_is_refused_in_words_and_writes_nothing() {
    let d = TempDir::new("bpmn-refused");
    let input = d.write("a.bpmn", b"<html/>");
    for (command, out) in [("convert", "a.diacraft"), ("export", "a.png")] {
        let r = cli(&[command, s(&input), "--out", s(&d.path(out))], None);
        assert_eq!(r.status.code(), Some(1));
        assert!(text(&r.stderr).contains("BPMN"), "{}", text(&r.stderr));
        assert!(!d.path(out).exists());
    }
}
