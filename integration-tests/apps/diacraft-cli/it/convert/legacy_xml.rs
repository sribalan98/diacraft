//! The legacy XML drawing format through the command line itself. The file is written here.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::{TempDir, cli, json_lines, s, text};

const NAMESPACE: &str = "http://schemas.microsoft.com/visio/2003/core"; // brand-ok: a namespace the format defines

/// A word that stands wherever a file can hold a text of its own, and in no output.
const SECRET: &str = "Zebrafish";

const CLASSES: [&str; 5] = ["vdx_macros_left_out", "vdx_element_unknown", "vdx_instance_sparse", "vdx_text_cut", "vdx_value_invalid"];

/// A drawing that loses something of every kind that names its case by a text of the file.
fn source() -> Vec<u8> {
    let long = "x".repeat(1024 * 1024 + 1);
    format!(
        "<VisioDocument xmlns='{NAMESPACE}'><VBProjectData>AAAA</VBProjectData>\
         <Masters><Master ID='0' NameU='{SECRET}'><Shapes><Shape ID='5' Type='Group'><Shapes><Shape ID='6'/></Shapes></Shape></Shapes></Master></Masters>\
         <Pages><Page ID='0' NameU='P' Name='P'><Shapes><Shape ID='1' Master='0' NameU='{SECRET}'/><Shape ID='2' Type='{SECRET}' NameU='{SECRET}'><{SECRET}/>\
         <Text>{long}</Text></Shape></Shapes></Page></Pages></VisioDocument>"
    )
    .into_bytes()
}

fn run(command: &str, input: &std::path::Path, out: &std::path::Path) -> Value {
    let r = cli(&[command, s(input), "--out", s(out)], None);
    assert!(r.status.success(), "{}", text(&r.stderr));
    assert!(!text(&r.stdout).contains(SECRET) && !text(&r.stderr).contains(SECRET), "{}", text(&r.stdout));
    json_lines(&r.stdout).remove(0)
}

fn classes(notes: &Value) -> Vec<&str> {
    notes.as_array().unwrap().iter().map(|note| note["class"].as_str().unwrap()).collect()
}

/// What the open left out is told first, by class and in words with counts, and never in words of the file: the output of a run over many files holds nothing of them.
#[test]
fn a_conversion_tells_what_was_left_out_and_no_text_of_the_file() {
    let d = TempDir::new("legacy-convert");
    let bytes = source();
    let input = d.write("old.vdx", &bytes);
    for extension in ["diacraft", "vsdx", "odg"] {
        let out = d.path(&format!("out.{extension}"));
        let line = run("convert", &input, &out);
        assert_eq!((&line["in"], &line["format"]), (&json!("vdx"), &json!(extension)));
        let warnings = classes(&line["warnings"]);
        assert_eq!(warnings[..5], CLASSES, "{extension}");
        assert_eq!(classes(&line["imported"]["notes"]), CLASSES);
        assert!(line["imported"]["notes"].as_array().unwrap().iter().all(|note| note["cases"] == json!([]) && note["count"] == 1));
        assert_eq!(line["warnings"][0]["words"], "The macros of the file are left out: DiaCraft does not run macros.");
        assert_eq!(line["warnings"][1]["words"], "1 element that DiaCraft does not know is left out.");
        assert!(line["warning_count"].as_u64().unwrap() >= 5);
        let mut session = Session::new();
        let opened = session.execute("file.open", &json!({"path": out})).unwrap();
        assert!(opened.get("imported").is_none());
        assert_eq!(session.document().unwrap().pages.get(0).unwrap().shapes.len(), 2);
    }
    assert_eq!(std::fs::read(input).unwrap(), bytes);
}

#[test]
fn pictures_are_drawn_from_every_one_of_the_three_types() {
    let d = TempDir::new("legacy-pictures");
    for name in ["a.vdx", "a.vsx", "a.VTX"] {
        let input = d.write(name, &source());
        for command in ["export", "convert"] {
            for extension in ["png", "svg", "pdf"] {
                let line = run(command, &input, &d.path(&format!("{command}.{extension}")));
                assert_eq!(classes(&line["imported"]["notes"]), CLASSES, "{name} {command} {extension}");
                if command == "convert" {
                    assert_eq!(line["in"], name[2..].to_ascii_lowercase());
                }
            }
        }
        let line = run("export", &input, &d.path("page.html"));
        assert_eq!(classes(&line["imported"]["notes"]), CLASSES);
    }
}

/// A stencil is converted as one, and a template as the new drawing it opens as.
#[test]
fn a_stencil_converts_to_a_stencil() {
    let d = TempDir::new("legacy-stencil");
    let input = d.write("a.vsx", &source());
    assert_eq!(run("convert", &input, &d.path("a.diacraft-stencil"))["in"], "vsx");
    let r = cli(&["convert", s(&input), "--out", s(&d.path("a.drawio"))], None);
    assert!(!r.status.success() && text(&r.stderr).contains("a stencil"), "{}", text(&r.stderr));
    let input = d.write("a.vtx", &source());
    assert_eq!(run("convert", &input, &d.path("a.vsdx"))["in"], "vtx");
}

#[test]
fn a_damaged_file_is_refused_with_the_place_of_the_damage() {
    let d = TempDir::new("legacy-damaged");
    let input = d.write("a.vdx", format!("<VisioDocument xmlns='{NAMESPACE}'>\n<Pages>").as_bytes());
    for (command, out) in [("convert", "a.diacraft"), ("export", "a.png")] {
        let r = cli(&[command, s(&input), "--out", s(&d.path(out))], None);
        assert!(!r.status.success());
        assert!(text(&r.stderr).contains("this legacy XML drawing cannot be read") && text(&r.stderr).contains("line 2"), "{}", text(&r.stderr));
        assert!(!d.path(out).exists());
    }
}

/// A file named as one of the three types that holds no XML is refused in the format's words by `convert` and by `export`, never as a ZIP archive.
#[test]
fn a_file_that_holds_no_xml_is_refused_in_the_format_s_words() {
    let d = TempDir::new("legacy-no-xml");
    for (name, bytes) in [("a.vdx", &b"hello world"[..]), ("a.VSX", &b""[..]), ("a.vtx", &[0xFF, 0xFE, b'h', 0, b'i', 0][..])] {
        let input = d.write(name, bytes);
        for (command, out) in [("convert", "a.diacraft"), ("export", "a.png")] {
            let r = cli(&[command, s(&input), "--out", s(&d.path(out))], None);
            assert!(!r.status.success(), "{name} {command}");
            let said = text(&r.stderr);
            assert!(said.contains("this is not a legacy XML drawing: the file holds no XML"), "{name} {command}: {said}");
            assert!(!said.to_ascii_lowercase().contains("zip"), "{name} {command}: {said}");
            assert!(!d.path(out).exists());
        }
    }
    let input = d.write("a.txt", b"hello world");
    let r = cli(&["export", s(&input), "--out", s(&d.path("a.png"))], None);
    assert!(!r.status.success() && !text(&r.stderr).contains("holds no XML"), "{}", text(&r.stderr));
}
