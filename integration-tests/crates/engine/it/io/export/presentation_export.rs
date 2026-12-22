//! `file.export` with a `.pptx` name: the drawing as a presentation (the vectors). Every file is read back with
//! DiaCraft's own package and XML readers; the writer's own tests hold the fit, the dates and the property types (`crates/pptx`).

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use diacraft_doc::RowKey;
use diacraft_engine::{EngineError, Session};
use diacraft_opc::xml::{El, Node, parse};
use diacraft_opc::{Limits, Package};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use diacraft_testkit::package::{PageSpec, Pkg, VsdxBuilder, cell, shape};
use proptest::prelude::*;
use serde_json::{Value, json};

use crate::{blank_session, check_session, run, snapshot};

const TABLE: &str = include_str!("presentation_export.tsv");

/// 18:30:00 UTC on 12 December 2026.
const NOW: i64 = 1_797_100_200;
const NOW_TEXT: &str = "2026-12-12T18:30:00Z";

/// A scratch folder under `TMPDIR`, removed on drop.
struct Dir(PathBuf);

/// The colours a picture of the tests is told by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ink {
    /// Every pixel is white.
    Blank,
    /// The grey of the background's square is in it.
    Grey,
}

/// A page of a drawing built at random: its name, its size on paper, whether it is a background, whether it is marked hidden, its alt text and the label of its one shape.
type BuiltPage = (String, (f64, f64), bool, bool, Option<String>, String);

impl Dir {
    fn new() -> Dir {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("diacraft-engine-pptx-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir_all(&dir).unwrap();
        Dir(dir)
    }

    fn path(&self, name: &str) -> String {
        self.0.join(name).to_str().unwrap().to_owned()
    }

    fn files(&self) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(&self.0).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        names.sort();
        names
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn rows(case: &str, count: usize) -> Vec<diacraft_testkit_base::tsv::Row> {
    let rows: Vec<_> = diacraft_testkit_base::tsv::rows(TABLE).into_iter().filter(|row| row.get("case") == case).collect();
    assert_eq!(rows.len(), count, "{case}");
    rows
}

fn leak(text: &str) -> &'static str {
    Box::leak(text.to_owned().into_boxed_str())
}

fn table_pairs(case: &str, count: usize) -> Vec<(String, String)> {
    rows(case, count).iter().map(|row| (row.get("name").to_owned(), row.get("value").to_owned())).collect()
}

fn custom_rows(case: &str, count: usize) -> Vec<(&'static str, &'static str, &'static str)> {
    rows(case, count).iter().map(|row| (leak(row.get("name")), leak(row.get("type")), leak(row.get("value")))).collect()
}

/// The drawing `bytes` opened from `plan.vsdx`, with the clock at [`NOW`].
fn open(dir: &Dir, bytes: &[u8]) -> Session {
    std::fs::write(dir.path("plan.vsdx"), bytes).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": dir.path("plan.vsdx")}));
    s.pin_clock(Some(NOW));
    s
}

/// Exports with `params` to `deck.pptx`, and reads the file back.
fn export(s: &mut Session, dir: &Dir, mut params: Value) -> (Value, Package) {
    params["path"] = json!(dir.path("deck.pptx"));
    let answer = run(s, "file.export", params);
    let bytes = std::fs::read(dir.path("deck.pptx")).unwrap();
    assert_eq!(answer["bytes"].as_u64(), Some(bytes.len() as u64));
    (answer, Package::read(&bytes, &Limits::default()).unwrap())
}

fn fails(s: &mut Session, params: Value) -> EngineError {
    s.execute("file.export", &params).unwrap_err()
}

fn tree(package: &Package, part: &str) -> El {
    parse(package.part(part).unwrap_or_else(|| panic!("no part {part}"))).unwrap()
}

fn all(root: &El) -> Vec<&El> {
    let mut found = vec![root];
    let mut at = 0;
    while let Some(el) = found.get(at).copied() {
        found.extend(el.elements());
        at += 1;
    }
    found
}

fn find<'a>(root: &'a El, name: &str) -> &'a El {
    all(root).into_iter().find(|el| el.name == name).unwrap_or_else(|| panic!("no {name}"))
}

