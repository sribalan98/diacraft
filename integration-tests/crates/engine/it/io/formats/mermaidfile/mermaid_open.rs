//! Mermaid flowcharts open as new drawings and paste as shapes, through the commands a person uses.

use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_engine::external::{self, Content, External, Kind, Read};
use serde_json::{Value, json};

use crate::draw::shapes::edit::doc;
use crate::io::clipboard::external_paste::cf_html;
use crate::io::formats::drawiofile::drawio_paste::{paste, shapes_of, words_of};
use crate::support::native_common::{Dir, pinned};
use crate::{blank_session, run, snapshot};

/// The words `bytes` as the file `name` are refused in. The drawing that was open stays as it is.
fn refused(name: &str, bytes: &[u8]) -> String {
    let dir = Dir::new();
    let path = dir.write(name, bytes);
    let mut s = pinned();
    let before = s.document().unwrap().clone();
    let error = s.execute("file.open", &json!({"path": path})).unwrap_err();
    assert_eq!(s.document(), Some(&before), "{error}");
    error.to_string()
}

#[test]
fn mermaid_source_pastes_as_shapes_and_a_glued_connector() {
    for source in ["flowchart LR\nA[Start] --> B{Decide}", "flowchart LR; \r\nA[Start] --> B{Decide}"] {
        let content = shapes_of(Kind::Text, source.as_bytes());
        let mut s = blank_session();
        let ids = paste(&mut s, &content, json!({"page": 1}));
        assert_eq!(ids.len(), 3);
        let drawing = doc(&s);
        assert!(ids.iter().any(|&id| words_of(drawing, 1, id) == "Decide"));
        assert!(!drawing.page(1).unwrap().connects.is_empty());
    }
}

#[test]
fn mermaid_import_opens_as_a_new_editable_drawing_and_refusal_keeps_it() {
    let dir = Dir::new();
    let mut s = pinned();
    let path = dir.path("flow.mmd");
    let source = b"flowchart TD\nA[Start] --> B[End]";
    std::fs::write(&path, source).unwrap();
    let opened = run(&mut s, "file.open", json!({"path": path}));
    assert_eq!(opened["file"]["variant"], "mermaid");
    assert_eq!(run(&mut s, "file.status", json!({}))["has_file"], false);
    assert_eq!(s.document().unwrap().page(1).unwrap().shapes.len(), 3);
    assert_eq!(std::fs::read(&path).unwrap(), source);
    let before = s.document().unwrap().clone();
    std::fs::write(&path, b"sequenceDiagram\nA->>B: Ping").unwrap();
    assert!(s.execute("file.open", &json!({"path": path})).unwrap_err().to_string().contains("only Mermaid flowcharts"));
    assert_eq!(s.document(), Some(&before));
}

#[test]
fn existing_drawio_content_opens_by_bytes_with_a_mermaid_suffix() {
    let dir = Dir::new();
    let mut s = pinned();
    let path = dir.path("regular-diagram.mmd");
    let source = br#"<mxGraphModel><root><mxCell id="0"/><mxCell id="1" parent="0"/>
<mxCell id="2" parent="1" vertex="1"><mxGeometry x="0" y="0" width="80" height="40" as="geometry"/></mxCell></root></mxGraphModel>"#;
    std::fs::write(&path, source).unwrap();
    let opened = run(&mut s, "file.open", json!({"path": path}));
    assert_eq!(opened["file"]["variant"], "drawio");
    let read = diacraft_engine::drawiofile::read_unattended(source, "regular-diagram.mmd").unwrap().unwrap().0;
    assert_eq!(read.page(1).unwrap().shapes.len(), 1);
}

/// The drawing is called after its file, has none, is clean and has nothing to undo, and the file is only read.
#[test]
fn an_opened_flowchart_is_a_new_clean_drawing_called_after_its_file() {
    let dir = Dir::new();
    let source = b"flowchart LR\nA[Start] --> B{Is it?}";
    let path = dir.write("flow.mermaid", source);
    let mut s = Session::isolated();
    let opened = run(&mut s, "file.open", json!({"path": path}));
    let file = &opened["file"];
    assert_eq!((file["variant"].as_str(), file["form"].as_str(), file["pages"].as_u64()), (Some("mermaid"), Some("text"), Some(1)));
    assert_eq!((file["new_from_import"].as_bool(), file["bytes"].as_u64()), (Some(true), Some(source.len() as u64)));
    assert_eq!(s.document().unwrap().title.as_ref(), "flow");
    let status = run(&mut s, "file.status", json!({}));
    assert_eq!((status["has_file"].as_bool(), status["dirty"].as_bool()), (Some(false), Some(false)), "{status}");
    assert_eq!(s.history().unwrap().undo_len(), 0);
    assert_eq!(std::fs::read(&path).unwrap(), source);
}

