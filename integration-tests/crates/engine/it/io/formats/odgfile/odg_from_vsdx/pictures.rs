//! The words of a picture: they are written in the `draw:image` of its frame, where LibreOffice draws them, and are the shape's text when the file is read again.

use diacraft_testkit::package::{DIR, Pkg, VsdxBuilder};
use diacraft_testkit::scenejson_media::png;
use serde_json::{Value, json};

use super::{Trip, cells, page, root_style, shape, text};
use crate::run;
use crate::support::native_common::{Dir, pinned};
use crate::support::odg_build::content_of;

const IMAGE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image";

/// An enhanced metafile as far as the reader looks.
fn emf() -> Vec<u8> {
    let mut bytes = vec![0u8; 40];
    bytes.extend_from_slice(b" EMF");
    bytes.resize(88, 7);
    bytes
}

/// A picture 2 by 1 with its middle at (3, 5), its ID 1, the cells `more` and the content `inner` after its picture.
pub(super) fn picture(kind: &str, more: &str, inner: &str) -> String {
    let frame = cells(&[
        ("PinX", 3.0, ""),
        ("PinY", 5.0, ""),
        ("Width", 2.0, ""),
        ("Height", 1.0, ""),
        ("LocPinX", 1.0, "Width*0.5"),
        ("LocPinY", 0.5, "Height*0.5"),
        ("ImgOffsetX", 0.0, ""),
        ("ImgOffsetY", 0.0, ""),
        ("ImgWidth", 2.0, "Width*1"),
        ("ImgHeight", 1.0, "Height*1"),
    ]);
    let data = match kind {
        "emf" => r#"<ForeignData ForeignType="EnhMetaFile"><Rel r:id="rId1"/></ForeignData>"#,
        _ => r#"<ForeignData ForeignType="Bitmap" CompressionType="PNG"><Rel r:id="rId1"/></ForeignData>"#,
    };
    shape(1, r#"Type="Foreign" NameU="Photo" Name="Photo""#, &format!("{frame}{more}{data}{inner}"))
}

/// The drawing of the shapes given, whose pictures are the file's one picture of the kind `kind`.
pub(super) fn pictured(kind: &str, shapes: &str) -> Vec<u8> {
    let bytes = if kind == "emf" { emf() } else { png() };
    let media = Pkg::new()
        .default_type("png", "image/png")
        .default_type("emf", "image/x-emf")
        .part_without_override(&format!("{DIR}/media/image1.{kind}"), bytes);
    let spec = page("", shapes).rel("rId1", IMAGE, &format!("../media/image1.{kind}"));
    VsdxBuilder::new().styles(&root_style("")).page(spec).with(media).build()
}

/// The content of the first `draw:image` of the file.
fn in_image(trip: &Trip) -> String {
    let content = content_of(&trip.bytes());
    let at = content.find("<draw:image").unwrap_or_else(|| panic!("no picture in {content}"));
    let rest = &content[at..];
    let open = rest.find('>').unwrap();
    if rest[..open].ends_with('/') { String::new() } else { rest[open + 1..rest.find("</draw:image>").unwrap()].to_owned() }
}

/// The edits every file here is saved after: the picture moved, its text put another way, and its text taken away.
fn edited(trip: &Trip) {
    trip.holds_after("shape.move", json!({ "ids": [1], "dx": 0.25, "dy": -0.125 }));
    let after = trip.holds_after("shape.set_text", json!({ "id": 1, "text": "other words" }));
    assert_eq!(text(&after, 1), "other words");
    trip.holds_after("shape.set_text", json!({ "id": 1, "text": "" }));
}

#[test]
fn the_words_of_a_picture_are_written_in_its_image_and_are_its_text_again() {
    for kind in ["png", "emf"] {
        for (words, said) in [("some words", "some words"), ("two\nlines", "two\nlines"), (" ", " ")] {
            let trip = Trip::of(&pictured(kind, &picture(kind, "", &format!("<Text>{words}</Text>"))));
            let image = in_image(&trip);
            for line in words.trim().split('\n') {
                assert!(image.contains(line), "{kind}: {line:?} in the image: {image}");
            }
            assert_eq!(text(&trip.after(), 1), said, "{kind}");
            trip.same();
            edited(&trip);
        }
    }
}

/// The rows of the text, a field of it, its margins and its place are the picture's again.
#[test]
fn the_formatting_of_a_pictures_words_comes_back() {
    let rows = concat!(
        r##"<Section N="Character"><Row IX="0"><Cell N="Color" V="#ff0000"/><Cell N="Size" V="0.25"/><Cell N="Style" V="1"/></Row><Row IX="1"><Cell N="Style" V="2"/></Row></Section>"##,
        r#"<Section N="Paragraph"><Row IX="0"><Cell N="HorzAlign" V="2"/></Row></Section>"#,
        r#"<Text><cp IX="0"/><pp IX="0"/>red <cp IX="1"/>slanted</Text>"#
    );
    let place = cells(&[
        ("TxtPinX", 1.0, "Width*0.5"),
        ("TxtPinY", -0.2, ""),
        ("TxtWidth", 1.5, ""),
        ("TxtHeight", 0.4, ""),
        ("TxtLocPinX", 0.75, "TxtWidth*0.5"),
        ("TxtLocPinY", 0.2, "TxtHeight*0.5"),
        ("LeftMargin", 0.1, ""),
        ("VerticalAlign", 0.0, ""),
    ]);
    for more in [String::new(), place] {
        let trip = Trip::of(&pictured("png", &picture("png", &more, rows)));
        assert_eq!(text(&trip.after(), 1), "red slanted");
        trip.same();
        edited(&trip);
    }
}

/// A picture with words that is turned, flipped, or a member of a turned group.
#[test]
fn a_turned_picture_and_one_in_a_group_keep_their_words() {
    let turns = [cells(&[("Angle", 0.5, "")]), cells(&[("FlipX", 1.0, "")]), cells(&[("Angle", 2.0, ""), ("FlipY", 1.0, "")])];
    for more in &turns {
        let trip = Trip::of(&pictured("png", &picture("png", more, "<Text>words</Text>")));
        assert_eq!(text(&trip.after(), 1), "words", "{more}");
        trip.same();
        edited(&trip);
    }
    let frame = cells(&[("PinX", 4.0, ""), ("PinY", 6.0, ""), ("Width", 6.0, ""), ("Height", 8.0, ""), ("LocPinX", 3.0, ""), ("LocPinY", 4.0, "")]);
    for turn in [0.0, 0.5] {
        let inner = picture("png", "", "<Text>words</Text>");
        let group =
            shape(9, r#"Type="Group" NameU="Nine" Name="Nine""#, &format!("{frame}{}<Shapes>{inner}</Shapes>", cells(&[("Angle", turn, "")])));
        let trip = Trip::of(&pictured("png", &group));
        assert_eq!(text(&trip.after(), 1), "words", "in a group turned {turn}");
        trip.same();
        edited(&trip);
    }
}

/// A picture with no text is written as it was: nothing in its image and no mark; words put on it in its file are its text.
#[test]
fn the_first_words_of_a_picture_are_written_in_its_image() {
    let trip = Trip::of(&pictured("png", &picture("png", "", "")));
    let content = content_of(&trip.bytes());
    assert!(!content.contains(":words="), "{content}");
    trip.same();
    let after = trip.holds_after("shape.set_text", json!({ "id": 1, "text": "first words" }));
    assert_eq!(text(&after, 1), "first words");
}

/// What another program does to the words of the image is seen: they are the shape's text while DiaCraft's data stands on the frame, and that program's markup where it does not.
#[test]
fn another_programs_change_of_the_words_is_read() {
    let trip = Trip::of(&pictured("png", &picture("png", "", "<Text>words</Text>")));
    let content = content_of(&trip.bytes());
    assert_eq!(content.matches("words</").count(), 1, "{content}");
    let changed = trip.with_part("content.xml", content.replacen("words</", "their words</", 1));
    assert_eq!(text(&changed, 1), "their words");
    // The mark gone, as in a file that program wrote itself.
    let at = content.find(":words=\"image\"").expect("the mark");
    let start = content[..at].rfind(' ').unwrap();
    let unmarked = format!("{}{}", &content[..start], &content[at + ":words=\"image\"".len()..]);
    assert_eq!(text(&trip.with_part("content.xml", unmarked), 1), "");
}

/// A drawing with a picture's words, a one-dimensional group and two shapes of one ID at once.
#[test]
fn a_picture_with_words_beside_two_shapes_of_one_id_is_saved() {
    let second = picture("png", "", "<Text>second</Text>").replace(r#"<Cell N="PinX" V="3"/>"#, r#"<Cell N="PinX" V="6"/>"#);
    let trip = Trip::of(&pictured("png", &[picture("png", "", "<Text>first</Text>"), second].concat()));
    let after = trip.after();
    assert_eq!((text(&after, 1), text(&after, 2)), ("first".to_owned(), "second".to_owned()));
    assert_eq!(trip.classes(), Vec::<String>::new());
    trip.saves_again();
}

/// The words another program wrote in a picture have the one place there is: a text put on that picture is refused in words, and the file stays as it was.
#[test]
fn a_text_is_not_written_over_the_words_of_another_program() {
    let trip = Trip::of(&pictured("png", &picture("png", "", "<Text>words</Text>")));
    let content = content_of(&trip.bytes());
    let at = content.find(":words=\"image\"").expect("the mark");
    let start = content[..at].rfind(' ').unwrap();
    let unmarked = format!("{}{}", &content[..start], &content[at + ":words=\"image\"".len()..]);
    let dir = Dir::new();
    let mut s = pinned();
    run(&mut s, "file.open", json!({ "path": dir.write("theirs.odg", &trip.package_with("content.xml", unmarked)) }));
    let id = s.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().id;
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "mine" }));
    let before = dir.read("theirs.odg");
    let words = s.execute("file.save", &json!({})).unwrap_err().to_string();
    assert!(words.contains("words another program wrote"), "{words}");
    assert_eq!(dir.read("theirs.odg"), before);
    // The rest of the drawing is saved, their words with it.
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "shape.move", json!({ "ids": [id], "dx": 0.5, "dy": 0.0 }));
    let said: Value = run(&mut s, "file.save", json!({}));
    assert_eq!(said["checked"]["classes"], json!([]), "{said}");
    assert!(content_of(&dir.read("theirs.odg")).contains("words</"), "their words");
}

