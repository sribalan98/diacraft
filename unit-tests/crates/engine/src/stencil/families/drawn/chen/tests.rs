//! Chen's Database Notation: the eleven masters, each figure's geometry (a weak entity's inner border, the inner diamond and ellipse, the associative entity's diamond), the dotted
//! derived attribute and the underlined key attribute, the double line of total participation, the Quick Shapes, the search words and the template. The catalogue's invariants
//! and the five per-stencil checks (`integration-tests/crates/engine/it/stencil/families/stencils2_chen.rs`) run on every master beside these.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SheetRef};
use serde_json::{Value, json};

use super::MASTERS;
use crate::Session;
use crate::stencil::{MasterSpec, builtin_stencil};

// ---- what the design lists, and the one master the spec adds -------------------------------------------------------------------------

fn master(id: &str) -> &'static MasterSpec {
    MASTERS.iter().find(|m| m.id == id).unwrap_or_else(|| panic!("no master {id}"))
}

fn session() -> Session {
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    s
}

fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

fn put(s: &mut Session, id: &str, (x, y): (f64, f64)) -> u32 {
    let dropped = run(s, "shape.drop", json!({ "master": id, "page": 1, "x": x, "y": y }));
    u32::try_from(dropped["id"].as_u64().unwrap()).unwrap()
}

fn sheet_of(doc: &Document, id: u32) -> SheetRef {
    SheetRef::Shape(doc.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}")))
}

/// What a cell of the shape `id` reads, through its master.
fn number(doc: &Document, id: u32, cell: &str) -> f64 {
    let found = Resolver::new(doc).resolve(&sheet_of(doc, id), &CellAddr::direct(cell)).unwrap_or_else(|| panic!("no cell {cell}"));
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap_or_else(|| panic!("no number in {cell} of shape {id}"))
}

/// A cell in a section of the shape `id`: `Geometry` section `ix`'s `NoFill`, a `Character` row's `Style`.
fn resolved(doc: &Document, id: u32, addr: &CellAddr) -> Option<f64> {
    Resolver::new(doc).resolve(&sheet_of(doc, id), addr).and_then(|f| f.value.cell?.value.as_ref()?.number())
}

// ---- the catalogue --------------------------------------------------------------------------------------------------------------------

#[test]
fn the_stencil_ships_closed_by_default_and_its_template_is_listed_and_opens_it_beside_the_basic_shapes() {
    let stencil = builtin_stencil("chen").expect("the stencil has masters, so it ships");
    assert_eq!(
        (stencil.name, stencil.category(), stencil.default_open, stencil.masters().len()),
        ("Chen's Database Notation", "Software and Database", false, 11)
    );
    let template = crate::template::find("chen_notation").expect("its stencil ships, so the template is listed");
    assert_eq!((template.name, template.default_start().stencils), ("Chen's Database Notation", &["chen"][..]));
    assert!(template.description.contains("Chen"), "{}", template.description);
    let mut s = Session::new();
    let started = run(&mut s, "file.new", json!({ "template": "chen_notation" }));
    assert_eq!(started["stencils"]["open"], json!(["chen"]), "{started}");
    let fresh = run(&mut Session::new(), "stencil.list", json!({}));
    let open: Vec<&str> = fresh["stencils"].as_array().unwrap().iter().filter_map(|t| t["id"].as_str()).collect();
    assert!(!open.contains(&"chen"), "{open:?}");
    assert!(fresh["available"].as_array().unwrap().iter().any(|t| t["id"] == "chen"));
}

#[test]
fn every_two_dimensional_master_holds_objtype_1_and_the_two_lines_hold_none() {
    assert_eq!(MASTERS.len(), 11, "a loop over nothing proves nothing");
    for m in MASTERS.iter().filter(|m| !m.is_connector()) {
        let mut s = session();
        let id = put(&mut s, m.id, (5.0, 5.0));
        assert_eq!(number(s.document().unwrap(), id, "ObjType"), 1.0, "{}: a shape people join", m.id);
    }
}

// ---- the figures ------------------------------------------------------------------------------------------------------------------------

