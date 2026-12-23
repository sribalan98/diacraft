//! A letter the named face lacks is drawn in the face the fallback finds, and a PNG and an SVG of the page use the one face the layout
//! chose.
//!
//! A label `OK ✔ NO ✘ END` in a face with neither mark: a colour emoji face for the check mark has glyphs that are pictures with blank
//! outlines, so an SVG that names it draws the mark in a viewer while a PNG drawn from outlines draws nothing there and says nothing was left
//! out. The fallback therefore passes over a face whose glyph has no outline: the mark is drawn in a face with its outline, which the SVG names
//! too, and a mark only picture faces have is reported as `MissingGlyphs` by both.
//!
//! Every face is built in code (`diacraft_fonts::synth`), the picture face with an `sbix` table of our own making: no face of the machine
//! is read.

use diacraft_doc::{Document, RowKey, TextPart};
use diacraft_fonts::FontDb;
use diacraft_fonts::synth::SynthFont;
use diacraft_render::export::{Exported, TextMode, export_png};
use diacraft_render::{Renderer, SkipKind};
use diacraft_svg::SvgOptions;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

const ISSUE_TEXT: &str = "OK \u{2714} NO \u{2718} END";

/// The face the label names, with the letters and no mark; a face whose two marks are pictures with blank outlines, as a colour emoji face's
/// are, added before the next so that the search looks at it first; and a face with an outline for the check mark alone.
fn fonts() -> FontDb {
    let mut db = FontDb::empty();
    for face in [
        SynthFont::new("Letters").ascii(600),
        SynthFont::new("Picture Marks").pictures("\u{2714}\u{2718}", 800),
        SynthFont::new("Outline Marks").chars("\u{2714}", 700),
    ] {
        assert_eq!(db.add_font_data(face.build()).added, 1, "{}", face.family);
    }
    db
}

/// A 4 by 1 inch label at (0.5, 1) on a 5 by 3 inch page showing `text` in the face `Letters`, 0.3 inch high, in black, with no fill and no line.
fn label(text: &str) -> Document {
    let page = PageBuilder::new().cell("PageWidth", "5").cell("PageHeight", "3").cell("PageScale", "1").cell("DrawingScale", "1");
    let shape = ShapeBuilder::new(1)
        .cell("PinX", "0.5")
        .cell("PinY", "1")
        .cell("Width", "4")
        .cell("Height", "1")
        .cell("LocPinX", "0")
        .cell("LocPinY", "0")
        .cell("FillPattern", "0")
        .cell("LinePattern", "0")
        .row_cell("Character", None, RowKey::Ix(0), "Font", "Letters")
        .row_cell("Character", None, RowKey::Ix(0), "Size", "0.3")
        .row_cell("Character", None, RowKey::Ix(0), "Color", "#000000")
        .text_parts(vec![TextPart::Cp(0), TextPart::Chars(text.into())]);
    DocBuilder::new().page(1, page.shape(shape)).build()
}

/// The faces of the Mac case: `Letters`; a face shaped as the Mac's colour emoji face, whose check mark is a picture
/// with a `glyf` outline of two one-point contours at the corners of its box (no area) and which has no cross, added first so that the
/// search looks at it first; and a face with outlines for both marks, as the Mac's monospaced face has.
fn point_fonts() -> FontDb {
    let mut db = FontDb::empty();
    for face in [
        SynthFont::new("Letters").ascii(600),
        SynthFont::new("Point Marks").point_pictures("\u{2714}", 800),
        SynthFont::new("Outline Both").chars("\u{2714}\u{2718}", 700),
    ] {
        assert_eq!(db.add_font_data(face.build()).added, 1, "{}", face.family);
    }
    db
}

fn svg(doc: &Document) -> (String, Exported) {
    svg_in(fonts(), doc)
}

fn svg_in(fonts: FontDb, doc: &Document) -> (String, Exported) {
    let options = SvgOptions { text: TextMode::AsText, ..SvgOptions::default() };
    let made = diacraft_svg::export_page(&mut Renderer::with_fonts(fonts), doc, 1, &options).expect("the SVG is written");
    (String::from_utf8(made.bytes.clone()).expect("an SVG is text"), made)
}

fn png(doc: &Document) -> Exported {
    png_in(fonts(), doc)
}

fn png_in(fonts: FontDb, doc: &Document) -> Exported {
    export_png(&mut Renderer::with_fonts(fonts), doc, 1, 96.0).expect("the PNG is written")
}

/// The pixels of a PNG that are not white paper.
fn ink(exported: &Exported) -> usize {
    let mut reader = png::Decoder::new(std::io::Cursor::new(exported.bytes.as_slice())).read_info().expect("a PNG");
    let mut buf = vec![0; reader.output_buffer_size().expect("a size")];
    let info = reader.next_frame(&mut buf).expect("a frame");
    let step = info.color_type.samples();
    buf[..info.buffer_size()].chunks(step).filter(|p| p.iter().take(3).any(|v| *v < 200)).count()
}

