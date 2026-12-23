//! Opening the legacy XML drawing format through the commands. The files are written here.

use diacraft_doc::{RowKey, SectionKey, TextPart};
use diacraft_engine::{EngineError, OpenProblem, Session};
use diacraft_testkit::package::VsdxBuilder;
use serde_json::{Value, json};

use crate::support::native_common::Dir;
use crate::{run, session_with_history, snapshot};

const NAMESPACE: &str = "http://schemas.microsoft.com/visio/2003/core";

const SHAPE: &str = r#"<Shape ID="17" Name="Legacy triangle" Type="Shape">
<XForm><PinX F="3+2" Unit="IN">5</PinX><PinY>4</PinY><Width>3</Width><Height>2</Height><LocPinX F="Width*0.5">1.5</LocPinX><LocPinY>1</LocPinY></XForm>
<Geom IX="0"><MoveTo IX="1"><X>0</X><Y>0</Y></MoveTo><LineTo IX="2"><X>3</X><Y>0</Y></LineTo>
<LineTo IX="3"><X>1.5</X><Y>2</Y></LineTo><LineTo IX="4"><X>0</X><Y>0</Y></LineTo></Geom>
<Text>Legacy &amp; editable</Text></Shape>"#;

const MASTERS: &str = "<Masters><Master ID='2' NameU='Box' Name='Box' Prompt='p'><Shapes><Shape ID='5' Type='Shape'/></Shapes></Master></Masters>";