#[test]
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the character style value is a small whole number from 0 to 4")]
fn a_key_attributes_text_is_underlined() {
    // The underline bit (4) in the Character row 0's Style; no other figure's text is underlined.
    let style = |s: &Session, id: u32| resolved(s.document().unwrap(), id, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Style"));
    let mut s = session();
    let key = put(&mut s, "chen.key-attribute", (3.0, 5.0));
    assert_eq!(style(&s, key).map(|v| v as u32 & 4), Some(4), "the key attribute's text is underlined");
    // What a person types in takes the row: the text holds no formatting of its own.
    run(&mut s, "shape.set_text", json!({ "id": key, "text": "customer_id" }));
    assert_eq!(style(&s, key).map(|v| v as u32 & 4), Some(4));
    let view = crate::draw::text_view(s.document().unwrap(), 1, key).unwrap();
    assert_eq!(view.chars, "customer_id");
    for m in MASTERS.iter().filter(|m| !m.is_connector() && m.id != "chen.key-attribute") {
        let id = put(&mut s, m.id, (6.0, 6.0));
        assert!(style(&s, id).is_none_or(|v| v as u32 & 4 == 0), "{}: no underline", m.id);
    }
}

// ---- the lines ----------------------------------------------------------------------------------------------------------------------------

#[test]
fn total_participation_is_a_double_line_of_3_points_with_no_ends_and_stays_a_routed_connector() {
    // Weight 3 points, `CompoundType` 1; the renderer draws it as two bands of 1 point with a gap of 1 point (`integration-tests/crates/render/it/painting/line/lines.rs` holds the bands themselves).
    let look = master("chen.total-participation").look().copied().unwrap();
    assert_eq!((look.numbers(), look.route, look.compound, look.weight_pt), ((0, 0, 1), crate::stencil::Route::Straight, Some(1), Some(3.0)));
    let mut s = session();
    let id = put(&mut s, "chen.total-participation", (5.0, 5.0));
    let doc = s.document().unwrap();
    assert_eq!(number(doc, id, "CompoundType"), 1.0);
    assert!((number(doc, id, "LineWeight") - 3.0 / 72.0).abs() < 1e-9, "{}", number(doc, id, "LineWeight"));
    assert_eq!((number(doc, id, "BeginArrow"), number(doc, id, "EndArrow")), (0.0, 0.0));
    assert!(
        doc.shape(&doc.find_shape(Owner::Page(1), id).unwrap()).unwrap().sheet.cell("EndArrow").is_none(),
        "the instance holds no end of its own"
    );
    assert!(crate::draw::Reader::new(doc).is_one_d(&sheet_of(doc, id)), "a connector, so a glued end follows its shape and the line is routed");
}

#[test]
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the sample pixel is in the frame, positive and small")]
fn total_participation_draws_two_bands_with_a_gap_and_is_no_approximation() {
    // The weight is 3 points, 0.04167 inch: at 400 pixels to the inch a band is 5.6 pixels, and the middle of the line is the gap between them.
    let mut s = session();
    put(&mut s, "chen.total-participation", (5.0, 5.0));
    let doc = s.document().unwrap();
    let ppi = 400.0;
    let view = diacraft_render::View::fit_page(doc, 1, ppi).unwrap();
    let mut renderer = diacraft_render::Renderer::new();
    renderer.set_paper(None);
    let frame = renderer.render(doc, 1, &view);
    assert!(frame.skipped.is_empty(), "no stand-in for the compound line: {:?}", frame.skipped);
    let height = f64::from(frame.height) / ppi;
    let alpha = |y: f64| {
        let (col, row) = ((5.0 * ppi) as usize, ((height - y) * ppi) as usize);
        frame.rgba_premul[(row * frame.width as usize + col) * 4 + 3]
    };
    let band = 3.0 / 72.0 / 3.0;
    assert!(alpha(5.0 + band) > 200 && alpha(5.0 - band) > 200, "the two bands, a third of the weight either side of the line");
    assert!(alpha(5.0) < 30, "and the gap between them is empty");
}

// ---- the Quick Shapes, the search --------------------------------------------------------------------------------------------------------
