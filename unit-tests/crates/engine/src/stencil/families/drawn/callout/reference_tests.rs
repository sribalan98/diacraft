//! The Callouts gallery (and, for a US drawing): the fourteen basic tiles of `callout.insert` take the size on drop, the absence of
//! connection points, the leader's first place and the lock of the reference style each is nearest to (M5, M7, M8, M9, M19), and a callout of a drawing read from a file offers the
//! nearest tile by its master's name (M20). The eighteen decorative designs are not changed.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Master, Owner, Resolver, Row, RowKey, Section, SectionKey, Shape, Sheet, SheetRef, Value};
use serde_json::{Value as Json, json};

use crate::Session;
use crate::stencil::{CALLOUT_STYLES, Units};

const MM: f64 = 25.4;

/// The fourteen tiles in the gallery's order: id, the size on drop in millimetres, the leader's first place as shares of the box (from its bottom-left corner), whether the text is
/// held to the left, and whether the reference style locks the proportions.
const TILES: [Tile; 14] = [
    ("text_line", (25.0, 8.0), (0.25, -0.8), false, false),
    ("underlined_text", (25.0, 8.0), (-0.24, -1.125), true, false),
    ("box_line", (25.0, 8.0), (0.25, -0.8), false, false),
    ("round_box_line", (25.0, 8.0), (0.25, -0.8), false, false),
    ("oval_line", (25.0, 8.0), (0.25, -0.8), false, false),
    ("left_bracket", (25.0, 8.0), (-0.24, -1.125), false, false),
    ("right_bracket", (25.0, 8.0), (1.24, -1.125), false, false),
    ("brackets", (25.0, 8.0), (-0.24, -1.125), false, false),
    ("speech_box", (25.0, 15.0), (-0.24, -0.6), false, false),
    ("speech_round_box", (25.0, 15.0), (-0.24, -0.6), false, true),
    ("speech_oval", (25.0, 15.0), (-0.24, -0.6), false, false),
    ("thought_cloud", (25.0, 15.0), (-0.24, -0.6), false, false),
    ("header_box", (25.0, 8.0), (-0.24, -1.125), true, false),
    ("double_box", (25.0, 8.0), (-0.24, -1.125), true, false),
];

/// The reference gallery's fourteen universal names (the keys a drawing's callout is recognised by) and the DiaCraft tile each is nearest to (S-R6, M19).
const NEAREST: [(&str, &str); 14] = [
    ("Text Callout", "text_line"),
    ("Reverse", "text_line"),
    ("Sled", "underlined_text"),
    ("Orthogonal", "text_line"),
    ("Filled", "box_line"),
    ("Word Box", "box_line"),
    ("Zoom", "box_line"),
    ("Oval", "oval_line"),
    ("Orb", "oval_line"),
    ("Thought Bubble", "thought_cloud"),
    ("Word Balloon", "speech_oval"),
    ("Petal", "speech_round_box"),
    ("Notch", "header_box"),
    ("Price Tag", "double_box"),
];