/// Each refusal in its frame, with the line or the limit.
#[test]
fn a_file_that_is_not_read_is_refused_in_words_that_say_why() {
    let nested = format!("flowchart LR\n{}x\n{}", "subgraph s\n".repeat(70), "end\n".repeat(70));
    for (bytes, words) in [
        (b"sequenceDiagram\nA->>B: Hi".to_vec(), "seq.mmd is a Mermaid sequenceDiagram diagram. DiaCraft opens only Mermaid flowcharts."),
        (b"# Notes".to_vec(), "seq.mmd is not a Mermaid flowchart: it does not start with flowchart or graph."),
        (b"graph\n\xff".to_vec(), "seq.mmd is not a Mermaid flowchart: it is not UTF-8 text."),
        (
            b"flowchart LR\nstart --> end".to_vec(),
            "seq.mmd is a Mermaid flowchart DiaCraft cannot read: line 2: end closes a subgraph and cannot be a node: write End.",
        ),
        (nested.into_bytes(), "seq.mmd is a Mermaid flowchart DiaCraft cannot read: its subgraphs are nested deeper than 32 levels."),
        (vec![b' '; 2 << 20], "1048576"),
    ] {
        let said = refused("seq.mmd", &bytes);
        assert!(said.contains(words), "{said}");
    }
}

fn read(kind: Kind, bytes: &[u8]) -> Result<Read, String> {
    external::read(kind, bytes)
}

fn text_of(read: Result<Read, String>) -> String {
    match read {
        Ok(Read::Content(external)) => match external.content {
            Content::Text(text) => text.to_string(),
            other => panic!("text, got {other:?}"),
        },
        other => panic!("text, got {other:?}"),
    }
}

/// And the other texts that only look like a flowchart.
#[test]
fn a_text_with_no_header_pastes_as_the_text_it_is() {
    for text in [
        "graph of sales: up 5%",
        "Flowchart LR\nA-->B",
        "sequenceDiagram\nA->>B: Hi",
        "```mermaid\nflowchart LR\nA-->B\n```",
        "---\ntitle: T\n---\nSome notes",
        "graph",
        "flowchart LR\n%% nothing yet",
    ] {
        assert_eq!(text_of(read(Kind::Text, text.as_bytes())), text);
    }
}

/// A person who chooses the text itself (Paste Special) gets the words of a flowchart, as of a scene; a plain paste gets its shapes.
#[test]
fn the_words_of_a_flowchart_are_read_on_request() {
    let source = "flowchart LR\nA[Start] --> B{Decide}";
    assert_eq!(text_of(external::read_words(source.as_bytes())), source);
    assert!(matches!(read(Kind::Text, source.as_bytes()), Ok(Read::Content(e)) if matches!(e.content, Content::Shapes(_))));
}

/// A claimed text that cannot be read is refused, and nothing is pasted in its place.
#[test]
fn a_claimed_text_outside_the_syntax_is_refused_and_not_pasted_as_text() {
    let refused = read(Kind::Text, b"flowchart TD\nA --> B\nA ->> C").unwrap_err();
    assert!(refused.starts_with("The pasted text is a Mermaid flowchart DiaCraft cannot read (line 3:"), "{refused}");
    assert!(refused.ends_with("), so nothing was pasted."), "{refused}");
    let long = read(Kind::Text, format!("graph\n{}", "A\n".repeat(1 << 20)).as_bytes()).unwrap_err();
    assert!(long.contains("1024 KiB"), "{long}");
}

fn html(text: &str) -> String {
    format!("<html><body><pre>{}</pre></body></html>", text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('\n', "<br>"))
}

#[test]
fn the_text_of_a_pasted_page_is_read_as_plain_text_is() {
    let source = "flowchart LR\nA[One] --> B[Two] & C[Three]";
    let plain = shapes_of(Kind::Text, source.as_bytes());
    let divs = source
        .split('\n')
        .map(|line| format!("<div>{}</div>", line.replace('>', "&gt;").replace("& ", "&amp; ").replace(' ', "&nbsp;")))
        .collect::<String>();
    for page in [html(source), divs] {
        let from_html = shapes_of(Kind::Html, page.as_bytes());
        assert_eq!(from_html.content, plain.content, "{page}");
    }
    assert_eq!(shapes_of(Kind::CfHtml, &cf_html(&html(source), None, "\r\n")).content, plain.content);
    assert!(read(Kind::Html, html("flowchart LR\nA ->> B").as_bytes()).is_err());
}

/// Pasted: configuration is passed, and the answer counts it in words.
#[test]
fn a_paste_is_one_undo_step_and_says_what_was_left_out() {
    let source = "---\ntitle: T\nconfig:\n  theme: forest\n---\n%%{init: {\"theme\":\"dark\"}}%%\nflowchart LR\nsubgraph S\nA-->B\nend";
    let content: Arc<External> = shapes_of(Kind::Text, source.as_bytes());
    assert_eq!(
        content.notes,
        [
            "1 subgraph is drawn without its frame (S).",
            "2 settings at the start of the text are not applied (title, config).",
            "1 directive is not applied (init).",
        ]
    );
    let mut s = blank_session();
    let before = snapshot(&s);
    let ids = paste(&mut s, &content, json!({"page": 1, "x": 4.0, "y": 5.0}));
    assert_eq!((ids.len(), s.history().unwrap().undo_len()), (3, 1));
    let _: Value = run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document);
}