/// An element that another program put in the image beside the words is that program's. The words are still the shape's and may change, and a file written anew from the drawing holds both.
#[test]
fn an_element_of_another_program_beside_the_words_of_a_picture_is_kept() {
    let trip = Trip::of(&pictured("png", &picture("png", "", "<Text>words</Text>")));
    let content = content_of(&trip.bytes());
    let noted = content.replacen("</draw:image>", r#"<x:note xmlns:x="urn:example:notes" x:by="a"/></draw:image>"#, 1);
    assert_ne!(noted, content);
    let dir = Dir::new();
    let mut s = pinned();
    run(&mut s, "file.open", json!({ "path": dir.write("theirs.odg", &trip.package_with("content.xml", noted)) }));
    assert_eq!(text(s.document().unwrap(), 1), "words");
    run(&mut s, "shape.set_text", json!({ "id": 1, "text": "mine" }));
    run(&mut s, "file.save", json!({}));
    run(&mut s, "file.save_as", json!({ "path": dir.path("c.diacraft") }));
    let mut s = pinned();
    run(&mut s, "file.open", json!({ "path": dir.path("c.diacraft") }));
    let said = run(&mut s, "file.save_as", json!({ "path": dir.path("d.odg") }));
    assert_eq!(said["checked"]["classes"], json!([]), "{said}");
    for file in ["theirs.odg", "d.odg"] {
        let content = content_of(&dir.read(file));
        let image = &content[content.find("<draw:image").unwrap()..content.find("</draw:image>").unwrap()];
        assert!(image.contains("mine</") && image.contains(":note "), "{file}: {image}");
        let mut again = pinned();
        run(&mut again, "file.open", json!({ "path": dir.path(file) }));
        assert_eq!(text(again.document().unwrap(), 1), "mine", "{file}");
    }
}