/// A tile: its id, the size on drop in millimetres, the leader's first place in shares of the box, whether its text is held to the left and whether its proportions are locked.
type Tile = (&'static str, (f64, f64), (f64, f64), bool, bool);

/// A blank drawing, whose page measures in inches.
fn session() -> Session {
    let mut s = Session::new();
    // US units: a blank drawing takes the system's measurement region, and this helper's page measures in inches.
    s.execute("file.new", &json!({"units": "us"})).unwrap();
    s
}

/// The size in inches and the leader's first place that a US drawing gives the tile whose metric values are these (M5 and M8): 1 in wide, 5/16 in high for a box
/// or a bracket and 5/8 in for a balloon; the leader's end off the box at -0.25 and -1.2 of it, a balloon's at -0.25 and -0.6, the right bracket's mirrored, and under it where it was.
fn us_values((_, height_mm): (f64, f64), (fx, fy): (f64, f64)) -> ((f64, f64), (f64, f64)) {
    let balloon = height_mm == 15.0;
    let size = (1.0, if balloon { 0.625 } else { 0.3125 });
    let tip = if fy == -0.8 {
        (fx, fy)
    } else {
        let y = if balloon { -0.6 } else { -1.2 };
        (if fx > 0.5 { 1.25 } else { -0.25 }, y)
    };
    (size, tip)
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

fn number(doc: &Document, id: u32, cell: &str) -> f64 {
    let found = Resolver::new(doc).resolve(&sheet_of(doc, id), &CellAddr::direct(cell)).unwrap_or_else(|| panic!("no cell {cell} of {id}"));
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap_or_else(|| panic!("no number in {cell} of shape {id}"))
}

fn text_of(doc: &Document, id: u32, addr: &CellAddr) -> Option<f64> {
    Resolver::new(doc).resolve(&sheet_of(doc, id), addr).and_then(|f| f.value.cell?.value.as_ref()?.number())
}

fn rows_in(doc: &Document, id: u32, section: &str) -> usize {
    Resolver::new(doc).effective_rows(&sheet_of(doc, id), &SectionKey::new(section, None)).map_or(0, |rows| rows.len())
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

#[test]
fn the_table_of_tiles_is_the_gallery_in_its_order() {
    let ids: Vec<&str> = CALLOUT_STYLES.iter().map(|s| s.id).collect();
    assert_eq!(ids, TILES.map(|t| t.0));
}

#[test]
fn every_basic_tile_drops_at_its_reference_size_with_no_connection_point_and_its_leader_in_its_first_place() {
    for units in [Units::Metric, Units::Us] {
        every_tile_drops_as_its_reference(units);
    }
}

fn every_tile_drops_as_its_reference(units: Units) {
    let mut s = session();
    if units == Units::Metric {
        run(&mut s, "page.scale", json!({ "page": 1, "paper": 1, "paper_unit": "mm", "drawing": 1, "drawing_unit": "mm" }));
    }
    for (id, size_mm, place, left, locked) in TILES {
        let ((w, h), (fx, fy)) = match units {
            Units::Metric => ((size_mm.0 / MM, size_mm.1 / MM), place),
            Units::Us => us_values(size_mm, place),
        };
        let listed = run(&mut s, "callout.styles", json!({}));
        let entry = listed["styles"].as_array().unwrap().iter().find(|e| e["id"] == id).unwrap().clone();
        assert!(near(entry["width"].as_f64().unwrap(), w) && near(entry["height"].as_f64().unwrap(), h), "{id}: listed {entry}");
        let made = run(&mut s, "callout.insert", json!({ "style": id, "x": 4.0, "y": 5.0 }));
        let shape = id_of(&made);
        {
            let doc = s.document().unwrap();
            assert!(near(number(doc, shape, "Width"), w), "{id}: width {}", number(doc, shape, "Width"));
            assert!(near(number(doc, shape, "Height"), h), "{id}: height {}", number(doc, shape, "Height"));
            assert_eq!(rows_in(doc, shape, "Connection"), 0, "{id}: connection points");
            let lock = text_of(doc, shape, &CellAddr::direct("LockAspect"));
            assert_eq!(lock.is_some_and(|v| v == 1.0), locked, "{id}: LockAspect {lock:?}");
            let align = text_of(doc, shape, &CellAddr::in_row("Paragraph", None, RowKey::Ix(0), "HorzAlign"));
            assert_eq!(align.unwrap_or(1.0) == 0.0, left, "{id}: HorzAlign {align:?}");
            let size = text_of(doc, shape, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Size")).unwrap();
            assert!(near(size, 10.0 / 72.0), "{id}: text size {size}");
            for margin in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"] {
                let found = text_of(doc, shape, &CellAddr::direct(margin)).unwrap();
                assert!(near(found, 4.0 / 72.0), "{id}: {margin} {found}");
            }
        }
        let list = run(&mut s, "callout.list", json!({ "id": shape }));
        assert_eq!(list["is_callout"], true, "{id}");
        assert_eq!(list["style"], id, "{id}");
        // The one handle is the end of the leader: from the box's bottom-left corner, the shares of the reference style's.
        let tip = (list["tip"][0].as_f64().unwrap(), list["tip"][1].as_f64().unwrap());
        let expected = (4.0 - w / 2.0 + fx * w, 5.0 - h / 2.0 + fy * h);
        assert!(near(tip.0, expected.0) && near(tip.1, expected.1), "{id}: tip {tip:?}, expected {expected:?}");
        run(&mut s, "edit.undo", json!({}));
        assert!(s.document().unwrap().find_shape(Owner::Page(1), shape).is_none(), "{id}: undo takes the callout away");
    }
}

#[test]
fn a_decorative_design_keeps_its_size_and_its_four_connection_points() {
    let mut s = session();
    let made = run(&mut s, "callout.insert", json!({ "style": "tern_whisper", "x": 4.0, "y": 5.0 }));
    let id = id_of(&made);
    let listed = run(&mut s, "callout.styles", json!({}));
    let entry = listed["styles"].as_array().unwrap().iter().find(|e| e["id"] == "tern_whisper").unwrap().clone();
    let doc = s.document().unwrap();
    assert!(near(number(doc, id, "Width"), entry["width"].as_f64().unwrap()));
    assert!((number(doc, id, "Width") - 25.0 / MM).abs() > 0.1, "the design is not shrunk to the reference size: {}", number(doc, id, "Width"));
    assert_eq!(rows_in(doc, id, "Connection"), 4);
}

/// A drawing read from a file holds a callout of a reference style: a master with that universal name and a shape of it that says it is a callout.
fn foreign_callout(s: &mut Session, master_name: &str) -> u32 {
    let made = id_of(&run(s, "callout.insert", json!({ "style": "text_line", "x": 2.0, "y": 2.0 })));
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
        row.cells.insert(diacraft_doc::CellName::new("Value"), Cell::constant(Value::from_text("Callout")).with_unit("STR"));
        user.rows.push(Arc::new(row));
        sheet.sections.push(Arc::new(user));
        shape.sheet = Arc::new(sheet);
        Ok(())
    })
    .unwrap();
    made
}

#[test]
fn a_callout_of_a_reference_style_read_from_a_file_offers_its_nearest_tile_and_keeps_its_cells() {
    for (name, tile) in NEAREST {
        let mut s = session();
        let id = foreign_callout(&mut s, name);
        let before = Arc::clone(&s.document().unwrap().shape(&s.document().unwrap().find_shape(Owner::Page(1), id).unwrap()).unwrap().sheet);
        let list = run(&mut s, "callout.list", json!({ "id": id }));
        assert_eq!(list["is_callout"], true, "{name}");
        assert_eq!(list["style"], Json::Null, "{name}: not one DiaCraft made");
        assert_eq!(list["nearest_style"], tile, "{name}");
        let doc = s.document().unwrap();
        let after = &doc.shape(&doc.find_shape(Owner::Page(1), id).unwrap()).unwrap().sheet;
        assert_eq!(&before, after, "{name}: the question changes nothing");
    }
    let mut s = session();
    let id = foreign_callout(&mut s, "Somebody's Own Callout");
    assert_eq!(run(&mut s, "callout.list", json!({ "id": id }))["nearest_style"], Json::Null);
    let own = id_of(&run(&mut s, "callout.insert", json!({ "style": "box_line", "x": 6.0, "y": 6.0 })));
    assert_eq!(run(&mut s, "callout.list", json!({ "id": own }))["nearest_style"], Json::Null, "a tile of DiaCraft's own needs no nearest one");
}
