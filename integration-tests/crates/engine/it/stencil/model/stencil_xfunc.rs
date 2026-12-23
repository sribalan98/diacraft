//! The Cross-Functional Flowchart Shapes: its four shown masters and three hidden structure parts, the
//! structure a first lane makes, the separator a bare page refuses, and the cells the specification gives the parts.
#![deny(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss)]

use diacraft_doc::{CellAddr, Document, Resolver, RowKey, SectionKey, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::{connection_points, shape_frame};
use diacraft_engine::stencil::builtin_stencil;
use serde_json::{Value, json};

use crate::{blank_session, check_session, run};

const MM: f64 = 1.0 / 25.4;

/// `(id, name, width mm, height mm, shown, connection points)` in the order.
const MASTERS: [(&str, &str, f64, f64, bool, usize); 7] = [
    ("xfunc.swimlane", "Swimlane", 197.3, 30.0, true, 0),
    ("xfunc.swimlane-vertical", "Swimlane (vertical)", 45.0, 274.3, true, 0),
    ("xfunc.separator", "Separator", 0.0, 100.0, true, 0),
    ("xfunc.separator-vertical", "Separator (vertical)", 100.0, 0.0, true, 0),
    ("xfunc.frame", "CFF Container", 150.0, 100.0, false, 30),
    ("xfunc.lane-list", "Swimlane List", 125.0, 100.0, false, 0),
    ("xfunc.phase-list", "Phase List", 100.0, 150.0, false, 0),
];

/// A blank drawing whose page is measured in millimetres.
fn metric() -> Session {
    let mut s = blank_session();
    run(&mut s, "page.scale", json!({"page": 1, "paper": 1, "paper_unit": "mm", "drawing": 1, "drawing_unit": "mm"}));
    s
}

fn doc(s: &Session) -> &Document {
    s.document().unwrap()
}

fn drop(s: &mut Session, master: &str, x: f64, y: f64) -> u32 {
    let answer = run(s, "shape.drop", json!({"master": master, "page": 1, "x": x, "y": y}));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

fn sheet(s: &Session, id: u32) -> SheetRef {
    SheetRef::Shape(doc(s).find_shape(diacraft_doc::Owner::Page(1), id).unwrap())
}

fn number(s: &Session, id: u32, addr: &CellAddr) -> Option<f64> {
    Resolver::new(doc(s)).resolve(&sheet(s, id), addr).and_then(|f| f.value.cell?.value.as_ref()?.number())
}

fn cell(s: &Session, id: u32, name: &str) -> Option<f64> {
    number(s, id, &CellAddr::direct(name))
}

fn user(s: &Session, id: u32, row: &str) -> Option<String> {
    let d = doc(s);
    let found = Resolver::new(d).resolve(&sheet(s, id), &CellAddr::in_row("User", None, RowKey::name(row), "Value"))?;
    found.value.cell?.value.as_ref().map(|v| v.text().to_owned())
}

fn user_number(s: &Session, id: u32, row: &str) -> Option<f64> {
    number(s, id, &CellAddr::in_row("User", None, RowKey::name(row), "Value"))
}

fn point_rows(s: &Session, id: u32) -> usize {
    let d = doc(s);
    Resolver::new(d).effective_row_keys(&sheet(s, id), &SectionKey::new("Connection", None)).map_or(0, |rows| rows.len())
}

fn shapes(s: &Session) -> usize {
    doc(s).pages.get(0).unwrap().shapes.len()
}

fn structure(s: &mut Session) -> Value {
    let info = run(s, "swimlane.info", json!({"page": 1}));
    let all = info["structures"].as_array().unwrap();
    assert_eq!(all.len(), 1, "{info}");
    all[0].clone()
}

fn id_of(v: &Value) -> u32 {
    u32::try_from(v.as_u64().unwrap()).unwrap()
}

#[test]
#[expect(clippy::cast_precision_loss, reason = "the frame has 30 connection points, exact in f64")]
fn xf_v1_the_stencil_shows_four_masters_in_the_specifications_order_and_holds_the_three_parts_hidden() {
    let masters = builtin_stencil("cross-functional").unwrap().masters();
    let listed: Vec<(&str, &str)> = masters.iter().map(|m| (m.id, m.name)).collect();
    assert_eq!(listed, MASTERS.iter().map(|m| (m.0, m.1)).collect::<Vec<_>>());
    for (m, (id, _, w, h, shown, points)) in masters.iter().zip(MASTERS) {
        assert_eq!(!m.is_hidden(), shown, "{id}");
        assert!((m.width - w * MM).abs() < 1e-4 && (m.height - h * MM).abs() < 1e-4, "{id}: {} by {}", m.width, m.height);
        assert_eq!(m.point_count(), points, "{id}");
    }
    // M7: fifteen points along the bottom and along the top, at sixteenths of the width.
    let frame = &masters[4];
    let (w, h) = (frame.width, frame.height);
    let places = frame.connection_offsets();
    for (k, (x, y)) in places.iter().enumerate() {
        let share = ((k % 15) + 1) as f64 / 16.0;
        assert!((x - share * w).abs() < 1e-9 && (y - if k < 15 { 0.0 } else { h }).abs() < 1e-9, "point {k}: {x}, {y}");
    }
}

#[test]
fn xf_v2_a_swimlane_dropped_on_a_blank_page_makes_the_lane_the_frame_the_two_lists_and_one_phase() {
    for (master, orientation, w, h) in [("xfunc.swimlane", "horizontal", 197.3, 30.0), ("xfunc.swimlane-vertical", "vertical", 45.0, 274.3)] {
        let mut s = metric();
        let lane = drop(&mut s, master, 5.0, 6.0);
        assert_eq!(shapes(&s), 5, "{master}");
        let st = structure(&mut s);
        assert_eq!(st["orientation"], orientation, "{master}");
        assert_eq!(st["lanes"].as_array().unwrap().len(), 1);
        assert_eq!(st["phases"].as_array().unwrap().len(), 1);
        assert_eq!(id_of(&st["lanes"][0]["id"]), lane);
        let f = shape_frame(doc(&s), 1, lane).unwrap();
        assert!((f.width - w * MM).abs() < 1e-4 && (f.height - h * MM).abs() < 1e-4, "{master}: {} by {}", f.width, f.height);
        assert!((f.pin_x - 5.0).abs() < 1e-6 && (f.pin_y - 6.0).abs() < 1e-6, "{master}: centred on the drop: {f:?}");
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(shapes(&s), 0, "{master}: one undo step");
        assert_eq!(check_session(&s), Ok(()), "{master}");
    }
}

#[test]
fn xf_v3_a_separator_is_refused_on_a_bare_page_and_splits_the_phase_of_a_flowchart() {
    for (separator, lane) in [("xfunc.separator", "xfunc.swimlane"), ("xfunc.separator-vertical", "xfunc.swimlane-vertical")] {
        let mut s = metric();
        let before = (s.revision(), shapes(&s));
        let why = s.execute("shape.drop", &json!({"master": separator, "page": 1, "x": 5.0, "y": 6.0})).unwrap_err().to_string();
        assert!(why.contains("a separator needs a cross-functional flowchart"), "{separator}: {why}");
        assert_eq!((s.revision(), shapes(&s)), before, "{separator}: nothing changed");
        drop(&mut s, lane, 5.0, 6.0);
        drop(&mut s, separator, 5.0, 6.0);
        assert_eq!(structure(&mut s)["phases"].as_array().unwrap().len(), 2, "{separator}");
        assert_eq!(check_session(&s), Ok(()), "{separator}");
    }
}

/// The layout cells, the locks and the line of a part (M9, M13).
fn assert_layout(s: &Session, master: &str, (id, obj_type, weight): (u32, f64, f64)) {
    assert_eq!(cell(s, id, "ObjType"), Some(obj_type), "{master} shape {id}");
    for (name, want) in [("GlueType", 8.0), ("LockRotate", 1.0), ("LockGroup", 1.0), ("LockCalcWH", 1.0)] {
        assert_eq!(cell(s, id, name), Some(want), "{master} shape {id}: {name}");
    }
    let line = cell(s, id, "LineWeight").unwrap() * 72.0;
    assert!((line - weight).abs() < 1e-6, "{master} shape {id}: {line} pt");
}

/// The `User` rows of a lane and of the frame (M12), for lanes that lie across the page (`down`) or stand.
fn assert_lane_and_frame_rows(s: &Session, master: &str, (lane, frame): (u32, u32), down: bool) {
    assert_eq!(user(s, lane, "msvStructureType").as_deref(), Some("Container"));
    assert_eq!(user(s, lane, "msvShapeCategories").as_deref(), Some("Swimlane;DoNotContain"));
    assert_eq!(user(s, lane, "msvSDContainerExcludedCategories").as_deref(), Some("CFF Container;CFF List;Swimlane;Phase;NonCFF"));
    assert_eq!(user(s, lane, "visHeadingText").as_deref(), Some("Function"));
    assert_eq!(user(s, lane, "visMasterStencil").as_deref(), Some("xfunc_m.vss"));
    assert_eq!(user_number(s, lane, "HeadingSide"), Some(if down { 1.0 } else { 0.0 }));
    assert_eq!(user_number(s, lane, "visDirection"), Some(1.0));
    assert!((user_number(s, lane, "msvSDContainerMargin").unwrap() - 7.5 * MM).abs() < 1e-6);
    assert!(user(s, lane, "SwimlaneListGUID").is_some_and(|g| g.starts_with('{') && g.ends_with('}')), "{master}");
    assert_eq!(user(s, frame, "msvShapeCategories").as_deref(), Some("CFF Container;DoNotContain"));
    assert_eq!(user(s, frame, "msvSDContainerRequiredCategories").as_deref(), Some("CFF List"));
    assert!((user_number(s, frame, "visHeadingHeight").unwrap() - 10.0 * MM).abs() < 1e-6);
    assert!((user_number(s, frame, "visMargins").unwrap() - 7.5 * MM).abs() < 1e-6);
}

/// The `User` rows of the two lists and of a phase (M12).
fn assert_list_and_phase_rows(s: &Session, (lanes, phases, phase): (u32, u32, u32), down: bool) {
    assert_eq!(user(s, lanes, "msvStructureType").as_deref(), Some("List"));
    assert_eq!(user(s, lanes, "msvSDListRequiredCategories").as_deref(), Some("Swimlane"));
    assert_eq!(user_number(s, lanes, "msvSDListDirection"), Some(if down { 2.0 } else { 0.0 }));
    assert_eq!(user(s, phases, "msvSDListRequiredCategories").as_deref(), Some("Phase"));
    assert_eq!(user_number(s, phases, "msvSDListDirection"), Some(if down { 0.0 } else { 2.0 }));
    assert!((user_number(s, phases, "visHeadingHeight").unwrap() - 5.0 * MM).abs() < 1e-6);
    assert_eq!(user(s, phase, "msvShapeCategories").as_deref(), Some("Phase;DoNotContain"));
    assert_eq!(user_number(s, phase, "ListDirection"), Some(if down { 0.0 } else { 2.0 }));
}

/// The cells and `User` rows every part holds (M9, M12, M13).
#[test]
fn the_parts_a_drop_makes_hold_the_specifications_cells() {
    for (master, down) in [("xfunc.swimlane", true), ("xfunc.swimlane-vertical", false)] {
        let mut s = metric();
        let lane = drop(&mut s, master, 5.0, 6.0);
        let st = structure(&mut s);
        let (frame, lanes, phases, phase) = (id_of(&st["frame"]), id_of(&st["lane_list"]), id_of(&st["phase_list"]), id_of(&st["phases"][0]["id"]));
        for part in [(lane, 4.0, 0.75), (frame, 1.0, 0.75), (lanes, 4.0, 0.75), (phases, 4.0, 0.75), (phase, 4.0, 1.0)] {
            assert_layout(&s, master, part);
        }
        for id in [lane, lanes, phases, phase] {
            assert_eq!(point_rows(&s, id), 0, "{master} shape {id}: no connection points");
        }
        assert_eq!(point_rows(&s, frame), 30, "{master}: the frame's");
        assert_eq!(connection_points(doc(&s), 1, frame).len(), 30);
        assert_lane_and_frame_rows(&s, master, (lane, frame), down);
        assert_list_and_phase_rows(&s, (lanes, phases, phase), down);
        // M6: 12 pt, centred, margins of 4 pt.
        let size = number(&s, lane, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Size")).map(|v| v * 72.0);
        assert!(size.is_none_or(|pt| (pt - 12.0).abs() < 1e-6), "{master}: {size:?}");
        for name in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"] {
            assert!((cell(&s, lane, name).unwrap() * 72.0 - 4.0).abs() < 1e-6, "{master}: {name}");
        }
        // A lane inserted beside it holds the same cells.
        let next = id_of(&run(&mut s, "swimlane.insert", json!({"lane": lane}))["id"]);
        assert_eq!(user(&s, next, "msvShapeCategories").as_deref(), Some("Swimlane;DoNotContain"));
        assert_eq!(point_rows(&s, next), 0);
        assert!((user_number(&s, next, "msvSDContainerMargin").unwrap() - 7.5 * MM).abs() < 1e-6);
        assert_eq!(check_session(&s), Ok(()), "{master}");
    }
}

/// BPMN's pool is made of the same parts with BPMN's values (M7 and M10 to M12): the frame holds the CFF Container's 40 Shape Data rows,
/// its BPMN Attributes item and thirty points, the lane Pool / Lane's 14 rows and its Multi-Instance item, and the list of lanes the Swimlane List's rows.
#[test]
fn a_pools_frame_lane_and_list_hold_bpmns_cells() {
    let mut s = metric();
    run(&mut s, "stencil.open", json!({"id": "bpmn"}));
    drop(&mut s, "bpmn.pool", 5.0, 6.0);
    let st = structure(&mut s);
    let (frame, lanes, lane) = (id_of(&st["frame"]), id_of(&st["lane_list"]), id_of(&st["lanes"][0]["id"]));
    let rows = |s: &mut Session, id: u32| -> Vec<String> {
        run(s, "shapedata.list", json!({"id": id, "page": 1, "hidden": true}))["fields"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| f["row"].as_str().unwrap().to_owned())
            .collect()
    };
    let menu = |s: &mut Session, id: u32| -> Vec<String> {
        run(s, "shape.actions", json!({"id": id}))["items"].as_array().unwrap().iter().map(|i| i["label"].as_str().unwrap().to_owned()).collect()
    };
    let frame_rows = rows(&mut s, frame);
    assert_eq!(frame_rows.len(), 40, "{frame_rows:?}");
    assert_eq!((frame_rows[0].as_str(), frame_rows[39].as_str()), ("BpmnElementType", "BPMNMainPool"));
    assert_eq!(menu(&mut s, frame), ["BPMN Attributes..."]);
    assert_eq!(point_rows(&s, frame), 30);
    assert_eq!(user(&s, frame, "msvShapeCategories").as_deref(), Some("CFF Container;Pool"));
    assert_eq!(user(&s, frame, "visMasterStencil").as_deref(), Some("bpmn_u.vssx"));
    assert!((user_number(&s, frame, "visHeadingHeight").unwrap() - 0.5).abs() < 1e-6);
    let lane_rows = rows(&mut s, lane);
    assert_eq!(lane_rows.len(), 14, "{lane_rows:?}");
    assert_eq!(menu(&mut s, lane), ["Multi-Instance"]);
    assert_eq!(point_rows(&s, lane), 0);
    assert_eq!(user(&s, lane, "msvShapeCategories").as_deref(), Some("Swimlane;Lane;DoNotContain"));
    assert!((user_number(&s, lane, "msvSDContainerMargin").unwrap() - 0.25).abs() < 1e-6);
    assert_eq!(user(&s, lanes, "msvSDListRequiredCategories").as_deref(), Some("Swimlane"));
    assert!((user_number(&s, lanes, "visHeadingHeight").unwrap() - 0.5).abs() < 1e-6);
    for (id, obj_type) in [(frame, 1.0), (lane, 4.0), (lanes, 4.0)] {
        assert_layout(&s, "bpmn.pool", (id, obj_type, 0.75));
    }
    // A lane put into the pool holds the same.
    let next = id_of(&run(&mut s, "swimlane.insert", json!({"lane": lane}))["id"]);
    assert_eq!(rows(&mut s, next).len(), 14);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_hidden_part_a_program_drops_by_its_id_is_a_shape_of_its_own_with_the_specifications_size_and_cells() {
    for (id, name, w, h, _, points) in MASTERS.iter().skip(4).copied() {
        let mut s = metric();
        let shape = drop(&mut s, id, 5.0, 6.0);
        let f = shape_frame(doc(&s), 1, shape).unwrap();
        assert!((f.width - w * MM).abs() < 1e-4 && (f.height - h * MM).abs() < 1e-4, "{name}");
        assert_eq!(point_rows(&s, shape), points, "{name}");
        assert!(user(&s, shape, "msvStructureType").is_some(), "{name}");
        assert_eq!(check_session(&s), Ok(()), "{name}");
    }
}

#[test]
fn a_drop_of_a_master_by_its_display_name_in_the_stencil_still_finds_it() {
    let mut s = blank_session();
    let answer = run(&mut s, "shape.drop", json!({"master": "Swimlane", "stencil": "cross-functional", "page": 1, "x": 5.0, "y": 4.0}));
    assert_eq!(answer["name"], "Swimlane");
}
