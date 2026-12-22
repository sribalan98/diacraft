//! Icon masters: the data `cargo xtask icons` makes of the pinned outline icons, made into masters, opened as a stencil, dropped, resized, edited,
//! saved and reopened. The icons are examples that only these tests hold: no built-in stencil has them.
//!
//! The boxes the tests expect are read off the two source files by hand (their points on the 24 by 24 view box, y down), not off the generated data.
#![deny(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss)]

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SectionKey, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::iconset::{IconDef, IconPath, IconSeg, MAX_ICONS, icon_master, stencil_document};
use diacraft_geom::kurbo::{Rect, Shape as _, Size};
use diacraft_vsdx::{Kind, Variant, WriteOptions, write_with};
use serde_json::json;

use crate::draw::shapes::edit::doc;
use crate::stencil::store::stencil_open::{Dir, open};
use crate::{blank_session, check_session, run};

mod examples {
    use super::{IconDef, IconPath, IconSeg};

    include!("iconset/tabler_examples.rs");
}

/// The box of the bulb's outline as shares of the master: its rays reach 3 and 21 of 24 on x, its top ray 3 and its foot 21 on y.
const BULB: Rect = Rect::new(0.125, 0.125, 0.875, 0.875);
/// The box of the cloud's outline: x from 2 to 22, y from 18.004 (the foot) to about 5.0 (the top of its crown) on the view box.
const CLOUD: Rect = Rect::new(2.0 / 24.0, 1.0 - 18.004 / 24.0, 22.0 / 24.0, 0.7917);

const GOOD: IconDef = IconDef {
    id: "demo.good",
    name: "Good",
    guid: "{00000000-0000-8000-8000-000000000001}",
    width: 1.0,
    height: 1.0,
    stroke: 0.08,
    paths: &[IconPath { start: (0.0, 0.0), segs: &[IconSeg::Line(1.0, 1.0)] }],
};

static LONG_RUN: [IconSeg; 1_024] = [IconSeg::Line(0.5, 0.5); 1_024];
static LONG_PATHS: [IconPath; 1] = [IconPath { start: (0.0, 0.0), segs: &LONG_RUN }];
const MANY_RUNS: [IconPath; 65] = [IconPath { start: (0.0, 0.0), segs: &[IconSeg::Line(1.0, 1.0)] }; 65];

fn example(id: &str) -> &'static IconDef {
    examples::EXAMPLES.iter().find(|i| i.id == id).unwrap_or_else(|| panic!("no example {id}"))
}

/// The `.vssx` bytes of a stencil of `icons`.
fn stencil_bytes(icons: &[IconDef]) -> Vec<u8> {
    let drawing = stencil_document(icons).expect("a stencil");
    let options = WriteOptions { variant: Some(Variant { kind: Kind::Stencil, macro_enabled: false }), ..WriteOptions::default() };
    write_with(&drawing, None, &options).expect("written").bytes
}

fn shape_at(d: &Document, id: u32) -> SheetRef {
    SheetRef::Shape(d.find_shape(Owner::Page(1), id).expect("the shape"))
}

/// The number the shape's cell `name` holds, found by inheritance.
fn number(d: &Document, id: u32, name: &str) -> f64 {
    Resolver::new(d)
        .resolve(&shape_at(d, id), &CellAddr::direct(name))
        .and_then(|found| found.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()))
        .unwrap_or_else(|| panic!("shape {id} has no number in {name}"))
}

/// The number of `Geometry` sections the shape draws, its own and its master's.
fn sections(d: &Document, id: u32) -> Vec<SectionKey> {
    Resolver::new(d).effective_sections(&shape_at(d, id), "Geometry").expect("geometry")
}