/// The `<text>` elements of an SVG whose letters are `letters`, as written.
fn texts_of<'a>(svg: &'a str, letters: &str) -> Vec<&'a str> {
    svg.split("<text ").filter(|t| t.split('>').nth(1).is_some_and(|rest| rest.starts_with(&format!("{letters}</text")))).collect()
}

#[test]
fn the_issues_text_names_and_draws_the_outline_face_for_the_check_and_says_the_cross_is_missing_in_the_png_and_the_svg() {
    let doc = label(ISSUE_TEXT);
    let (file, svg_export) = svg(&doc);
    let check = texts_of(&file, "\u{2714}");
    assert_eq!(check.len(), 1, "the check mark is one run of text: {file}");
    assert!(check[0].contains("font-family=\"&apos;Outline Marks&apos;, sans-serif\""), "the SVG names the face with the outline: {}", check[0]);
    assert!(!file.contains("Picture Marks"), "no run is set in the picture face: {file}");
    assert_eq!(svg_export.count(SkipKind::MissingGlyphs), 1, "the cross, which only the picture face has: {:?}", svg_export.skipped);

    let png_export = png(&doc);
    assert_eq!(png_export.count(SkipKind::MissingGlyphs), 1, "the PNG says what the SVG says: {:?}", png_export.skipped);
}

#[test]
fn a_mark_the_picture_face_and_an_outline_face_both_have_is_drawn_in_the_png_and_named_in_the_svg() {
    // The check mark alone: the picture face has it as a picture, the outline face as a box. The PNG has ink.
    let doc = label("\u{2714}");
    let pic = png(&doc);
    assert!(ink(&pic) > 100, "the check mark is drawn: {} pixels of ink", ink(&pic));
    assert!(pic.skipped.iter().all(|s| s.kind != SkipKind::MissingGlyphs), "{:?}", pic.skipped);
    let (file, made) = svg(&doc);
    assert_eq!(texts_of(&file, "\u{2714}").len(), 1, "{file}");
    assert!(file.contains("font-family=\"&apos;Outline Marks&apos;, sans-serif\""), "{file}");
    assert!(made.skipped.iter().all(|s| s.kind != SkipKind::MissingGlyphs), "{:?}", made.skipped);
}

#[test]
fn a_mark_only_the_picture_face_has_is_missing_in_both_and_its_box_is_drawn() {
    let doc = label("\u{2718}");
    let pic = png(&doc);
    assert_eq!(pic.count(SkipKind::MissingGlyphs), 1, "{:?}", pic.skipped);
    assert!(ink(&pic) > 0, "the named face's missing-glyph box is drawn where the mark is");
    let (file, made) = svg(&doc);
    assert_eq!(made.count(SkipKind::MissingGlyphs), 1, "{:?}", made.skipped);
    assert!(!file.contains("Picture Marks"), "{file}");
}

#[test]
fn a_mark_whose_picture_has_only_points_for_an_outline_is_drawn_in_the_png_in_the_face_the_svg_names() {
    // The Mac's faces, on every system: the PNG has ink where the check mark is, the SVG names the face the PNG draws and not the colour face, and
    // nothing is reported.
    let doc = label("\u{2714}");
    let pic = png_in(point_fonts(), &doc);
    assert!(ink(&pic) > 100, "the check mark is drawn: {} pixels of ink", ink(&pic));
    assert!(pic.skipped.iter().all(|s| s.kind != SkipKind::MissingGlyphs), "{:?}", pic.skipped);
    let (file, made) = svg_in(point_fonts(), &doc);
    assert_eq!(texts_of(&file, "\u{2714}").len(), 1, "{file}");
    assert!(file.contains("font-family=\"&apos;Outline Both&apos;, sans-serif\""), "the SVG names the face the PNG draws: {file}");
    assert!(!file.contains("Point Marks"), "{file}");
    assert!(made.skipped.iter().all(|s| s.kind != SkipKind::MissingGlyphs), "{:?}", made.skipped);
}

#[test]
fn the_issues_text_on_the_mac_draws_both_marks_in_one_outline_face_in_the_png_and_the_svg() {
    let doc = label(ISSUE_TEXT);
    let (file, made) = svg_in(point_fonts(), &doc);
    for mark in ["\u{2714}", "\u{2718}"] {
        let runs = texts_of(&file, mark);
        assert_eq!(runs.len(), 1, "{mark} is one run of text: {file}");
        assert!(runs[0].contains("font-family=\"&apos;Outline Both&apos;, sans-serif\""), "{mark}: {}", runs[0]);
    }
    assert_eq!(made.count(SkipKind::MissingGlyphs), 0, "{:?}", made.skipped);
    let pic = png_in(point_fonts(), &doc);
    assert_eq!(pic.count(SkipKind::MissingGlyphs), 0, "{:?}", pic.skipped);
    // The marks are drawn: the issue's text has more ink than the same text with the marks left out.
    let without = png_in(point_fonts(), &label("OK   NO   END"));
    assert!(ink(&pic) > ink(&without) + 100, "the marks add ink: {} against {}", ink(&pic), ink(&without));
}
