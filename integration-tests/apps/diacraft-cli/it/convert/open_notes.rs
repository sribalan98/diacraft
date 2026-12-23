//! At the command line: what the open of the input drew plainly or left out is told by `convert` and `export` in the line's `imported`, and `convert` also says it in sentences on
//! standard error. The line and the sentences hold no text of the file. The files are built here or by `diacraft_testkit`.

use diacraft_testkit::mxfile::{mxfile, plain_page};
use serde_json::Value;

use crate::{TempDir, cli, json_lines, s, text};

/// A word that stands where a file can hold a name of its own, and in no output.
const SECRET: &str = "Zebrafish";

/// An SVG that DiaCraft holds as it is and shows as a placeholder, since it draws no web content inside a picture.
const PLACEHOLDER_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="40"><foreignObject width="40" height="40"><div xmlns="http://www.w3.org/1999/xhtml">x</div></foreignObject></svg>"#;

/// The line of a run that succeeded, and what it said on standard error.
fn ran(command: &str, input: &std::path::Path, out: &std::path::Path) -> (Value, String) {
    let run = cli(&[command, s(input), "--out", s(out)], None);
    assert!(run.status.success(), "{command}: {}", text(&run.stderr));
    (json_lines(&run.stdout).remove(0), text(&run.stderr).to_owned())
}

/// The classes of the line's notes.
fn classes(line: &Value) -> Vec<&str> {
    line["imported"]["notes"].as_array().into_iter().flatten().filter_map(|note| note["class"].as_str()).collect()
}

#[test]
fn a_library_named_by_the_file_is_in_no_line_and_no_sentence() {
    let dir = TempDir::new("notes-library");
    let cell = format!(
        r#"<mxCell id="a" value="" style="shape=mxgraph.{SECRET}.box;" vertex="1" parent="1"><mxGeometry x="100" y="100" width="100" height="50" as="geometry"/></mxCell>"#
    );
    let input = dir.write("own.drawio", mxfile(&[plain_page("Page-1", &cell)]).as_bytes());
    for (command, out) in [("convert", "own.diacraft"), ("convert", "own.png"), ("export", "own.svg")] {
        let (line, said) = ran(command, &input, &dir.path(out));
        assert_eq!(classes(&line), ["drawio_shape_approximated"], "{out}: {line}");
        assert!(!line.to_string().contains(SECRET) && !said.contains(SECRET), "{out}: {line} {said}");
        if command == "convert" {
            assert!(said.contains("1 shape from shape libraries DiaCraft does not draw is shown as rectangles."), "{out}: {said}");
        }
    }
}

#[test]
fn an_svg_shown_as_a_placeholder_is_told_like_an_import() {
    let dir = TempDir::new("notes-svg");
    let input = dir.write("held.svg", PLACEHOLDER_SVG);
    for (command, out) in [("convert", "held.diacraft"), ("convert", "held.png"), ("export", "held.pdf")] {
        let (line, said) = ran(command, &input, &dir.path(out));
        assert_eq!(classes(&line), ["svg_picture_placeholder"], "{out}: {line}");
        if command == "convert" {
            assert!(said.contains("embedded web content") && said.contains("placeholder"), "{out}: {said}");
        }
    }
    let drawn = dir.write("drawn.svg", br#"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="40"><rect width="40" height="40"/></svg>"#);
    for (command, out) in [("convert", "drawn.diacraft"), ("export", "drawn.pdf")] {
        let (line, said) = ran(command, &drawn, &dir.path(out));
        assert!(line.get("imported").is_none() && said.is_empty(), "{out}: a drawing that draws has nothing to tell: {line} {said}");
    }
}

/// The line of a scene holds the notes of the open with the classes and counts alone, as every other line does.
#[test]
fn a_scene_export_of_an_import_holds_no_case_of_the_file() {
    let dir = TempDir::new("notes-scene");
    let input = dir.write("cluster.dot", format!(r#"digraph {{ subgraph "{SECRET}" {{ cluster=true; a; }} b; a -> b }}"#).as_bytes());
    for command in ["convert", "export"] {
        let (line, said) = ran(command, &input, &dir.path(&format!("{command}.excalidraw")));
        assert_eq!(classes(&line), ["dot_clusters_unframed"], "{command}: {line}");
        assert!(!line.to_string().contains(SECRET) && !said.contains(SECRET), "{command}: {line} {said}");
    }
}

#[test]
fn convert_says_the_notes_of_every_import_in_sentences() {
    let dir = TempDir::new("notes-every");
    let graph = dir.write("cluster.dot", br#"digraph { subgraph cluster_a { cluster=true; a; } b; a -> b }"#);
    let scene = dir.write("scene.json", br#"{"type":"excalidraw","version":2,"elements":[{"id":"a","type":"rectangle","x":0,"y":0,"width":96,"height":48,"roughness":0},{"id":"a","type":"rectangle","x":120,"y":0,"width":96,"height":48,"roughness":0}]}"#);
    for (input, extension) in [(&graph, "vsdx"), (&graph, "png"), (&scene, "vsdx"), (&scene, "png")] {
        let (line, said) = ran("convert", input, &dir.path(&format!("out.{extension}")));
        assert!(!classes(&line).is_empty(), "{extension}: {line}");
        assert!(!said.trim().is_empty(), "{extension}: each class is a sentence: {line}");
    }
}
