//! **The line break that ends a text**: it draws nothing, so the file has no paragraph for it, and DiaCraft's data in the file says that the text has one.

use serde_json::json;

use super::{Trip, cells, drawing, lines, pictures, rect, shape, text};
use crate::run;
use crate::support::native_common::opened;
use crate::support::odg_build::{Dir, Drawing, content_of, id_of, rect as flat_rect};

/// The rows of two runs and of two paragraphs, the second bold and set to the right.
const ROWS: &str = concat!(
    r#"<Section N="Character"><Row IX="0"><Cell N="Style" V="0"/><Cell N="Size" V="0.1666666666666667"/></Row><Row IX="1"><Cell N="Style" V="1"/><Cell N="Size" V="0.25"/></Row></Section>"#,
    r#"<Section N="Paragraph"><Row IX="0"><Cell N="HorzAlign" V="0"/></Row><Row IX="1"><Cell N="HorzAlign" V="2"/></Row></Section>"#
);

/// The rows of a run, of a list of dots and of a field that shows the page's number.
const LIST: &str = concat!(
    r#"<Section N="Character"><Row IX="0"><Cell N="Size" V="0.1666666666666667"/></Row></Section>"#,
    r#"<Section N="Paragraph"><Row IX="0"><Cell N="IndFirst" V="-0.25"/><Cell N="IndLeft" V="0.25"/><Cell N="Bullet" V="1"/></Row></Section>"#,
    r#"<Section N="Field"><Row IX="0"><Cell N="Value" V="1" U="STR" F="PAGENUMBER()"/><Cell N="Format" V="esc(0)" U="STR" F="FIELDPICTURE(0)"/><Cell N="Type" V="2"/></Row></Section>"#
);

/// The paragraphs of each text of the part `content`, by the element that holds them: the characters of each paragraph, a list's items among them.
fn paragraphs(content: &str) -> Vec<Vec<String>> {
    const OF_A_LIST: [&str; 6] = ["text:list", "text:list-item", "text:list-header", "/text:list", "/text:list-item", "/text:list-header"];
    let mut texts: Vec<Vec<String>> = Vec::new();
    let (mut open, mut beside) = (false, false);
    for tag in content.split('<').skip(1) {
        let (tag, after) = tag.split_once('>').expect("a tag is closed");
        let name = tag.split([' ', '/']).find(|part| !part.is_empty()).unwrap_or_default();
        let name = if tag.starts_with('/') { format!("/{name}") } else { name.to_owned() };
        if name == "text:p" {
            if !beside {
                texts.push(Vec::new());
            }
            texts.last_mut().unwrap().push(after.to_owned());
            (open, beside) = (!tag.ends_with('/'), true);
            if !open {
                texts.last_mut().unwrap().last_mut().unwrap().clear();
            }
        } else if name == "/text:p" {
            open = false;
        } else if open {
            texts.last_mut().unwrap().last_mut().unwrap().push_str(if name == "text:s" { " " } else { "" });
            texts.last_mut().unwrap().last_mut().unwrap().push_str(after);
        } else if !OF_A_LIST.contains(&name.as_str()) {
            beside = false;
        }
    }
    texts
}

/// The paragraphs of the texts in the pages of the file `bytes`.
fn written(bytes: &[u8]) -> Vec<Vec<String>> {
    let content = content_of(bytes);
    paragraphs(&content[content.find("<draw:page").expect("the file has a page")..])
}

fn owned(paragraphs: &[&str]) -> Vec<String> {
    paragraphs.iter().map(|words| (*words).to_owned()).collect()
}

/// Whether the paragraphs `lines` are a text's among `found`. A text of no character shows none, however many empty paragraphs it has, and a new file has one at most.
fn shows(found: &[Vec<String>], lines: &[&str], new: bool) -> bool {
    if lines == [""] { found.iter().all(|of| of.iter().all(String::is_empty) && !(new && of.len() > 1)) } else { found.contains(&owned(lines)) }
}