fn document(contents: &str) -> String {
    format!(r#"<?xml version="1.0"?><VisioDocument xmlns="{NAMESPACE}">{contents}</VisioDocument>"#)
}

fn page(shapes: &str) -> String {
    format!(
        "<Pages><Page ID='1' NameU='P' Name='P'><PageSheet><PageProps><PageWidth>10</PageWidth><PageHeight>7</PageHeight></PageProps></PageSheet>\
         <Shapes>{shapes}</Shapes></Page></Pages>"
    )
}

fn status(s: &mut Session) -> Value {
    run(s, "file.status", json!({}))
}

/// A drawing, a template and a file of another name open as new drawings with no file, and the file itself is never written.
#[test]
fn a_drawing_and_a_template_open_as_new_drawings() {
    let dir = Dir::new();
    let xml = document(&page(SHAPE));
    for (name, variant) in [("t.vdx", "vdx"), ("t.VTX", "vtx"), ("t.xml", "vdx")] {
        let path = dir.write(name, xml.as_bytes());
        let mut s = Session::isolated();
        // A template is never opened as the file itself: nothing writes it back.
        let reply = run(&mut s, "file.open", json!({"path": path, "edit_template": true}));
        let file = &reply["file"];
        assert_eq!((&file["variant"], &file["kind"], &file["form"]), (&json!(variant), &json!("drawing"), &json!("xml")), "{name}");
        assert_eq!((&file["new_from_import"], &file["warning_count"]), (&json!(true), &json!(0)), "{reply}");
        assert_eq!(reply["imported"]["notes"], json!([]));
        assert_eq!(reply["history"], json!({"undo": 0, "redo": 0}));
        assert!(s.source().is_none() && !s.is_dirty() && !s.is_stencil());
        assert_eq!(status(&mut s), json!({"dirty": false, "has_file": false, "format": null, "variant": null, "kind": null}));
        // The name of the file is nowhere in the drawing: it is untitled until it is saved.
        assert!(!s.document().unwrap().title.contains('t'), "{:?}", s.document().unwrap().title);
        let drawn = s.document().unwrap().page(1).unwrap();
        assert_eq!((&*drawn.name, drawn.shapes.len()), ("P", 1));
        let shape = drawn.shapes.get(0).unwrap();
        assert!(shape.sheet.cell("PinX").unwrap().owns_formula());
        assert_eq!(shape.text.as_ref().unwrap().parts, [TextPart::Chars("Legacy & editable".into())]);

        let refused = s.execute("file.save", &json!({})).unwrap_err().to_string();
        assert!(refused.contains("file.save_as"), "{refused}");
        run(&mut s, "shape.move", json!({"ids": [17], "dx": 2, "dy": 0}));
        let copy = dir.path("copy.diacraft");
        run(&mut s, "file.save_as", json!({"path": copy, "force": true}));
        assert_eq!(dir.read(name), xml.as_bytes());
        run(&mut s, "file.open", json!({"path": copy}));
        assert_eq!(crate::draw::shapes::edit::num(s.document().unwrap(), 17, "PinX"), 7.0);
    }
}

/// A stencil opens as a new stencil with its masters and its page, and its saves are a stencil's.
#[test]
fn a_stencil_opens_as_a_new_stencil() {
    let dir = Dir::new();
    let path = dir.write("t.vsx", document(&format!("{MASTERS}{}", page(""))).as_bytes());
    let mut s = Session::isolated();
    let reply = run(&mut s, "file.open", json!({"path": path}));
    assert_eq!((&reply["file"]["variant"], &reply["file"]["kind"]), (&json!("vsx"), &json!("stencil")));
    assert!(s.is_stencil() && s.source().is_none() && !s.is_dirty());
    assert_eq!(status(&mut s)["kind"], "stencil");
    let doc = s.document().unwrap();
    let master = doc.master(2).unwrap();
    assert_eq!((master.name_u.as_deref(), master.raw.get("Prompt"), doc.pages.len()), (Some("Box"), Some("p"), 1));
    for (extension, allowed) in [("diacraft-stencil", true), ("vssx", true), ("drawio", false), ("vsx", false), ("vdx", false), ("vtx", false)] {
        assert_eq!(s.save_as_allows(extension), allowed, "{extension}");
    }
    let refused = s.execute("file.save_as", &json!({"path": dir.path("t.drawio")})).unwrap_err().to_string();
    assert!(refused.contains("a stencil is not saved as"), "{refused}");

    // An edit and its undo leave it a stencil. The file it is saved to then says what it is, and another drawing is none.
    run(&mut s, "page.add", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert!(s.is_stencil());
    run(&mut s, "file.save_as", json!({"path": dir.path("saved.diacraft-stencil")}));
    assert!(s.is_stencil() && s.source().is_some());
    assert_eq!(status(&mut s)["kind"], "stencil");
    run(&mut s, "file.open", json!({"path": path}));
    run(&mut s, "file.save_as", json!({"path": dir.path("saved.vsdx")}));
    assert!(!s.is_stencil(), "a stencil saved as a drawing is a drawing");
    run(&mut s, "file.open", json!({"path": path}));
    run(&mut s, "file.new", json!({}));
    assert!(!s.is_stencil());
}

/// The name never makes a file this format, and a file that is it opens under any name that claims no other.
#[test]
fn the_content_decides_the_format() {
    let dir = Dir::new();
    let mut s = Session::isolated();
    let path = dir.write("really.vdx", br#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"/>"#);
    let refused = s.execute("file.open", &json!({"path": path})).unwrap_err();
    assert!(
        matches!(&refused, EngineError::CannotOpen { problem: OpenProblem::NotAPackage, msg, .. } if msg.contains("legacy XML drawing")),
        "{refused}"
    );
    let path = dir.write("a.drawio", document(&page(SHAPE)).as_bytes());
    assert_eq!(run(&mut s, "file.open", json!({"path": path}))["file"]["variant"], "vdx");
}

/// A file named as one of the three types that holds no XML is refused in the format's words and never in a ZIP archive's.
#[test]
fn a_file_that_holds_no_xml_is_refused_in_the_format_s_words() {
    let dir = Dir::new();
    let mut s = session_with_history();
    let before = snapshot(&s);
    let words = "this is not a legacy XML drawing: the file holds no XML";
    let empty = Vec::new();
    let utf16 = [0xFF, 0xFE, b'h', 0, b'i', 0];
    for (name, bytes) in [
        ("a.vdx", &b"hello world"[..]),
        ("a.VSX", &empty[..]),
        ("a.vtx", &utf16[..]),
        ("b.Vdx", &[0u8, 1, 2, 3, 0xFF][..]),
        ("c.vsx", &b"   \r\n "[..]),
    ] {
        let path = dir.write(name, bytes);
        let error = s.execute("file.open", &json!({"path": path})).unwrap_err();
        assert!(matches!(&error, EngineError::CannotOpen { problem: OpenProblem::NotAPackage, .. }), "{name}: {error}");
        let said = error.to_string();
        assert!(said.contains(words), "{name}: {said}");
        assert!(!said.to_ascii_lowercase().contains("zip") && !said.contains(name), "{name}: {said}");
        assert_eq!(snapshot(&s), before, "{name}");
    }
    // Only the three names have these words: another name keeps the package reader's.
    let path = dir.write("a.txt", b"hello world");
    let said = s.execute("file.open", &json!({"path": path})).unwrap_err().to_string();
    assert!(said.contains("not_zip") && !said.contains(words), "{said}");
}

/// The content decides first. XML after a long run of blanks is XML, a package under such a name opens as a package, and a damaged text says where.
#[test]
fn the_words_for_no_xml_are_for_a_file_no_reader_took() {
    let dir = Dir::new();
    let mut s = Session::isolated();
    let words = "this is not a legacy XML drawing: the file holds no XML";
    // A declaration may not follow white space, so the document stands without one.
    let blanks_then_xml = format!("{}{}", " ".repeat(2_000), document(&page(SHAPE)).replacen("<?xml version=\"1.0\"?>", "", 1));
    let path = dir.write("blank.vdx", blanks_then_xml.as_bytes());
    assert_eq!(run(&mut s, "file.open", json!({"path": path}))["file"]["variant"], "vdx");
    let package = VsdxBuilder::new().build();
    let path = dir.write("package.vdx", &package);
    assert_eq!(run(&mut s, "file.open", json!({"path": path}))["file"]["variant"], "vsdx");
    let path = dir.write("broken.vdx", document("\n<Pages><Page ID='1'").as_bytes());
    let said = s.execute("file.open", &json!({"path": path})).unwrap_err().to_string();
    assert!(said.contains("line 2, column") && !said.contains(words), "{said}");
}

/// A font of 0 under a theme's formula is the value 0 and not an empty one, so the size of the text it draws is worked out. (`THEME` has no table for
/// `AsianFont`, so calc gives that cell `#VALUE!` beside the value 0: the cell's own error is not what this test is about.)
#[test]
fn a_font_of_zero_under_a_theme_formula_leaves_the_text_size_working() {
    let dir = Dir::new();
    let tables = "<FaceNames><FaceName ID='0' Name='Mono'/><FaceName ID='4' Name='Sans'/></FaceNames>";
    let shape = "<Shape ID='5' Type='Shape'><XForm><PinX>2</PinX><PinY>2</PinY><Width>2</Width><Height>1</Height><LocPinX>1</LocPinX><LocPinY>0.5</LocPinY></XForm>\
        <TextXForm><TxtWidth F='TEXTWIDTH(TheText)'>9</TxtWidth></TextXForm>\
        <Char IX='0'><Font F='THEME(\"LatinFont\")'>4</Font><AsianFont F='THEME(\"AsianFont\")'>0</AsianFont></Char><Text>abc</Text></Shape>";
    let path = dir.write("theme.vdx", document(&format!("{tables}{}", page(shape))).as_bytes());
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    let drawn = |s: &Session| {
        let shape = s.document().unwrap().page(1).unwrap().shapes.get(0).unwrap().clone();
        let character = shape.sheet.section(&SectionKey::new("Character", None)).unwrap().row(&RowKey::Ix(0)).unwrap().clone();
        let asian = character.cells.get("AsianFont").unwrap().clone();
        let width = shape.sheet.cell("TxtWidth").unwrap().clone();
        (
            asian.value.as_ref().map(|value| value.text().to_owned()),
            width.error.clone(),
            crate::draw::shapes::edit::num(s.document().unwrap(), 5, "TxtWidth"),
        )
    };
    let (asian, width_error, width) = drawn(&s);
    assert_eq!((asian.as_deref(), width_error), (Some("0"), None));
    assert!(width > 0.0 && (width - 9.0).abs() > 1.0e-9, "the width of `abc`, measured: {width}");
    run(&mut s, "text.insert", json!({"id": 5, "text": "defghi", "at": 3}));
    let (_, width_error, longer) = drawn(&s);
    assert_eq!(width_error, None);
    assert!(longer > width, "{longer} after {width}");
}

/// A file that is refused changes nothing, and the words say what is wrong and where.
#[test]
fn a_refusal_leaves_the_open_drawing_alone() {
    let dir = Dir::new();
    let mut s = session_with_history();
    let before = snapshot(&s);
    for (xml, expected, words) in [
        ("<!DOCTYPE VisioDocument [<!ENTITY x 'ignored'>]><VisioDocument/>".to_owned(), OpenProblem::Damaged, "line 1, column"),
        (r#"<VisioDocument xmlns="urn:another-program"><Pages/></VisioDocument>"#.to_owned(), OpenProblem::NotAPackage, "its root is not the one"),
        (document("\n<Pages><Page ID='1'"), OpenProblem::Damaged, "line 2, column"),
        (document(&format!("<Pages>{}{}</Pages>", "<a>".repeat(300), "</a>".repeat(300))), OpenProblem::TooBig, "levels of nested elements"),
    ] {
        let path = dir.write("invalid.vdx", xml.as_bytes());
        let error = s.execute("file.open", &json!({"path": path})).unwrap_err();
        assert!(matches!(error, EngineError::CannotOpen { problem, .. } if problem == expected), "{error}");
        let said = error.to_string();
        assert!(said.contains(words) && !said.contains("invalid.vdx"), "{said}");
        assert_eq!(snapshot(&s), before);
        assert_eq!(
            diacraft_engine::legacyxmlfile::read_unattended(xml.as_bytes(), "invalid.vdx")
                .map(|_| ())
                .map_err(|said| format!("`file.open` failed: {said}")),
            Err(said)
        );
    }
}

/// What was left out is in `imported`, in the card's words, with the counts; and `file.warnings` pages through them.
#[test]
fn what_was_left_out_is_told_on_the_card() {
    let dir = Dir::new();
    let body = format!(
        "<VBProjectData>AAAA</VBProjectData><EventList><EventItem ID='1'/></EventList>{}",
        page("<Shape ID='1' Master='9'/><Shape ID='2' Master='9'/>")
    );
    let path = dir.write("a.vdx", document(&body).as_bytes());
    let mut s = Session::isolated();
    let reply = run(&mut s, "file.open", json!({"path": path}));
    let imported = diacraft_engine::import::Imported::from_json(&reply["imported"]).unwrap();
    let counted: Vec<(&str, u64)> = imported.notes.iter().map(|note| (note.class.as_str(), note.count)).collect();
    assert_eq!(counted, [("vdx_macros_left_out", 1), ("vdx_part_left_out", 1), ("vdx_master_missing", 2)]);
    let words = diacraft_engine::import::words(&imported);
    assert_eq!(words[0], "a.vdx was opened as a new drawing. Save asks for a new file, and a.vdx stays as it is.");
    assert_eq!(words[1], "The macros of the file are left out: DiaCraft does not run macros.");
    assert_eq!(words[2], "1 part of the file that a new drawing has no place for is left out (EventList).");
    assert_eq!(words[3], "2 shapes of a master that the file does not hold are read as plain.");
    assert_eq!(reply["file"]["warnings"], json!(words[1..]));
    assert_eq!(reply["file"]["warning_count"], 4);
}

/// The values of the cells with formulas are DiaCraft's own, as for any import: a file may hold another program's, or none.
#[test]
fn every_page_is_worked_out_at_the_open() {
    let dir = Dir::new();
    let shape = SHAPE
        .replace(r#"<LocPinX F="Width*0.5">1.5<"#, r#"<LocPinX F="Width*0.5">99<"#)
        .replace(r#"<PinX F="3+2" Unit="IN">5<"#, r#"<PinX F="3+2" Unit="IN">0<"#);
    assert_ne!(shape, SHAPE);
    let path = dir.write("a.vdx", document(&page(&shape)).as_bytes());
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    let doc = s.document().unwrap();
    assert_eq!((crate::draw::shapes::edit::num(doc, 17, "LocPinX"), crate::draw::shapes::edit::num(doc, 17, "PinX")), (1.5, 5.0));
}

/// An inherited text cell that a shape saves empty takes the master's text; a text cell of the shape's own that is empty stays empty. The width formula
/// reads the text: 4 for the master's, 2 for the empty string, times the height. The widths survive a save as a package.
#[test]
fn an_inherited_text_cell_saved_empty_takes_the_master_s() {
    let dir = Dir::new();
    let masters = "<Masters><Master ID='2' NameU='Box' Name='Box'><Shapes><Shape ID='5' Type='Shape'>\
        <User NameU='note' ID='1'><Value Unit='STR'>master text</Value></User></Shape></Shapes></Master></Masters>";
    let width_formula = r#"Height*IF(STRSAME(User.note,""),2,4)"#;
    let shape = |id: u32, user: &str| {
        format!(
            "<Shape ID='{id}' Master='2' Type='Shape'><XForm><PinX>2</PinX><PinY>2</PinY><Width F='{width_formula}'>2</Width>\
             <Height>0.75</Height><LocPinX>1</LocPinX><LocPinY>0.375</LocPinY></XForm>{user}</Shape>"
        )
    };
    let shapes = format!(
        "{}{}{}",
        shape(17, "<User NameU='note' ID='1'><Value Unit='STR' F='Inh'/></User>"),
        shape(18, ""),
        shape(19, "<User NameU='note' ID='1'><Value Unit='STR'></Value></User>")
    );
    let path = dir.write("a.vdx", document(&format!("{masters}{}", page(&shapes))).as_bytes());
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    let widths = |s: &Session| {
        let doc = s.document().unwrap();
        (
            crate::draw::shapes::edit::num(doc, 17, "Width"),
            crate::draw::shapes::edit::num(doc, 18, "Width"),
            crate::draw::shapes::edit::num(doc, 19, "Width"),
        )
    };
    assert_eq!(widths(&s), (3.0, 3.0, 1.5));
    let saved = dir.path("a.vsdx");
    run(&mut s, "file.save_as", json!({"path": saved}));
    run(&mut s, "file.open", json!({"path": saved}));
    assert_eq!(widths(&s), (3.0, 3.0, 1.5));
}

/// The drawing goes out as each type an import is saved as, and comes back with its shape, its master and its text.
#[test]
fn a_drawing_saves_as_the_types_a_new_one_does() {
    let dir = Dir::new();
    let path = dir.write("a.vdx", document(&format!("{MASTERS}{}", page(&format!("{SHAPE}<Shape ID='18' Master='2' Type='Shape'/>")))).as_bytes());
    for extension in ["diacraft", "vsdx", "odg"] {
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({"path": path}));
        let saved = dir.path(&format!("a.{extension}"));
        run(&mut s, "file.save_as", json!({"path": saved}));
        run(&mut s, "file.open", json!({"path": saved}));
        let doc = s.document().unwrap();
        let page = doc.pages.get(0).unwrap();
        assert_eq!((page.shapes.len(), doc.masters.len()), (2, 1), "{extension}");
        let parts = &page.shapes.get(0).unwrap().text.as_ref().unwrap().parts;
        assert!(parts.contains(&TextPart::Chars("Legacy & editable".into())), "{extension}: {parts:?}");
    }
}