/// The box of what the shape draws, in its own frame, in inches: every section's rows as the renderer reads them, built by the geometry crate.
fn drawn_box(d: &Document, id: u32) -> Rect {
    let sheet = shape_at(d, id);
    let resolver = Resolver::new(d);
    let size = Size::new(number(d, id, "Width"), number(d, id, "Height"));
    let mut found: Option<Rect> = None;
    for key in sections(d, id) {
        let rows = resolver.effective_rows(&sheet, &key).expect("rows");
        let (geometry, skipped) = diacraft_render::geom_rows(&rows);
        assert_eq!(skipped, 0, "a row of a type nobody reads");
        let built = diacraft_geom::build_paths(&geometry, size).expect("a path");
        assert!(built.warnings.is_empty(), "{:?}", built.warnings);
        let outline = built.stroke.bounding_box();
        found = Some(found.map_or(outline, |all| all.union(outline)));
    }
    found.expect("something drawn")
}

#[track_caller]
fn assert_box(d: &Document, id: u32, shares: Rect, (width, height): (f64, f64)) {
    let got = drawn_box(d, id);
    let want = Rect::new(shares.x0 * width, shares.y0 * height, shares.x1 * width, shares.y1 * height);
    for (a, b) in [(got.x0, want.x0), (got.y0, want.y0), (got.x1, want.x1), (got.y1, want.y1)] {
        assert!((a - b).abs() < 2.0e-3 * width.max(height), "box {got:?}, expected {want:?}");
    }
}

/// A session with the examples' stencil open as `file-1`, and the folder that holds it.
fn world() -> (Session, Dir) {
    let dir = Dir::new();
    let path = dir.write("icons.vssx", &stencil_bytes(examples::EXAMPLES));
    let mut s = blank_session();
    open(&mut s, &path);
    (s, dir)
}

