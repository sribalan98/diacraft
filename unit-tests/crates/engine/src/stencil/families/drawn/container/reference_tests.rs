//! The Containers gallery (and, for a US drawing): the fourteen styles of `container.add` take the size on drop, the twelve connection points,
//! the margin, the text size and margins and the lock of the reference style each is nearest to (M5, M6, M7, M9, M12, M19), connectors glued to a point follow a move and a resize, and a
//! container of a drawing read from a file offers the nearest style by its master's name (M20). The decorative designs are not changed.

use std::sync::{Arc, LazyLock};

use diacraft_doc::{Cell, CellAddr, CellName, Document, Master, Owner, Resolver, Row, RowKey, Section, SectionKey, Shape, Sheet, SheetRef, Value};
use serde_json::{Value as Json, json};

use crate::Session;
use crate::stencil::Units;
use crate::stencil::container::STYLES;

const TABLE: &str = include_str!("reference_tests.tsv");

const MM: f64 = 25.4;

/// Where the twelve points stand, as shares of the box from its bottom-left corner: the order that begins at the top, and the one that begins at the left.
static TOP_FIRST: LazyLock<Vec<(f64, f64)>> = LazyLock::new(|| rows("top_first", 12).iter().map(|row| (row.f64("x"), row.f64("y"))).collect());

static LEFT_FIRST: LazyLock<Vec<(f64, f64)>> = LazyLock::new(|| rows("left_first", 12).iter().map(|row| (row.f64("x"), row.f64("y"))).collect());

/// One style of the gallery in its order: id, margin in millimetres (a metric drawing) and in inches (a US one), text size in points, text margins in points (left and right, top and
/// bottom), whether the points start at the top.
static ROWS: LazyLock<Vec<StyleRow>> = LazyLock::new(|| {
    rows("styles", 14)
        .iter()
        .map(|row| {
            (
                leak(row.get("name")),
                (row.f64("margin_mm"), row.f64("margin_us")),
                row.f64("text_pt"),
                (row.f64("side_pt"), row.f64("end_pt")),
                row.bool("top_first"),
            )
        })
        .collect()
});

/// The reference gallery's fourteen universal names and the DiaCraft style each is nearest to (S-R6).
static NEAREST: LazyLock<Vec<(&'static str, &'static str)>> =
    LazyLock::new(|| rows("nearest", 14).iter().map(|row| (leak(row.get("name")), leak(row.get("style")))).collect());

/// A style: its id, its margin in millimetres and in inches, its text size, its text margins in points and whether its points start at the top.
type StyleRow = (&'static str, (f64, f64), f64, (f64, f64), bool);

fn rows(case: &str, count: usize) -> Vec<diacraft_testkit_base::tsv::Row> {
    let rows: Vec<_> = diacraft_testkit_base::tsv::rows(TABLE).into_iter().filter(|row| row.get("case") == case).collect();
    assert_eq!(rows.len(), count, "{case}");
    rows
}

fn leak(text: &str) -> &'static str {
    Box::leak(text.to_owned().into_boxed_str())
}

/// A blank drawing, whose page measures in inches.
fn session() -> Session {
    let mut s = Session::new();
    // US units: a blank drawing takes the system's measurement region, and this helper's page measures in inches.
    s.execute("file.new", &json!({"units": "us"})).unwrap();
    s
}

/// A blank drawing whose page measures in millimetres.
fn metric_session() -> Session {
    let mut s = session();
    run(&mut s, "page.scale", json!({ "page": 1, "paper": 1, "paper_unit": "mm", "drawing": 1, "drawing_unit": "mm" }));
    s
}

