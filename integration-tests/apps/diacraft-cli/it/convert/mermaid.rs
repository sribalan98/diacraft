//! Mermaid flowcharts through the command line itself. The files are written here.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::{TempDir, cli, json_lines, s, text};

/// A word that stands in every place of the text a person gives a name in.
const SECRET: &str = "Zanzibar";

const NOTES: [(&str, u64); 3] = [("mermaid_subgraphs_unframed", 1), ("mermaid_style_unsupported", 1), ("mermaid_click_ignored", 1)];

fn source() -> Vec<u8> {
    format!("flowchart LR\nsubgraph {SECRET}\n{SECRET}1[{SECRET}] --> B\nend\nclick B \"https://example.com/{SECRET}\"\nstyle B {SECRET}:1")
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
fn a_conversion_keeps_the_shapes_and_tells_what_was_left_out() {
    let d = TempDir::new("mermaid-convert");
    let bytes = source();
    let input = d.write("flow.MMD", &bytes);
    for extension in ["diacraft", "vsdx", "odg", "drawio"] {
        let out = d.path(&format!("out.{extension}"));
        let line = run("convert", &input, &out);
        assert_eq!((&line["in"], &line["format"]), (&json!("mermaid"), &json!(extension)));
        assert_eq!(counted(&line), NOTES, "{extension}");
        let mut session = Session::new();
        session.execute("file.open", &json!({"path": out})).unwrap();
        assert_eq!(session.document().unwrap().pages.get(0).unwrap().shapes.len(), 3, "{extension}");
    }
    assert_eq!(std::fs::read(input).unwrap(), bytes);
}

#[test]
fn a_flowchart_is_drawn_as_a_picture() {
    let d = TempDir::new("mermaid-pictures");
    let input = d.write("flow.mermaid", &source());
    for extension in ["png", "svg", "pdf", "html"] {
        let line = run("export", &input, &d.path(&format!("out.{extension}")));
        assert_eq!(counted(&line), NOTES, "{extension}");
    }
}

#[test]
fn a_text_that_is_not_read_is_refused_in_words_and_writes_nothing() {
    let d = TempDir::new("mermaid-refused");
    for (bytes, words) in [(b"gantt\ntitle A".as_slice(), "a.mmd is a Mermaid gantt diagram"), (b"graph\nA ->> B", "line 2")] {
        let input = d.write("a.mmd", bytes);
        for (command, out) in [("convert", "a.diacraft"), ("export", "a.png")] {
            let r = cli(&[command, s(&input), "--out", s(&d.path(out))], None);
            assert_eq!(r.status.code(), Some(1));
            assert!(text(&r.stderr).contains(words), "{}", text(&r.stderr));
            assert!(!d.path(out).exists());
        }
    }
}