fn drop_icon(s: &mut Session, name: &str, x: f64) -> u32 {
    let answer = run(s, "shape.drop", json!({"master": name, "stencil": "file-1", "page": 1, "x": x, "y": 4.0}));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

#[test]
fn each_icon_is_a_master_with_one_geometry_section_for_each_run_in_relative_rows() {
    for (id, runs) in [("tabler.bulb", 7), ("tabler.cloud", 1)] {
        let def = example(id);
        assert_eq!(def.paths.len(), runs, "{id}");
        let master = icon_master(def, 1).unwrap();
        assert_eq!(master.unique_id.as_deref(), Some(def.guid));
        assert_eq!(master.raw.get("BaseID"), Some(def.guid));
        assert_eq!(master.name.as_deref(), Some(def.name));
        assert_eq!(master.shapes.len(), 1);
        let shape = master.shapes.get(0).unwrap();
        let geometry: Vec<_> = shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").collect();
        assert_eq!(geometry.len(), runs, "{id}");
        for section in geometry {
            assert_eq!(section.rows.first().unwrap().row_type.as_deref(), Some("RelMoveTo"));
            assert!(section.rows.iter().all(|r| matches!(r.row_type.as_deref(), Some("RelMoveTo" | "RelLineTo" | "RelCubBezTo" | "RelQuadBezTo"))));
        }
    }
}

#[test]
fn an_icon_opened_from_a_stencil_drops_as_its_outline_and_follows_a_resize() {
    let (mut s, _dir) = world();
    let listed = run(&mut s, "stencil.list", json!({}));
    let opened = listed["stencils"].as_array().unwrap().iter().find(|st| st["id"] == "file-1").unwrap();
    let names: Vec<&str> = opened["masters"].as_array().unwrap().iter().map(|m| m["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["Bulb", "Cloud"]);
    let bulb = drop_icon(&mut s, "Bulb", 2.0);
    let cloud = drop_icon(&mut s, "Cloud", 5.0);
    let d = doc(&s);
    assert_box(d, bulb, BULB, (1.0, 1.0));
    assert_box(d, cloud, CLOUD, (1.0, 1.0));
    assert_eq!(sections(d, bulb).len(), 7);
    // The outline is drawn with the icon's own stroke (2 of 24 on an inch) and round ends, and nothing fills it.
    assert!((number(d, bulb, "LineWeight") - 2.0 / 24.0).abs() < 1.0e-6);
    assert_eq!(number(d, bulb, "LineCap"), 0.0);
    // A resize of any proportion carries every point: the rows are shares of the box.
    run(&mut s, "shape.resize", json!({"id": cloud, "x": 4.0, "y": 3.0, "width": 3.0, "height": 0.5}));
    assert_box(doc(&s), cloud, CLOUD, (3.0, 0.5));
    run(&mut s, "edit.undo", json!({}));
    assert_box(doc(&s), cloud, CLOUD, (1.0, 1.0));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_cell_of_an_icon_instance_can_be_edited_and_undone() {
    let (mut s, _dir) = world();
    let bulb = drop_icon(&mut s, "Bulb", 3.0);
    // The first run of the bulb is its left ray, from 3/24 to 4/24: move its end to the middle of the box.
    run(&mut s, "sheet.set_cell", json!({"id": bulb, "page": 1, "cell": "Geometry1.X2", "formula": "0.5"}));
    let at = doc(&s).find_shape(Owner::Page(1), bulb).unwrap();
    let own = |d: &Document| -> Vec<usize> { d.shape(&at).unwrap().sheet.sections.iter().map(|section| section.rows.len()).collect() };
    assert_eq!(own(doc(&s)), [1], "the instance holds the one row it changed and inherits the rest");
    assert_eq!(sections(doc(&s), bulb).len(), 7);
    let changed = Resolver::new(doc(&s))
        .resolve(&shape_at(doc(&s), bulb), &CellAddr::in_row("Geometry", Some(0), RowKey::Ix(2), "X"))
        .and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()));
    assert_eq!(changed, Some(0.5));
    run(&mut s, "edit.undo", json!({}));
    assert_box(doc(&s), bulb, BULB, (1.0, 1.0));
}

#[test]
fn a_drawing_saved_with_icons_keeps_their_geometry_when_it_is_opened_again() {
    for extension in ["vsdx", "diacraft"] {
        let (mut s, dir) = world();
        drop_icon(&mut s, "Bulb", 2.0);
        let cloud = drop_icon(&mut s, "Cloud", 5.0);
        run(&mut s, "shape.resize", json!({"id": cloud, "x": 4.0, "y": 3.0, "width": 2.0, "height": 1.5}));
        let path = dir.path(&format!("saved.{extension}"));
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({"path": path}));
        let d = doc(&again);
        let ids: Vec<u32> = d.page(1).unwrap().shapes.iter().map(|shape| shape.id).collect();
        let [bulb, cloud] = ids.as_slice() else { panic!("{extension}: {ids:?}") };
        assert_box(d, *bulb, BULB, (1.0, 1.0));
        assert_box(d, *cloud, CLOUD, (2.0, 1.5));
        assert_eq!(sections(d, *bulb).len(), 7, "{extension}");
        assert_eq!(check_session(&again), Ok(()));
    }
}

#[test]
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a pixel coordinate on the 96 dpi page is non-negative and fits usize")]
fn the_export_of_a_page_shows_the_outline_and_no_fill() {
    let (mut s, dir) = world();
    // A 1 by 1 inch icon centred at (2, 4): its lower left corner is at (1.5, 3.5).
    drop_icon(&mut s, "Bulb", 2.0);
    let path = dir.path("page.png");
    run(&mut s, "file.export", json!({"path": path, "dpi": 96}));
    let bytes = std::fs::read(&path).unwrap();
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes)).read_info().unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut pixels).unwrap();
    let channels = info.color_type.samples();
    // The page point (x, y) in inches as the pixel that holds it: the picture is the page, its top row the page's top.
    let page_height = f64::from(info.height) / 96.0;
    let dark = |x: f64, y: f64| {
        let (column, row) = ((x * 96.0) as usize, ((page_height - y) * 96.0) as usize);
        let at = (row * info.width as usize + column) * channels;
        pixels[at] < 128
    };
    // The middle of the top ray, at (12, 3.5) of the view box: x = 1.5 + 12/24, y = 3.5 + 1 - 3.5/24.
    assert!(dark(2.0, 4.5 - 3.5 / 24.0), "the top ray is drawn");
    // The middle of the bulb, inside its outline, is paper: nothing fills it.
    assert!(!dark(2.0, 4.5 - 12.0 / 24.0), "nothing fills the bulb");
    // The corner of the box is paper.
    assert!(!dark(1.52, 3.52), "the corner of the box is empty");
}

