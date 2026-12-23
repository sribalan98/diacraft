//! A page's measurement units on open and on save (vectors). Every file is built in code, and the region
//! is given to [`show_in`] by each test: the gate runs with a metric locale, so a test that read the system's would see only one.

use diacraft_doc::{CellAddr, Document, Resolver, SheetRef};
use diacraft_mxfile::write_file::FileLimits;
use diacraft_mxfile::{Limits, Read, Report};
use serde_json::{Value as Json, json};

use super::*;
use crate::stencil::Units;

/// The page sheet cells in [`PAGE_LENGTHS`]' order.
const NAMES: [&str; 8] = PAGE_LENGTHS;

/// An A4 page in px, as DiaCraft's writer gives it.
const A4: (&str, &str) = ("826.77", "1169.29");
/// A Letter page in px.
const LETTER: (&str, &str) = ("850", "1100");

/// A file of one `diagram` for each of `pages`, each given the attributes of its `diagram` element and of its model.
fn file_of(pages: &[(&str, &str)]) -> Vec<u8> {
    let pages: String = pages
        .iter()
        .enumerate()
        .map(|(i, (diagram, model))| {
            format!(r#"<diagram name="P{i}" {diagram}><mxGraphModel {model}><root><mxCell id="0"/><mxCell id="1" parent="0"/></root></mxGraphModel></diagram>"#)
        })
        .collect();
    format!("<mxfile>{pages}</mxfile>").into_bytes()
}

/// The attributes of a model with paper `size` and the scale `scale`.
fn paper(size: (&str, &str), scale: &str) -> String {
    format!(r#"page="1" pageScale="{scale}" pageWidth="{}" pageHeight="{}""#, size.0, size.1)
}

/// The drawing `bytes` open as in `region`, before the finish.
fn opened(bytes: &[u8], region: Units) -> (Document, Report) {
    let Read { mut doc, report } = diacraft_mxfile::read(bytes, &Limits::default()).unwrap_or_else(|e| panic!("{e:?}"));
    show_in(&mut doc, &report.page_units, region);
    (doc, report)
}

/// The units the page-sheet cells of the `at`-th page of `doc` are shown in, in [`NAMES`]' order.
fn units_of(doc: &Document, at: usize) -> [String; 8] {
    let res = Resolver::new(doc);
    let page = doc.pages.get(at).expect("the page").id;
    NAMES.map(|name| {
        let found = res.resolve(&SheetRef::Page(page), &CellAddr::direct(name));
        found.and_then(|f| f.value.cell.and_then(|c| c.unit.clone())).map(|u| u.to_string()).unwrap_or_default()
    })
}

/// The unit of the `at`-th page's `DrawingScale`: the units the page measures in.
fn drawing_unit(doc: &Document, at: usize) -> String {
    units_of(doc, at)[3].clone()
}

/// The number the page-sheet cell `name` of the `at`-th page holds.
fn number(doc: &Document, at: usize, name: &str) -> f64 {
    let res = Resolver::new(doc);
    let page = doc.pages.get(at).expect("the page").id;
    let found = res.resolve(&SheetRef::Page(page), &CellAddr::direct(name));
    found.and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number)).expect("a number")
}

/// The units in [`NAMES`]' order: the page's lengths in `shown`, `PageScale` in `paper` and `DrawingScale` in `drawing`.
fn expected(shown: &str, paper: &str, drawing: &str) -> [String; 8] {
    NAMES.map(|name| {
        match name {
            "PageScale" => paper,
            "DrawingScale" => drawing,
            _ => shown,
        }
        .to_owned()
    })
}