/// The titles of the slides, in the order of the presentation.
fn titles(package: &Package) -> Vec<String> {
    let rels = package.rels("/ppt/presentation.xml").unwrap();
    let presentation = tree(package, "/ppt/presentation.xml");
    all(&presentation)
        .into_iter()
        .filter(|el| el.name == "p:sldId")
        .map(|el| {
            let rel = rels.items.iter().find(|row| Some(row.id.as_str()) == el.attr("r:id")).unwrap();
            find(&tree(package, rel.target.as_deref().unwrap()), "a:t").text()
        })
        .collect()
}

/// The size of a slide's picture and its pixels, which are all opaque.
fn pixels(package: &Package, number: usize) -> (u32, u32, Vec<u8>) {
    let bytes = package.part(&format!("/ppt/media/image{number}.png")).unwrap();
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes)).read_info().unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut pixels).unwrap();
    assert_eq!(info.color_type, png::ColorType::Rgba);
    pixels.truncate(info.buffer_size());
    assert!(pixels.as_chunks::<4>().0.iter().all(|pixel| pixel[3] == 255), "the paper is opaque");
    (info.width, info.height, pixels)
}

/// The size of a slide's picture and what is on it.
fn picture(package: &Package, number: usize) -> (u32, u32, Ink) {
    let (width, height, pixels) = pixels(package, number);
    let pixels = pixels.as_chunks::<4>().0;
    let ink = if pixels.iter().all(|pixel| *pixel == [255; 4]) {
        Ink::Blank
    } else {
        assert!(pixels.contains(&[192, 192, 192, 255]), "nothing but the grey square is drawn");
        Ink::Grey
    };
    (width, height, ink)
}

fn size_cells(width: f64, height: f64) -> String {
    cell("PageWidth", &width.to_string()) + &cell("PageHeight", &height.to_string()) + &cell("PageScale", "1") + &cell("DrawingScale", "1")
}

fn alt_row(name: &str, text: &str) -> String {
    format!("<Section N=\"User\"><Row N=\"{name}\"><Cell N=\"Value\" V=\"{text}\" U=\"STR\"/></Row></Section>")
}

fn core(fields: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:dcterms="http://purl.org/dc/terms/" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">{fields}</cp:coreProperties>"#
    )
}