#[test]
fn a_definition_that_breaks_a_bound_is_refused_and_makes_nothing() {
    assert!(icon_master(&GOOD, 1).is_ok());
    let cases: &[(&str, IconDef)] = &[
        ("id", IconDef { id: "Not An Id", ..GOOD }),
        ("name", IconDef { name: "", ..GOOD }),
        ("guid", IconDef { guid: "{1234}", ..GOOD }),
        ("size", IconDef { width: 0.0, ..GOOD }),
        ("size", IconDef { height: f64::NAN, ..GOOD }),
        ("size", IconDef { width: 1.0e9, ..GOOD }),
        ("stroke", IconDef { stroke: -1.0, ..GOOD }),
        ("path", IconDef { paths: &[], ..GOOD }),
        ("segment", IconDef { paths: &[IconPath { start: (0.0, 0.0), segs: &[] }], ..GOOD }),
        ("point", IconDef { paths: &[IconPath { start: (f64::NAN, 0.0), segs: &[IconSeg::Line(1.0, 1.0)] }], ..GOOD }),
        ("point", IconDef { paths: &[IconPath { start: (0.0, 0.0), segs: &[IconSeg::Cubic(0.0, 0.0, 9.0, 0.0, 1.0, 1.0)] }], ..GOOD }),
        ("point", IconDef { paths: &[IconPath { start: (0.0, 0.0), segs: &[IconSeg::Quad(0.0, f64::INFINITY, 1.0, 1.0)] }], ..GOOD }),
        ("runs", IconDef { paths: &MANY_RUNS, ..GOOD }),
        ("rows", IconDef { paths: &LONG_PATHS, ..GOOD }),
    ];
    for (what, bad) in cases {
        let e = icon_master(bad, 1).map(|_| ()).expect_err(what);
        assert!(e.to_string().contains(what), "{what}: {e}");
        assert!(stencil_document(std::slice::from_ref(bad)).is_err(), "{what}");
    }
}

#[test]
fn a_set_with_repeated_ids_names_or_guids_or_too_many_icons_is_refused() {
    let other = IconDef { id: "demo.other", name: "Other", guid: "{00000000-0000-8000-8000-000000000002}", ..GOOD };
    assert!(stencil_document(&[GOOD, other]).is_ok());
    for (what, bad) in
        [("id", IconDef { id: GOOD.id, ..other }), ("name", IconDef { name: "GOOD", ..other }), ("GUID", IconDef { guid: GOOD.guid, ..other })]
    {
        let e = stencil_document(&[GOOD, bad]).map(|_| ()).expect_err(what);
        assert!(e.to_string().contains(what), "{what}: {e}");
    }
    let many = vec![GOOD; MAX_ICONS + 1];
    assert!(stencil_document(&many).unwrap_err().to_string().contains("at most"));
    assert!(stencil_document(&[]).is_err(), "an empty set is no stencil");
}

#[test]
#[ignore = "a timing measure"]
fn the_largest_set_is_made_quickly() {
    // The cap's worth of icons of the most rows one holds: the stencil is made in time that grows with its size and no faster.
    let ids: Vec<(String, String, String)> =
        (0..64).map(|i| (format!("demo.i{i}"), format!("Icon {i}"), format!("{{00000000-0000-8000-8000-{i:012}}}"))).collect();
    let icons: Vec<IconDef> = ids
        .iter()
        .map(|(id, name, guid)| IconDef {
            id: id.clone().leak(),
            name: name.clone().leak(),
            guid: guid.clone().leak(),
            paths: &MANY_RUNS[..64],
            ..GOOD
        })
        .collect();
    let started = std::time::Instant::now();
    let made = stencil_document(&icons).unwrap();
    assert_eq!(made.masters.len(), 64);
    assert!(started.elapsed() < std::time::Duration::from_secs(20), "{:?}", started.elapsed());
}