fn run(s: &mut Session, command: &str, params: Json) -> Json {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

fn id_of(result: &Json) -> u32 {
    u32::try_from(result["id"].as_u64().unwrap()).unwrap()
}

fn sheet_of(doc: &Document, id: u32) -> SheetRef {
    SheetRef::Shape(doc.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}")))
}

fn read(doc: &Document, id: u32, addr: &CellAddr) -> Option<f64> {
    Resolver::new(doc).resolve(&sheet_of(doc, id), addr).and_then(|f| f.value.cell?.value.as_ref()?.number())
}

fn number(doc: &Document, id: u32, cell: &str) -> f64 {
    read(doc, id, &CellAddr::direct(cell)).unwrap_or_else(|| panic!("no number in {cell} of shape {id}"))
}

fn connection(doc: &Document, id: u32, ix: u32, cell: &str) -> f64 {
    read(doc, id, &CellAddr::in_row("Connection", None, RowKey::Ix(ix), cell)).unwrap_or_else(|| panic!("no Connection {cell} of row {ix}"))
}

fn rows_in(doc: &Document, id: u32, section: &str) -> usize {
    Resolver::new(doc).effective_rows(&sheet_of(doc, id), &SectionKey::new(section, None)).map_or(0, |rows| rows.len())
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

#[test]
fn the_table_of_styles_is_the_gallery_in_its_order() {
    assert_eq!(ROWS.len(), 14);
    let ids: Vec<&str> = STYLES.iter().map(|s| s.id).collect();
    assert_eq!(ids, ROWS.iter().map(|r| r.0).collect::<Vec<_>>());
}

#[test]
fn every_style_drops_at_its_reference_size_with_its_twelve_points_margin_text_and_lock() {
    for units in [Units::Metric, Units::Us] {
        every_style_drops_as_its_reference(units);
    }
}

fn every_style_drops_as_its_reference(units: Units) {
    assert_eq!(ROWS.len(), 14);
    assert_eq!(TOP_FIRST.len(), 12);
    assert_eq!(LEFT_FIRST.len(), 12);
    let mut s = if units == Units::Metric { metric_session() } else { session() };
    let (width, height) = if units == Units::Metric { (75.0 / MM, 50.0 / MM) } else { (3.0, 2.0) };
    for (id, (margin_mm, margin_us), text_pt, (side_pt, end_pt), top_first) in ROWS.iter().copied() {
        let margin = if units == Units::Metric { margin_mm / MM } else { margin_us };
        let made = run(&mut s, "container.add", json!({ "style": id, "x": 4.0, "y": 5.0, "heading": "Heading" }));
        let c = id_of(&made);
        {
            let doc = s.document().unwrap();
            assert!(near(number(doc, c, "Width"), width), "{id} ({units:?}): width {}", number(doc, c, "Width"));
            assert!(near(number(doc, c, "Height"), height), "{id} ({units:?}): height {}", number(doc, c, "Height"));
            assert!(near(number(doc, c, "PinX"), 4.0) && near(number(doc, c, "PinY"), 5.0), "{id}: the middle is where it was put");
            assert_eq!(rows_in(doc, c, "Connection"), 12, "{id}");
            assert_eq!(rows_in(doc, c, "Control"), 0, "{id}");
            let want: &[(f64, f64)] = if top_first { &TOP_FIRST } else { &LEFT_FIRST };
            for (ix, &(fx, fy)) in want.iter().enumerate() {
                let ix = u32::try_from(ix).unwrap();
                let (x, y) = (connection(doc, c, ix, "X"), connection(doc, c, ix, "Y"));
                assert!(near(x, fx * width) && near(y, fy * height), "{id} ({units:?}): point {ix} at ({x}, {y})");
                assert!(near(connection(doc, c, ix, "DirX"), 0.0) && near(connection(doc, c, ix, "DirY"), 0.0), "{id}: point {ix} has no direction");
            }
            // The metric file's styles lock the width and height formulas; the US file's lock nothing.
            let lock = read(doc, c, &CellAddr::direct("LockCalcWH"));
            assert_eq!(lock.is_some_and(|v| v == 1.0), units == Units::Metric, "{id} ({units:?}): LockCalcWH {lock:?}");
            let text = read(doc, c, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Size")).unwrap();
            assert!(near(text, text_pt / 72.0), "{id}: text size {text}");
            for (cell, pt) in [("LeftMargin", side_pt), ("RightMargin", side_pt), ("TopMargin", end_pt), ("BottomMargin", end_pt)] {
                let found = number(doc, c, cell);
                assert!(near(found, pt / 72.0), "{id}: {cell} {found}");
            }
        }
        let info = run(&mut s, "container.info", json!({ "ids": [c] }));
        let entry = &info["containers"][0];
        assert!(near(entry["margin"].as_f64().unwrap(), margin), "{id} ({units:?}): margin {}", entry["margin"]);
        assert_eq!(entry["style"], id, "{id}");
        assert_eq!(entry["nearest_style"], Json::Null, "{id}: DiaCraft's own style needs no nearest one");
        run(&mut s, "edit.undo", json!({}));
        assert!(s.document().unwrap().find_shape(Owner::Page(1), c).is_none(), "{id}: undo takes it away");
    }
}

#[test]
fn a_container_goes_round_shapes_with_the_style_s_margin() {
    let mut s = metric_session();
    let a = id_of(&run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": 3.0, "y": 3.0 })));
    let c = id_of(&run(&mut s, "container.add", json!({ "style": "brackets-centre", "ids": [a] })));
    let doc = s.document().unwrap();
    let (left, right) = (number(doc, c, "PinX") - number(doc, c, "Width") / 2.0, number(doc, c, "PinX") + number(doc, c, "Width") / 2.0);
    let (a_left, a_right) = (number(doc, a, "PinX") - number(doc, a, "Width") / 2.0, number(doc, a, "PinX") + number(doc, a, "Width") / 2.0);
    assert!(
        near(a_left - left, 9.0 / MM) && near(right - a_right, 9.0 / MM),
        "the margin is the style's 9 mm: {} {}",
        a_left - left,
        right - a_right
    );
}

#[test]
fn a_connector_glued_to_a_point_follows_a_move_and_a_resize_of_the_container() {
    let mut s = metric_session();
    let c = id_of(&run(&mut s, "container.add", json!({ "style": "strip", "x": 4.0, "y": 6.0 })));
    // The fifth point is the middle of the right side.
    let line = id_of(&run(&mut s, "connector.add", json!({ "from": { "id": c, "point": 4 }, "to": { "x": 8.0, "y": 2.0 }, "page": 1 })));
    let begin = |s: &Session| (number(s.document().unwrap(), line, "BeginX"), number(s.document().unwrap(), line, "BeginY"));
    let at = begin(&s);
    assert!(near(at.0, 4.0 + 37.5 / MM) && near(at.1, 6.0), "glued at the point: {at:?}");
    run(&mut s, "shape.move", json!({ "ids": [c], "dx": 1.0, "dy": -0.5 }));
    let at = begin(&s);
    assert!(near(at.0, 5.0 + 37.5 / MM) && near(at.1, 5.5), "moved with the container: {at:?}");
    run(&mut s, "shape.resize", json!({ "id": c, "x": 3.0, "y": 4.0, "width": 4.0, "height": 3.0 }));
    let (w, x, y) = {
        let doc = s.document().unwrap();
        (number(doc, c, "Width"), number(doc, c, "PinX"), number(doc, c, "PinY"))
    };
    assert!(near(w, 4.0));
    let at = begin(&s);
    assert!(near(at.0, x + 2.0) && near(at.1, y), "the point stays the middle of the right side: {at:?}");
}

#[test]
fn a_decorative_design_keeps_its_size_and_four_points() {
    let mut s = session();
    let styles = run(&mut s, "container.styles", json!({}));
    let design = styles["designs"][0]["id"].as_str().unwrap().to_owned();
    let c = id_of(&run(&mut s, "container.add", json!({ "style": design, "x": 4.0, "y": 5.0 })));
    let doc = s.document().unwrap();
    assert!(near(number(doc, c, "Width"), 240.0 / 72.0));
    assert!(near(number(doc, c, "Height"), 130.0 / 72.0));
    assert_eq!(rows_in(doc, c, "Connection"), 4);
}

/// A drawing read from a file holds a container of a reference style: a master with that universal name and a shape of it that says it is a container.
fn foreign_container(s: &mut Session, master_name: &str) -> u32 {
    let made = id_of(&run(s, "container.add", json!({ "style": "frame", "x": 2.0, "y": 2.0 })));
    s.edit("test", |doc| {
        let mut master = Master { id: 90, name_u: Some(Arc::from(master_name)), name: Some(Arc::from(master_name)), ..Master::default() };
        master.shapes.push(Arc::new(Shape::new(5)));
        doc.add_master(master).unwrap();
        let at = doc.find_shape(Owner::Page(1), made).unwrap();
        let shape = crate::draw::shape_mut(doc, 1, &at.path).unwrap();
        shape.master = Some(90);
        let mut sheet = Sheet::default();
        let mut user = Section::new("User", None);
        let mut row = Row { name: Some(Arc::from("msvStructureType")), ..Row::default() };
        row.cells.insert(CellName::new("Value"), Cell::constant(Value::from_text("Container")).with_unit("STR"));
        user.rows.push(Arc::new(row));
        sheet.sections.push(Arc::new(user));
        shape.sheet = Arc::new(sheet);
        Ok(())
    })
    .unwrap();
    made
}

#[test]
fn a_container_of_a_reference_style_read_from_a_file_offers_its_nearest_style_and_keeps_its_cells() {
    assert_eq!(NEAREST.len(), 14);
    for &(name, style) in NEAREST.iter() {
        let mut s = session();
        let id = foreign_container(&mut s, name);
        let before = Arc::clone(&s.document().unwrap().shape(&s.document().unwrap().find_shape(Owner::Page(1), id).unwrap()).unwrap().sheet);
        let info = run(&mut s, "container.info", json!({ "ids": [id] }));
        assert_eq!(info["containers"][0]["style"], Json::Null, "{name}: not one DiaCraft made");
        assert_eq!(info["containers"][0]["nearest_style"], style, "{name}");
        let doc = s.document().unwrap();
        assert_eq!(&before, &doc.shape(&doc.find_shape(Owner::Page(1), id).unwrap()).unwrap().sheet, "{name}: the question changes nothing");
    }
    let mut s = session();
    let id = foreign_container(&mut s, "A Box of Our Own");
    assert_eq!(run(&mut s, "container.info", json!({ "ids": [id] }))["containers"][0]["nearest_style"], Json::Null);
}