fn created(date: &str) -> String {
    format!(r#"<dcterms:created xsi:type="dcterms:W3CDTF">{date}</dcterms:created>"#)
}

/// A filled square with no line, half an inch a side.
fn grey_square() -> String {
    let corner = |row: &str, ix: u32, x: &str, y: &str| format!("<Row T=\"{row}\" IX=\"{ix}\">{}{}</Row>", cell("X", x), cell("Y", y));
    let cells = rows("grey_square_cells", 7);
    let cells: String = cells.iter().map(|row| cell(row.get("name"), row.get("value"))).collect();
    let path =
        corner("MoveTo", 1, "0", "0") + &corner("LineTo", 2, "0.5", "0") + &corner("LineTo", 3, "0.5", "0.5") + &corner("LineTo", 4, "0", "0.5");
    shape(
        1,
        &format!(
            "{cells}{}{}<Section N=\"Geometry\" IX=\"0\">{path}{}</Section>",
            cell("FillPattern", "1"),
            cell("FillForegnd", "#C0C0C0"),
            corner("LineTo", 5, "0", "0")
        ),
    )
}

/// The drawing: `Ground` on the background `BG`, which holds a grey square, `Empty`, `Draft`, which is marked hidden, and `First`. `marked` are the pages that are marked.
fn four_pages(marked: &[u32]) -> Vec<u8> {
    let sheet = |id: u32| size_cells(4.0, 3.0) + &if marked.contains(&id) { cell("UIVisibility", "1") } else { String::new() };
    VsdxBuilder::new()
        .page(PageSpec::new(5, "BG").sheet(&sheet(5)).attrs(" Background=\"1\"").shapes(&grey_square()))
        .page(PageSpec::new(1, "Ground").sheet(&sheet(1)).attrs(" BackPage=\"5\""))
        .page(PageSpec::new(2, "Empty").sheet(&sheet(2)))
        .page(PageSpec::new(3, "Draft").sheet(&sheet(3)))
        .page(PageSpec::new(4, "First").sheet(&sheet(4)))
        .build()
}

/// One part as a tree that can be compared: no white space between elements, the attributes in order of name.
fn plain(el: &El, sorted: bool) -> El {
    let mut attrs = el.attrs.clone();
    attrs.sort();
    let mut children: Vec<Node> =
        if el.elements().next().is_some() { el.elements().map(|child| Node::El(plain(child, false))).collect() } else { el.children.clone() };
    if sorted {
        children.sort_by_key(|child| format!("{child:?}"));
    }
    El { name: el.name.clone(), attrs, children }
}

/// The whole of a one-slide deck, part by part.
#[test]
fn a_one_page_drawing_is_the_whole_one_slide_deck() {
    let dir = Dir::new();
    let fields = [
        "<dc:title>Garden plan</dc:title><dc:creator>Ada Example</dc:creator><cp:lastModifiedBy>Ben Example</cp:lastModifiedBy><cp:category></cp:category>",
        &created("2026-11-03T09:15:00Z"),
    ];
    let sheet = size_cells(11.0, 8.5) + &alt_row("visAltDescription", "Floor plan of the ground floor");
    let drawing = VsdxBuilder::new().core(&core(&fields.concat())).page(PageSpec::new(1, "Ground & garden").sheet(&sheet)).build();
    let mut s = open(&dir, &drawing);
    assert_eq!(&*s.document().unwrap().pages.get(0).unwrap().name, "Ground & garden");
    let (answer, package) = export(&mut s, &dir, json!({}));
    let expected = parse(include_bytes!("presentation_export/one_slide.xml")).unwrap();
    let mut names = vec!["/ppt/media/image1.png".to_owned()];
    for part in expected.elements() {
        let name = part.attr("name").unwrap();
        // The order of the rows of types, relationships and properties means nothing.
        let sorted = name.starts_with("/[") || name.starts_with("/docProps/") || name.ends_with(".rels");
        let root = part.elements().next().unwrap();
        let written = if name == "/[Content_Types].xml" {
            parse(package.content_types_bytes()).unwrap()
        } else {
            names.push(name.to_owned());
            tree(&package, name)
        };
        assert_eq!(plain(&written, sorted), plain(root, sorted), "{name}");
    }
    names.sort();
    let mut parts: Vec<String> = package.parts().map(str::to_owned).collect();
    parts.sort();
    assert_eq!(parts, names, "these parts and no other");
    assert_eq!((answer["width"].as_u64(), answer["height"].as_u64()), (Some(12_192_000), Some(6_858_000)));
    assert_eq!(answer["format"], "pptx");
    assert!(answer["out"].as_str().unwrap().ends_with("deck.pptx"));
    // The picture is the page at its own proportions, on white paper.
    assert_eq!(picture(&package, 1), (2_400, 1_855, Ink::Blank));
}

/// A slide for each page, a hidden one for the page that is marked, the background behind the page that uses it, and nothing of the drawing changed.
#[test]
fn every_page_is_a_slide_and_a_marked_page_a_hidden_one() {
    let dir = Dir::new();
    let mut s = open(&dir, &four_pages(&[3]));
    let before = snapshot(&s);
    let (answer, package) = export(&mut s, &dir, json!({}));
    assert_eq!(answer["slides"], 4);
    let named = |id: u32, name: &str| json!({"id": id, "name": name});
    assert_eq!(answer["pages"], json!([named(1, "Ground"), named(2, "Empty"), named(3, "Draft"), named(4, "First")]));
    assert_eq!(answer["hidden"], json!([named(3, "Draft")]));
    assert_eq!(answer["properties_left_out"], json!([]));
    assert!(answer["skipped"].is_array());
    assert_eq!(titles(&package), ["Ground", "Empty", "Draft", "First"]);
    for (number, show, ink) in [(1, None, Ink::Grey), (2, None, Ink::Blank), (3, Some("0"), Ink::Blank), (4, None, Ink::Blank)] {
        assert_eq!(tree(&package, &format!("/ppt/slides/slide{number}.xml")).attr("show"), show, "slide {number}");
        assert_eq!(picture(&package, number), (2_400, 1_800, ink), "slide {number}");
    }
    let app = tree(&package, "/docProps/app.xml");
    assert_eq!((find(&app, "Slides").text(), find(&app, "HiddenSlides").text()), ("4".to_owned(), "1".to_owned()));
    let after = snapshot(&s);
    assert_eq!((after.document, after.undo_steps, after.revision), (before.document, before.undo_steps, before.revision));
    assert!(!s.is_dirty());
    assert_eq!(dir.files(), ["deck.pptx", "plan.vsdx"], "one file, and no temporary file left");
    check_session(&s).unwrap();
}

/// The pages asked for, in the order of the drawing; a background page that is named is a slide.
#[test]
fn the_pages_asked_for_are_the_slides() {
    let dir = Dir::new();
    let mut s = open(&dir, &four_pages(&[3]));
    let (answer, package) = export(&mut s, &dir, json!({"pages": [4, 3]}));
    assert_eq!(titles(&package), ["Draft", "First"]);
    assert_eq!(answer["hidden"], json!([{"id": 3, "name": "Draft"}]));
    assert_eq!(tree(&package, "/ppt/slides/slide1.xml").attr("show"), Some("0"));
    let (answer, package) = export(&mut s, &dir, json!({"page": 5}));
    assert_eq!(titles(&package), ["BG"]);
    assert_eq!(answer["hidden"], json!([]));
    let (_, package) = export(&mut s, &dir, json!({"pages": "all"}));
    assert_eq!(titles(&package).len(), 4);
}

/// A drawing whose pages are all marked is a deck of hidden slides.
#[test]
fn a_drawing_of_marked_pages_is_a_deck_of_hidden_slides() {
    let dir = Dir::new();
    let mut s = open(&dir, &four_pages(&[1, 2, 3, 4]));
    let (answer, package) = export(&mut s, &dir, json!({}));
    assert_eq!(answer["hidden"].as_array().unwrap().len(), 4);
    for number in 1..=4 {
        assert_eq!(tree(&package, &format!("/ppt/slides/slide{number}.xml")).attr("show"), Some("0"));
    }
    assert_eq!(find(&tree(&package, "/docProps/app.xml"), "HiddenSlides").text(), "4");
}

/// The picture is described by the page's alt text: its description, else its title, else the page's name.
#[test]
fn a_picture_is_described_by_the_pages_alt_text() {
    let dir = Dir::new();
    let page = |id, name: &str, rows: &str| PageSpec::new(id, name).sheet(&(size_cells(4.0, 3.0) + rows));
    let both = "<Section N=\"User\"><Row N=\"visAltText\"><Cell N=\"Value\" V=\"Short\" U=\"STR\"/></Row><Row N=\"visAltDescription\"><Cell N=\"Value\" V=\"Line 1&#10;Line 2\" U=\"STR\"/></Row></Section>";
    let drawing = VsdxBuilder::new()
        .page(page(1, r#"<b>A & "B"</b>"#, both))
        .page(page(2, "Titled", &alt_row("visAltText", "Short")))
        .page(page(3, "Plain", &alt_row("visAltDescription", "  ")))
        .build();
    let mut s = open(&dir, &drawing);
    let (_, package) = export(&mut s, &dir, json!({}));
    assert_eq!(titles(&package), [r#"<b>A & "B"</b>"#, "Titled", "Plain"]);
    for row in rows("alt_texts", 3) {
        let (number, expected) = (row.i64("number"), row.get("expected"));
        let slide = tree(&package, &format!("/ppt/slides/slide{number}.xml"));
        assert_eq!(find(&slide, "p:nvPicPr").child("cNvPr").unwrap().attr("descr"), Some(expected), "slide {number}");
    }
}

fn fields(package: &Package, part: &str) -> Vec<(String, String)> {
    tree(package, part).elements().map(|el| (el.name.clone(), el.text())).collect()
}

fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter().map(|(name, text)| ((*name).to_owned(), (*text).to_owned())).collect()
}

/// Every property of the drawing is in the deck, and no folder of the person's is.
#[test]
fn the_deck_holds_every_property_a_save_writes() {
    let dir = Dir::new();
    let wanted = table_pairs("properties", 9);
    let given: String = wanted.iter().map(|(name, text)| format!("<{name}>{text}</{name}>")).collect();
    let app = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/extended-properties"><Manager>Cy Example</Manager><Company>Example Works</Company><HyperlinkBase>https://example.org/</HyperlinkBase><AppVersion>16.0000</AppVersion></Properties>"#;
    let drawing = VsdxBuilder::new()
        .core(&core(&(given + &created("2026-11-03T09:15:00Z"))))
        .app(app)
        .page(PageSpec::new(1, "Ground").sheet(&size_cells(4.0, 3.0)))
        .build();
    let mut s = open(&dir, &drawing);
    let (_, package) = export(&mut s, &dir, json!({}));
    let mut expected = wanted.clone();
    let mut dates = table_pairs("saved_core_dates", 1);
    dates.extend(pairs(&[("dcterms:modified", NOW_TEXT)]));
    expected.extend(dates);
    expected.sort();
    let mut written = fields(&package, "/docProps/core.xml");
    written.sort();
    assert_eq!(written, expected);
    assert_eq!(fields(&package, "/docProps/app.xml"), table_pairs("app_fields", 6));
    let folder = dir.0.to_str().unwrap();
    for part in package.parts().filter(|name| !name.ends_with(".png")) {
        assert!(!std::str::from_utf8(package.part(part).unwrap()).unwrap().contains(folder), "{part} names a folder of the person's");
    }
}

/// A new drawing has its title and the time, and a date the schema does not take is not copied.
#[test]
fn a_new_drawing_has_the_time_of_the_export_and_a_damaged_date_is_not_copied() {
    let dir = Dir::new();
    let mut s = blank_session();
    s.pin_clock(Some(NOW));
    s.edit("No creation date", |doc| {
        let mut props = (*doc.props).clone();
        props.created = None;
        doc.props = std::sync::Arc::new(props);
        Ok(())
    })
    .unwrap();
    let (_, package) = export(&mut s, &dir, json!({}));
    let mut now = table_pairs("new_now_fields", 1);
    now.extend(pairs(&[("dcterms:created", NOW_TEXT), ("dcterms:modified", NOW_TEXT)]));
    assert_eq!(fields(&package, "/docProps/core.xml"), now);
    assert_eq!(fields(&package, "/docProps/app.xml"), table_pairs("new_drawing_fields", 3));
    assert!(package.part("/docProps/custom.xml").is_none());

    let damaged = core(&(created("yesterday") + "<cp:lastPrinted>2026-11-20</cp:lastPrinted>"));
    let mut s = open(&dir, &VsdxBuilder::new().core(&damaged).page(PageSpec::new(1, "A").sheet(&size_cells(4.0, 3.0))).build());
    let (_, package) = export(&mut s, &dir, json!({}));
    let written = fields(&package, "/docProps/core.xml");
    let mut want = table_pairs("damaged_core_fields", 1);
    want.extend(pairs(&[("dcterms:created", NOW_TEXT), ("dcterms:modified", NOW_TEXT)]));
    assert_eq!(written, want);
}

/// The custom properties `rows` (name, type, value) of a drawing of one page, exported.
fn with_custom(dir: &Dir, rows: &[(&str, &str, &str)]) -> (Value, Package) {
    let rows: String = rows
        .iter()
        .enumerate()
        .map(|(at, (name, ty, value))| {
            let value = if *ty == "vector" {
                "<vt:vector size=\"1\" baseType=\"lpwstr\"><vt:lpwstr>a</vt:lpwstr></vt:vector>".to_owned()
            } else {
                format!("<vt:{ty}>{value}</vt:{ty}>")
            };
            format!(r#"<property fmtid="{{D5CDD505-2E9C-101B-9397-08002B2CF9AE}}" pid="{}" name="{name}">{value}</property>"#, at + 2)
        })
        .collect();
    let custom = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/custom-properties" xmlns:vt="http://schemas.openxmlformats.org/officeDocument/2006/docPropsVTypes">{rows}</Properties>"#
    );
    let extra = Pkg::new().part("/docProps/custom.xml", "application/vnd.openxmlformats-officedocument.custom-properties+xml", &custom).rel(
        "/",
        "rId9",
        "http://schemas.openxmlformats.org/officeDocument/2006/relationships/custom-properties",
        "docProps/custom.xml",
    );
    let mut s = open(dir, &VsdxBuilder::new().page(PageSpec::new(1, "A").sheet(&size_cells(4.0, 3.0))).with(extra).build());
    export(&mut s, dir, json!({}))
}

/// The custom properties with a place in a deck, those without one named, and those that steer the program that opens a `.vsdx` neither.
#[test]
fn the_custom_properties_of_the_drawing_are_in_the_deck() {
    let dir = Dir::new();
    let (answer, package) = with_custom(&dir, &custom_rows("custom_rows", 8));
    let root = tree(&package, "/docProps/custom.xml");
    let written: Vec<(String, String, String, String)> = root
        .elements()
        .map(|el| {
            let value = el.elements().next().unwrap();
            (el.attr("pid").unwrap().to_owned(), el.attr("name").unwrap().to_owned(), value.name.clone(), value.text())
        })
        .collect();
    let expected: Vec<(String, String, String, String)> = rows("written_custom", 5)
        .iter()
        .map(|row| (row.get("pid").to_owned(), row.get("name").to_owned(), row.get("type").to_owned(), row.get("value").to_owned()))
        .collect();
    assert_eq!(written, expected);
    assert_eq!(answer["properties_left_out"], json!(["plot", "Parts"]));
    for part in package.parts().filter(|name| !name.ends_with(".png")) {
        assert!(!std::str::from_utf8(package.part(part).unwrap()).unwrap().contains("BuildNumberEdited"), "{part}");
    }

    let (answer, package) = with_custom(&dir, &[("BuildNumberEdited", "i4", "1073745925")]);
    assert_eq!(answer["properties_left_out"], json!([]));
    assert!(package.part("/docProps/custom.xml").is_none());
    assert_eq!(package.rels("/").unwrap().len(), 3);
    assert_eq!(package.content_type("/docProps/custom.xml"), Some("application/xml"), "no row of its own");
}

/// The name in any case, and what a presentation does not take, refused in words with nothing written.
#[test]
fn what_a_presentation_does_not_take_is_refused_and_nothing_is_written() {
    let dir = Dir::new();
    let mut s = open(&dir, &four_pages(&[3]));
    let deck = dir.path("deck.pptx");
    let before = snapshot(&s);
    for (params, word) in [
        (json!({"path": deck, "dpi": 300}), "`dpi`"),
        (json!({"path": deck, "text": "outlines"}), "`text`"),
        (json!({"path": deck, "transparent": true}), "`transparent`"),
        (json!({"path": deck, "compressed": true}), "`compressed`"),
        (json!({"path": deck, "title": "Plan"}), "`title`"),
        (json!({"path": deck, "details": false}), "`details`"),
        (json!({"path": deck, "page": 1, "pages": [1]}), "cannot be given together"),
        (json!({"path": deck, "pages": []}), "names no page"),
        (json!({"path": deck, "page": 99}), "no page has id 99"),
        (json!({"path": deck, "pages": vec![1; 1_001]}), "more than 1000 pages"),
        (json!({"path": dir.path("deck.pptm")}), "must end in"),
        (json!({"path": dir.path("deck.ppt")}), "must end in"),
    ] {
        let error = fails(&mut s, params.clone());
        assert!(error.to_string().contains(word), "{params}: {error}");
        assert_eq!(dir.files(), ["plan.vsdx"], "{params}");
    }
    let after = snapshot(&s);
    assert_eq!((after.document, after.undo_steps, after.revision), (before.document, before.undo_steps, before.revision));
    assert!(!s.is_dirty());
    run(&mut s, "file.export", json!({"path": dir.path("deck.PPTX")}));
    assert!(std::fs::read(dir.path("deck.PPTX")).unwrap().starts_with(b"PK"));
}

/// A drawing whose pages are all backgrounds exports its first, as a picture does.
#[test]
fn a_drawing_of_backgrounds_exports_the_first() {
    let dir = Dir::new();
    let page = |id, name: &str| PageSpec::new(id, name).sheet(&size_cells(4.0, 3.0)).attrs(" Background=\"1\"");
    let mut s = open(&dir, &VsdxBuilder::new().page(page(1, "One")).page(page(2, "Two")).build());
    let (_, package) = export(&mut s, &dir, json!({}));
    assert_eq!(titles(&package), ["One"]);
}

/// A page that cannot be drawn ends the export and is named, and the file that was there stays.
#[test]
fn a_page_with_no_size_ends_the_export_and_is_named() {
    let dir = Dir::new();
    let drawing = VsdxBuilder::new()
        .page(PageSpec::new(1, "Good").sheet(&size_cells(4.0, 3.0)))
        .page(PageSpec::new(2, "No size").sheet(&size_cells(0.0, 3.0)))
        .build();
    let mut s = open(&dir, &drawing);
    std::fs::write(dir.path("deck.pptx"), b"earlier").unwrap();
    let error = fails(&mut s, json!({"path": dir.path("deck.pptx")}));
    assert!(error.to_string().contains("the page \"No size\" could not be drawn"), "{error}");
    assert_eq!(std::fs::read(dir.path("deck.pptx")).unwrap(), b"earlier");
}

/// A deck of many pages is not refused, and its pictures are no smaller than those of a deck of one.
#[test]
fn a_deck_of_250_pages_has_pictures_as_large_as_a_deck_of_one() {
    let dir = Dir::new();
    let mut drawing = VsdxBuilder::new();
    for id in 1..=250 {
        let mark = if id % 25 == 0 { cell("UIVisibility", "1") } else { String::new() };
        drawing = drawing.page(PageSpec::new(id, &format!("Page {id}")).sheet(&(size_cells(8.5, 8.5) + &mark)));
    }
    let mut s = open(&dir, &drawing.build());
    let (answer, package) = export(&mut s, &dir, json!({}));
    assert_eq!(answer["slides"], 250);
    assert_eq!(answer["hidden"].as_array().unwrap().len(), 10);
    for number in 1..=250 {
        let png = package.part(&format!("/ppt/media/image{number}.png")).unwrap();
        // The width and the height, which the first chunk starts with.
        assert_eq!(png.get(16..24), Some([2_400_u32.to_be_bytes(), 2_400_u32.to_be_bytes()].concat().as_slice()), "slide {number}");
    }
}

fn built_page() -> impl Strategy<Value = BuiltPage> {
    let name = "[^\\x00-\\x1f]{1,40}|[ -~]{30,255}";
    (name, (0.05..60.0_f64, 0.05..60.0_f64), prop::bool::weighted(0.25), prop::bool::weighted(0.3), prop::option::of("\\PC{0,60}"), "\\PC{0,30}")
}

proptest! {
    // Each page is a picture of 2,400 pixels, so the cases are few.
    #![proptest_config(ProptestConfig { cases: 10, .. ProptestConfig::default() })]

    /// Any drawing exports as a deck that reads back: a slide for each page that is not a background (or for the first page, when all are), with its name, its mark and its description.
    #[test]
    fn any_drawing_is_a_deck_of_its_pages(pages in prop::collection::vec(built_page(), 1..4)) {
        let dir = Dir::new();
        let mut doc = DocBuilder::new();
        for (id, (name, (width, height), background, hidden, alt, label)) in (1..).zip(&pages) {
            let shape = ShapeBuilder::new(1).cell("PinX", "1").cell("PinY", "1").cell("Width", "1").cell("Height", "1").text(label);
            let mut page = PageBuilder::new().name(name).cell("PageWidth", &width.to_string()).cell("PageHeight", &height.to_string()).shape(shape);
            page = if *background { page.background() } else { page };
            page = if *hidden { page.cell("UIVisibility", "1") } else { page };
            page = match alt {
                Some(alt) => page.row_cell("User", None, RowKey::name("visAltDescription"), "Value", alt),
                None => page,
            };
            doc = doc.page(id, page);
        }
        let mut s = Session::with_test_document(doc.build()).unwrap();
        let (answer, package) = export(&mut s, &dir, json!({}));
        let mut slides: Vec<&BuiltPage> = pages.iter().filter(|page| !page.2).collect();
        if slides.is_empty() {
            slides = pages.iter().take(1).collect();
        }
        prop_assert_eq!(answer["slides"].as_u64(), Some(slides.len() as u64));
        prop_assert_eq!(answer["hidden"].as_array().unwrap().len(), slides.iter().filter(|page| page.3).count());
        for (number, (name, (width, height), _, hidden, alt, _)) in (1..).zip(slides) {
            let slide = tree(&package, &format!("/ppt/slides/slide{number}.xml"));
            let expected: String = name.chars().map(|c| if c.is_control() || matches!(c, '\u{fffe}' | '\u{ffff}') { ' ' } else { c }).collect();
            prop_assert_eq!(find(&slide, "a:t").text(), expected);
            prop_assert_eq!(slide.attr("show"), hidden.then_some("0"));
            let described = alt.as_ref().is_some_and(|alt| !alt.trim().is_empty());
            let description = find(&slide, "p:nvPicPr").child("cNvPr").unwrap().attr("descr").unwrap().to_owned();
            prop_assert!(!described || Some(&description) == alt.as_ref(), "{description}");
            let (wide, high, _) = pixels(&package, number);
            prop_assert_eq!(wide.max(high), 2_400, "{} by {}", width, height);
        }
    }
}