#[test]
fn v40_the_attribute_wins_over_the_paper_and_sets_what_the_cells_are_shown_in() {
    let model = paper(A4, "1");
    // Centimetres, in a US region: millimetres for the lengths, `CM` on the drawing's side, and no value changed.
    let (doc, report) = opened(&file_of(&[(r#"diacraftUnits="CM""#, &model)]), Units::Us);
    assert_eq!(units_of(&doc, 0), expected("MM", "MM", "CM"));
    assert!((number(&doc, 0, "PageWidth") - 8.2677).abs() < 1e-9, "{}", number(&doc, 0, "PageWidth"));
    assert!((number(&doc, 0, "PageHeight") - 11.6929).abs() < 1e-9);
    assert!(!report.warnings.contains_key("drawio_attribute_unreadable"));
    // Inches, in a metric region, on A4 paper: the attribute wins over the size.
    let (doc, _) = opened(&file_of(&[(r#"diacraftUnits="IN_F""#, &model)]), Units::Metric);
    assert_eq!(units_of(&doc, 0), expected("IN", "IN_F", "IN_F"));
    // Feet and inches: the drawing's side, and the paper side as the reader gave it.
    let (doc, _) = opened(&file_of(&[(r#"diacraftUnits="F_I""#, &model)]), Units::Metric);
    assert_eq!(units_of(&doc, 0), expected("IN", "IN_F", "F_I"));
    // The paper side follows between the two forms of the inch.
    let (doc, _) = opened(&file_of(&[(r#"diacraftUnits="IN""#, &model)]), Units::Metric);
    assert_eq!(units_of(&doc, 0), expected("IN", "IN", "IN"));
}

#[test]
fn v40_a_value_that_is_no_code_is_inferred_from_the_paper_and_noted() {
    let bytes = file_of(&[(r#"diacraftUnits="furlong""#, &paper(A4, "1"))]);
    let (doc, report) = opened(&bytes, Units::Us);
    assert_eq!(units_of(&doc, 0), expected("MM", "MM", "MM"));
    let noted = &report.warnings["drawio_attribute_unreadable"];
    assert_eq!((noted.count, noted.cases.clone()), (1, vec!["P0: diacraftUnits".to_owned()]));
}

#[test]
fn a_scaled_page_keeps_its_numbers_whatever_units_it_takes() {
    let model = paper(A4, "2");
    for (attr, want) in [("IN_F", expected("IN", "IN_F", "IN_F")), ("F_I", expected("IN", "IN", "F_I")), ("M", expected("MM", "MM", "M"))] {
        let (doc, _) = opened(&file_of(&[(&format!(r#"diacraftUnits="{attr}""#), &model)]), Units::Us);
        assert_eq!(units_of(&doc, 0), want, "{attr}");
        assert_eq!((number(&doc, 0, "PageScale"), number(&doc, 0, "DrawingScale")), (1.0, 2.0), "{attr}");
    }
}

#[test]
fn v41_a_page_with_no_attribute_takes_the_units_of_its_paper_in_either_region() {
    let metric =
        [("827", "1169"), ("1169", "827"), A4, ("3300", "4681"), ("980", "1390"), ("984.25", "1389.76"), ("1011.81", "1433.07"), ("103", "146")];
    let us = [LETTER, ("1100", "850"), ("1100", "1700"), ("3400", "4400"), ("700", "1000"), ("725", "1050")];
    for region in [Units::Us, Units::Metric] {
        for size in metric {
            let (doc, _) = opened(&file_of(&[("", &paper(size, "1"))]), region);
            assert_eq!(units_of(&doc, 0), expected("MM", "MM", "MM"), "{size:?} in {region:?}");
        }
        for size in us {
            let (doc, _) = opened(&file_of(&[("", &paper(size, "1"))]), region);
            assert_eq!(units_of(&doc, 0), expected("IN", "IN_F", "IN_F"), "{size:?} in {region:?}");
        }
        // `pageScale` plays no part: the paper is A4 and Letter whatever the drawing's scale.
        let (doc, _) = opened(&file_of(&[("", &paper(LETTER, "2"))]), region);
        assert_eq!(units_of(&doc, 0), expected("IN", "IN_F", "IN_F"), "a scaled Letter page in {region:?}");
    }
}

#[test]
fn v41_any_other_page_follows_the_region() {
    let others = [
        paper(("1000", "1000"), "1"),
        paper(("828.5", "1169"), "1"),
        paper(("104", "146"), "1"),
        // One of the two, a bad number, a repaired one: no paper the file chose.
        r#"page="1" pageHeight="1100""#.to_owned(),
        r#"page="1" pageWidth="850""#.to_owned(),
        paper(("abc", "1100"), "1"),
        paper(("0.5", "1100"), "1"),
        String::new(),
    ];
    for model in &others {
        for (region, want) in [(Units::Us, expected("IN", "IN_F", "IN_F")), (Units::Metric, expected("MM", "MM", "MM"))] {
            let (doc, _) = opened(&file_of(&[("", model)]), region);
            assert_eq!(units_of(&doc, 0), want, "{model:?} in {region:?}");
        }
    }
    // A page with no model.
    for (region, drawing) in [(Units::Us, "IN_F"), (Units::Metric, "MM")] {
        let (doc, _) = opened(b"<mxfile><diagram name=\"Empty\"/></mxfile>", region);
        assert_eq!(drawing_unit(&doc, 0), drawing, "{region:?}");
    }
}

#[test]
fn v41_each_page_takes_its_own() {
    let bytes = file_of(&[("", &paper(A4, "1")), ("", &paper(LETTER, "1"))]);
    for region in [Units::Us, Units::Metric] {
        let (doc, _) = opened(&bytes, region);
        assert_eq!((drawing_unit(&doc, 0), drawing_unit(&doc, 1)), ("MM".to_owned(), "IN_F".to_owned()), "{region:?}");
    }
}

#[test]
fn the_page_of_a_colour_measures_as_the_first_page_that_takes_it() {
    let model = |size: (&str, &str)| format!("{} background=\"#FFCC00\"", paper(size, "1"));
    let bytes = file_of(&[
        (r#"diacraftUnits="MM""#, &paper(LETTER, "1")),
        (r#"diacraftUnits="F_I""#, &model(LETTER)),
        (r#"diacraftUnits="CM""#, &model(LETTER)),
    ]);
    let (doc, report) = opened(&bytes, Units::Metric);
    assert_eq!(doc.pages.len(), 4, "the colour became a page");
    assert_eq!(&*doc.pages.get(3).expect("the colour page").name, "Background colour");
    assert_eq!(report.page_units.len(), 4);
    assert_eq!(drawing_unit(&doc, 3), "F_I", "as the first page that takes it");
    // An inferred page's colour page is inferred with it, whatever the region says.
    let (doc, _) = opened(&file_of(&[("", &model(A4))]), Units::Us);
    assert_eq!(units_of(&doc, 1), expected("MM", "MM", "MM"));
}

/// A drawing of one page for each of `units`, in order, each measuring in its unit.
fn measuring_in(units: &[diacraft_units::Unit]) -> Document {
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    for _ in 1..units.len() {
        s.execute("page.add", &json!({})).unwrap();
    }
    let mut doc = s.document().expect("a drawing").clone();
    let pages: Vec<u32> = doc.pages.iter().map(|p| p.id).collect();
    for (page, unit) in pages.into_iter().zip(units) {
        crate::draw::set_units(&mut doc, page, *unit).expect("a unit a page measures in");
    }
    doc
}

/// A page is written with its own code, whatever list it is in, and opens in it.
#[test]
fn pages_in_units_outside_the_list_are_saved_with_their_own_code_and_reopen_in_it() {
    use diacraft_units::Unit;
    let units = [Unit::PicaPoints, Unit::CiceroDidot, Unit::NauticalMile, Unit::DrawingDefault];
    let codes = ["P_PT", "C_D", "NM", "DL"];
    let doc = measuring_in(&units);
    let saved = crate::draw::save_drawio_within(&doc, &crate::draw::DrawioOptions::default(), &FileLimits::default()).expect("saved");
    let text = String::from_utf8(saved.bytes.clone()).expect("UTF-8");
    for (page, code) in (1..).zip(codes) {
        let head = format!(r#"<diagram id="p{page}" name="Page-{page}" diacraftUnits="{code}">"#);
        assert!(text.contains(&head), "{head} in {text}");
    }
    for region in [Units::Us, Units::Metric] {
        let (again, report) = opened(&saved.bytes, region);
        assert_eq!([0, 1, 2, 3].map(|at| drawing_unit(&again, at)), codes.map(str::to_owned), "{region:?}");
        // None of the four is a metric unit: the page's lengths stay in inches.
        for at in 0..4 {
            assert_eq!(units_of(&again, at)[0], "IN", "page {at} in {region:?}");
        }
        assert!(!report.warnings.contains_key("drawio_attribute_unreadable"), "{:?}", report.warnings);
    }
    // The whole open, finish included, keeps them.
    let (again, info) = read_unattended(&saved.bytes, "typographic.drawio").unwrap().expect("a drawing");
    assert_eq!([0, 1, 2, 3].map(|at| drawing_unit(&again, at)), codes.map(str::to_owned));
    assert!(info.notes.iter().all(|n| n.class != "drawio_attribute_unreadable"), "{:?}", info.notes);
}

#[test]
fn every_unit_a_page_measures_in_comes_back_as_itself() {
    use diacraft_units::Unit;
    for unit in Unit::ALL.into_iter().filter(|u| crate::lengths::shows_measurements(*u)) {
        let doc = measuring_in(&[unit]);
        let saved = crate::draw::save_drawio_within(&doc, &crate::draw::DrawioOptions::default(), &FileLimits::default()).expect("saved");
        let text = String::from_utf8(saved.bytes.clone()).expect("UTF-8");
        assert!(text.contains(&format!(r#"diacraftUnits="{}""#, unit.code())), "{}: {text}", unit.code());
        let (again, info) = read_unattended(&saved.bytes, "a.drawio").unwrap().expect("a drawing");
        assert_eq!(drawing_unit(&again, 0), unit.code(), "{}", unit.code());
        assert!(info.notes.iter().all(|n| n.class != "drawio_attribute_unreadable"), "{}: {:?}", unit.code(), info.notes);
    }
}

#[test]
fn the_codes_the_reader_takes_are_every_unit_a_page_measures_in() {
    use diacraft_units::Unit;
    let mut measured: Vec<&str> = Unit::ALL.into_iter().filter(|u| crate::lengths::shows_measurements(*u)).map(Unit::code).collect();
    let mut read: Vec<&str> = diacraft_mxfile::file::PAGE_UNIT_CODES.to_vec();
    measured.sort_unstable();
    read.sort_unstable();
    assert_eq!(read, measured);
}

#[test]
fn the_command_lines_read_opens_by_the_same_function() {
    // A US paper in the gate's metric region: only the file can give inches.
    let (doc, _) = read_unattended(&file_of(&[("", &paper(LETTER, "1"))]), "letter.drawio").unwrap().expect("a drawing");
    assert_eq!(drawing_unit(&doc, 0), "IN_F");
    let (doc, info) = read_unattended(&file_of(&[(r#"diacraftUnits="F_I""#, &paper(A4, "1"))]), "a4.drawio").unwrap().expect("a drawing");
    assert_eq!(drawing_unit(&doc, 0), "F_I");
    assert!(info.notes.iter().all(|n| n.class != "drawio_attribute_unreadable"));
}

/// Takes the unit off the `DrawingScale` of page `page`, as a drawing whose cell holds none.
fn unitless_scale(doc: &mut Document, page: u32) {
    let addr = CellAddr::direct("DrawingScale");
    let mut cell = doc.page(page).and_then(|p| p.sheet.cell("DrawingScale").cloned()).expect("the cell");
    cell.unit = None;
    doc.counted_mut(&SheetRef::Page(page)).expect("the sheet").set_cell(&addr, cell).expect("written");
}

#[test]
fn v42_every_page_is_written_with_its_units_and_reopens_in_them_in_either_region() {
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    s.execute("page.units", &json!({"page": 1, "units": "MM"})).unwrap();
    s.execute("page.add", &json!({})).unwrap();
    s.execute("page.units", &json!({"page": 2, "units": "F_I"})).unwrap();
    s.execute("page.add", &json!({})).unwrap();
    let mut doc = s.document().expect("a drawing").clone();
    unitless_scale(&mut doc, 3);
    let saved = crate::draw::save_drawio_within(&doc, &crate::draw::DrawioOptions::default(), &FileLimits::default()).expect("saved");
    let text = String::from_utf8(saved.bytes.clone()).expect("UTF-8");
    for (page, units) in [(1, "MM"), (2, "F_I"), (3, "IN")] {
        let head = format!(r#"<diagram id="p{page}" name="Page-{page}" diacraftUnits="{units}">"#);
        assert!(text.contains(&head), "{head} in {text}");
    }
    for region in [Units::Us, Units::Metric] {
        let (again, report) = opened(&saved.bytes, region);
        assert_eq!([0, 1, 2].map(|at| drawing_unit(&again, at)), ["MM", "F_I", "IN"].map(str::to_owned), "{region:?}");
        assert_eq!(units_of(&again, 0), expected("MM", "MM", "MM"));
        assert_eq!(units_of(&again, 1), expected("IN", "IN_F", "F_I"));
        assert_eq!(units_of(&again, 2), expected("IN", "IN", "IN"));
        assert!(!report.warnings.contains_key("drawio_attribute_unreadable"));
    }
    // Copy as draw.io Diagram writes a model with no `diagram`, so it writes none.
    let dropped = s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 5.0})).unwrap();
    let copied: Json = s.execute("edit.copy_drawio", &json!({"ids": [dropped["id"]], "page": 1})).unwrap();
    let xml = copied["xml"].as_str().expect("the XML");
    assert!(!xml.contains("diacraftUnits") && !copied["text"].as_str().unwrap_or_default().contains("diacraftUnits"), "{xml}");
}

#[test]
fn v42_a_colour_page_writes_no_diagram_and_no_units() {
    let bytes = file_of(&[(r#"diacraftUnits="MM""#, &format!("{} background=\"#FFCC00\"", paper(A4, "1")))]);
    let (doc, _) = opened(&bytes, Units::Us);
    let saved = crate::draw::save_drawio_within(&doc, &crate::draw::DrawioOptions::default(), &FileLimits::default()).expect("saved");
    let text = String::from_utf8(saved.bytes).expect("UTF-8");
    assert_eq!((text.matches("<diagram ").count(), text.matches("diacraftUnits=").count()), (1, 1), "{text}");
    assert!(text.contains(r##"background="#FFCC00""##) && text.contains(r#"diacraftUnits="MM""#), "{text}");
}