/// The two ends, the frame and the outline of a line from (2, 5) to (5, 5), with the cells `more`.
fn line(more: &str, words: &str) -> String {
    let frame = cells(&[
        ("PinX", 3.5, "(BeginX+EndX)/2"),
        ("PinY", 5.0, "(BeginY+EndY)/2"),
        ("Width", 3.0, "SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"),
        ("Height", 0.0, ""),
        ("LocPinX", 1.5, "Width*0.5"),
        ("LocPinY", 0.0, "Height*0.5"),
        ("Angle", 0.0, "ATAN2(EndY-BeginY,EndX-BeginX)"),
        ("BeginX", 2.0, ""),
        ("BeginY", 5.0, ""),
        ("EndX", 5.0, ""),
        ("EndY", 5.0, ""),
    ]);
    shape(1, r#"Type="Shape""#, &format!("{frame}{more}{}{words}", lines(&[(0.0, 0.0), (3.0, 0.0)])))
}

/// A group of 2 by 2 inches with the text `own`, whose one member has the text `member`.
fn group(own: &str, member: &str) -> String {
    let frame = |at: (f64, f64), side: f64| {
        cells(&[
            ("PinX", at.0, ""),
            ("PinY", at.1, ""),
            ("Width", side, ""),
            ("Height", side, ""),
            ("LocPinX", side / 2.0, "Width*0.5"),
            ("LocPinY", side / 2.0, "Height*0.5"),
        ])
    };
    let square = |side: f64| lines(&[(0.0, 0.0), (side, 0.0), (side, side), (0.0, side), (0.0, 0.0)]);
    let inner = shape(2, r#"Type="Shape""#, &format!("{}{}{member}", frame((1.0, 1.0), 1.0), square(1.0)));
    shape(1, r#"Type="Group""#, &format!("{}{}{own}<Shapes>{inner}</Shapes>", frame((3.0, 5.0), 2.0), square(2.0)))
}

/// A box with the text element `words` and the sections `rows`.
fn boxed(rows: &str, words: &str) -> Vec<u8> {
    drawing(&rect(1, 3.0, 5.0).replace("<Text>hello</Text>", &format!("{rows}{words}")))
}

/// The drawings of one text element, each in another kind of shape, with the name of the kind.
fn holders(words: &str) -> Vec<(&'static str, Vec<u8>)> {
    let connector = cells(&[("ObjType", 2.0, ""), ("ShapeRouteStyle", 1.0, "")]);
    // A polygon of the file, and a figure of two outlines.
    let open = [(0.0, 0.0), (2.0, 0.0), (1.0, 1.0)];
    let frame = cells(&[("PinX", 3.0, ""), ("PinY", 5.0, ""), ("Width", 2.0, ""), ("Height", 1.0, ""), ("LocPinX", 1.0, ""), ("LocPinY", 0.5, "")]);
    vec![
        ("a box", boxed("", words)),
        ("an open figure", drawing(&shape(1, r#"Type="Shape""#, &format!("{frame}{}{words}", lines(&open))))),
        ("a shape with no outline", drawing(&shape(1, r#"Type="Shape""#, &format!("{frame}{words}")))),
        ("a line", drawing(&line("", words))),
        ("a connector", drawing(&line(&connector, words))),
        ("a picture", pictures::pictured("png", &pictures::picture("png", "", words))),
        ("a group", drawing(&group(words, ""))),
        ("a member of a group", drawing(&group("", words).replace(r#"ID="1""#, r#"ID="9""#).replace(r#"ID="2""#, r#"ID="1""#))),
    ]
}

/// The text of each kind of shape has as many paragraphs in the file as a person sees lines, and is read again with its line breaks.
#[test]
fn the_line_break_that_ends_a_text_has_no_paragraph_and_comes_back() {
    let texts: [(&str, &[&str]); 5] = [
        ("made words", &["made words"]),
        ("made words\n", &["made words"]),
        ("two\nlines\n", &["two", "lines"]),
        ("made words\n\n", &["made words", ""]),
        ("\n", &[""]),
    ];
    for (words, lines) in texts {
        for (kind, bytes) in holders(&format!("<Text>{words}</Text>")) {
            let trip = Trip::of(&bytes);
            let found = written(&trip.bytes());
            assert!(shows(&found, lines, true), "{kind}, {words:?}: {found:?}");
            assert_eq!(text(&trip.after(), 1), words, "{kind}");
            trip.same();
        }
    }
}

/// A text of several runs, one with a marker after its last line break, a list, a field at the end, a text in three scripts, and line ends of two characters: the paragraphs of each, and the drawing the
/// file gives back is the one that was saved, its markers and its rows with it.
#[test]
fn the_line_break_after_runs_fields_and_scripts_comes_back() {
    let cases: [(&str, &str, &[&str]); 10] = [
        (ROWS, "<cp IX='0'/><pp IX='0'/>plain <cp IX='1'/>bold\n", &["plain bold"]),
        (ROWS, "<cp IX='0'/><pp IX='0'/>plain\n<cp IX='1'/><pp IX='1'/>bold\n", &["plain", "bold"]),
        (ROWS, "<cp IX='0'/><pp IX='0'/>plain\n<cp IX='1'/>", &["plain"]),
        (ROWS, "<cp IX='0'/><pp IX='0'/>plain\n<pp IX='1'/>", &["plain"]),
        (ROWS, "<cp IX='1'/><pp IX='1'/>bold\n<cp IX='0'/><pp IX='0'/>plain\n<cp IX='1'/><pp IX='1'/>", &["bold", "plain"]),
        (LIST, "<cp IX='0'/><pp IX='0'/>first\nsecond\n", &["first", "second"]),
        (LIST, "<pp IX='0'/>page <fld IX='0'>1</fld>\n", &["page 1"]),
        ("", "Latin \u{6f22}\u{5b57} \u{5d0}\u{5d1}\n", &["Latin \u{6f22}\u{5b57} \u{5d0}\u{5d1}"]),
        ("", "one&#xD;&#xA;two&#xD;&#xA;", &["one", "two"]),
        ("", "one&#xD;", &["one"]),
    ];
    for (rows, words, lines) in cases {
        let trip = Trip::of(&boxed(rows, &format!("<Text>{words}</Text>")));
        assert_eq!(written(&trip.bytes()), [owned(lines)], "{words}");
        assert_eq!(text(&trip.after(), 1), text(&trip.before, 1), "{words}");
        trip.same();
    }
}

/// A text that is hidden has none of its characters in the markup, and no paragraph for its line break either.
#[test]
fn a_hidden_text_keeps_its_line_break() {
    let trip = Trip::of(&boxed(r#"<Cell N="HideText" V="1"/>"#, "<Text>made words\n</Text>"));
    assert_eq!(written(&trip.bytes()), [owned(&[""])]);
    assert_eq!(text(&trip.after(), 1), "made words\n");
    trip.same();
}

/// **What another program made of the words counts**: other words have no line break that the file does not show, and a line it puts at the end is one. Another look of the same words leaves the line
/// break where it was.
#[test]
fn the_words_of_another_program_have_the_line_breaks_that_the_file_shows() {
    let trip = Trip::of(&boxed(ROWS, "<Text><cp IX='0'/><pp IX='0'/>plain <cp IX='1'/>bold\n</Text>"));
    let content = content_of(&trip.bytes());
    let with = |from: &str, to: &str| {
        assert!(content.contains(from), "{from} in {content}");
        text(&trip.with_part("content.xml", content.replace(from, to)), 1)
    };
    assert_eq!(with(">bold<", ">strong<"), "plain strong", "other words");
    assert_eq!(with("</text:p>", "</text:p><text:p>more</text:p>"), "plain bold\nmore", "a paragraph more");
    assert_eq!(with("</text:p>", "</text:p><text:p/>"), "plain bold\n", "the paragraph of the line break, which the file shows now");
    assert_eq!(with(r#"fo:font-weight="bold""#, r#"fo:font-weight="normal""#), "plain bold\n", "another look");
}

/// The texts that a person gives a shape of the file, one after the other, each saved into the file: each has the paragraphs a person sees, and is read again as it was typed.
#[test]
fn a_text_typed_in_the_file_has_no_paragraph_for_its_last_line_break() {
    let texts: [(&str, &[&str]); 9] = [
        ("made words", &["made words"]),
        ("made words\n", &["made words"]),
        ("other words\n", &["other words"]),
        ("other\nwords\n", &["other", "words"]),
        ("other\nwords", &["other", "words"]),
        ("other\nwords\n\n", &["other", "words", ""]),
        ("words\n\n", &["words", ""]),
        ("\n", &[""]),
        ("made words\n", &["made words"]),
    ];
    for (kind, bytes) in holders("<Text>made words\n</Text>") {
        let trip = Trip::of(&bytes);
        for (typed, lines) in texts {
            let mut s = trip.open();
            run(&mut s, "shape.set_text", json!({ "id": 1, "text": typed }));
            let said = run(&mut s, "file.save", json!({}));
            assert_eq!(said["checked"]["classes"], json!([]), "{kind}, {typed:?}: {said}");
            let found = written(&trip.bytes());
            assert!(shows(&found, lines, false), "{kind}, {typed:?}: {found:?}");
            assert_eq!(text(&trip.after(), 1), typed, "{kind}");
        }
        trip.saves_again();
    }
}

/// A drawing of one flat file is saved into with the same paragraphs, and its text comes back.
#[test]
fn a_flat_file_has_no_paragraph_for_the_last_line_break() {
    let dir = Dir::new();
    let path = dir.write("a.fodg", &Drawing::new().page(&flat_rect("A", (2.0, 2.0, 4.0, 2.0), "flat")).flat_bytes());
    let mut s = opened(&path);
    let id = id_of(s.document().unwrap(), 0, "A");
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "made words\n" }));
    run(&mut s, "file.save", json!({}));
    let flat = String::from_utf8(dir.read("a.fodg")).unwrap();
    assert_eq!(paragraphs(&flat[flat.find("<draw:page").unwrap()..]), [owned(&["made words"])]);
    assert_eq!(text(opened(&path).document().unwrap(), id), "made words\n");
}
