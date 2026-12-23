//! For a cell that is no colour: a master of a stencil file whose `LineWeight` and `LinePattern` ask the theme by formula holds, once dropped on a page with a theme, what the
//! theme answers there, and not the value its file saved under another one. A cell saved as the theme's marker stays the file's, and a master that asks the theme nothing drops as it did. Every package is
//! built in code.

use diacraft_calc::{Budget, CellAddress, EvalCtx, EvalOptions, Value as Calc};
use diacraft_doc::{CellAddr, Document, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape};
use serde_json::json;

use crate::stencil::store::stencil_open::{CT_STENCIL, Dir, LOOK, box_cells, ids, open};
use crate::{blank_session, check_session, run};

/// A line weight of 1.5 point in inches: what the theme Cinderglow answers.
const THEMED_WEIGHT: f64 = 1.5 / 72.0;

/// A stencil of three boxes: "Asks" (the line's weight and pattern are formulas of the theme with values another theme left), "Marked" (the same formulas, saved as the theme's marker) and "Plain".
fn stencil() -> Vec<u8> {
    let asks = format!(r#"<Cell N="LineWeight" V="0.2" F="THEMEVAL()"/><Cell N="LinePattern" V="3" F="THEMEVAL()"/>{}"#, box_cells(1.5, 1.0));
    let marked =
        format!(r#"<Cell N="LineWeight" V="Themed" F="THEMEVAL()"/><Cell N="LinePattern" V="Themed" F="THEMEVAL()"/>{}"#, box_cells(1.5, 1.0));
    let plain = format!("{LOOK}{}", box_cells(1.5, 1.0));
    VsdxBuilder::new()
        .document_type(CT_STENCIL)
        .master(MasterSpec::new(1, "Asks").attrs(&ids(301, 401)).shapes(&shape(5, &asks)))
        .master(MasterSpec::new(2, "Marked").attrs(&ids(302, 402)).shapes(&shape(5, &marked)))
        .master(MasterSpec::new(3, "Plain").attrs(&ids(303, 403)).shapes(&shape(5, &plain)))
        .page(PageSpec::new(1, "Page-1").without_part())
        .build()
}

fn drop_on_a_themed_page(s: &mut Session, master: &str) -> u32 {
    let done = run(s, "shape.drop", json!({"master": master, "stencil": "file-1", "page": 1, "x": 3.0, "y": 4.0}));
    u32::try_from(done["id"].as_u64().unwrap()).unwrap()
}

fn live(doc: &Document, id: u32, cell: &str) -> f64 {
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let mut ctx = EvalCtx::new(EvalOptions::default(), Budget::default());
    match diacraft_calc::evaluate(doc, &CellAddress::new(SheetRef::Shape(at), CellAddr::direct(cell)), &mut ctx) {
        Calc::Number(q) => q.stored,
        other => panic!("{cell} of shape {id}: {other:?}"),
    }
}

/// What a cell of the shape holds, through its master: its value's text.
fn held(doc: &Document, id: u32, cell: &str) -> String {
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at), &CellAddr::direct(cell)).unwrap();
    found.value.cell.and_then(|c| c.value.as_ref()).unwrap().text().to_owned()
}

/// The names of the cells the instance holds itself.
fn own_cells(doc: &Document, id: u32) -> Vec<String> {
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    doc.shape(&at).unwrap().sheet.cells.keys().map(|k| k.as_str().to_owned()).collect()
}

fn themed_session() -> (Session, Dir) {
    let dir = Dir::new();
    let path = dir.write("theme.vssx", &stencil());
    let mut s = blank_session();
    open(&mut s, &path);
    run(&mut s, "theme.apply", json!({"theme": "cinderglow"}));
    (s, dir)
}

#[test]
fn a_master_of_a_file_whose_line_asks_the_theme_holds_the_themes_weight_and_pattern_once_dropped() {
    let (mut s, _dir) = themed_session();
    let id = drop_on_a_themed_page(&mut s, "Asks");
    let doc = s.document().unwrap();
    assert!((live(doc, id, "LineWeight") - THEMED_WEIGHT).abs() < 1e-9, "{}", live(doc, id, "LineWeight"));
    let drawn: f64 = held(doc, id, "LineWeight").parse().unwrap();
    assert!((drawn - THEMED_WEIGHT).abs() < 1e-9, "held {drawn}");
    assert_eq!(held(doc, id, "LinePattern"), "1", "the theme's solid line, not the saved 3");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_master_of_a_file_that_holds_the_themes_marker_keeps_it_and_is_drawn_by_the_theme() {
    let (mut s, _dir) = themed_session();
    let id = drop_on_a_themed_page(&mut s, "Marked");
    let doc = s.document().unwrap();
    assert!((live(doc, id, "LineWeight") - THEMED_WEIGHT).abs() < 1e-9);
    assert_eq!((held(doc, id, "LineWeight").as_str(), held(doc, id, "LinePattern").as_str()), ("Themed", "Themed"));
    assert_eq!(own_cells(doc, id), ["PinX", "PinY"], "nothing is written over the file's marker");
}

#[test]
fn a_master_that_asks_the_theme_nothing_drops_on_a_themed_page_as_it_did() {
    let (mut s, _dir) = themed_session();
    let id = drop_on_a_themed_page(&mut s, "Plain");
    let doc = s.document().unwrap();
    assert_eq!(own_cells(doc, id), ["PinX", "PinY"], "an instance holds what differs");
    assert_eq!((held(doc, id, "LineWeight").as_str(), held(doc, id, "LinePattern").as_str()), ("0.01", "1"));
}
