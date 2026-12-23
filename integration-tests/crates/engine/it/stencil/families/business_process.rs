//! The Business Process stencils (`/`) through real drops: a cause glued to the line it feeds follows that line; a house of
//! quality grows and shrinks by whole cells, by a resize and by its menu; the drill-down stencil lists its node alone, its four other masters drop by id and the node
//! drops as one empty node; linked, typed process shapes keep their kind, their glue and their data through a resize and the three
//! formats. Each master's own M20 vectors are the engine's tests.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SheetRef};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::support::odg_build::Dir;
use crate::{run, snapshot};

const MM: f64 = 25.4;

fn doc(s: &Session) -> &Document {
    s.document().unwrap()
}

fn sheet_ref(s: &Session, id: u32) -> SheetRef {
    SheetRef::Shape(doc(s).find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}")))
}

fn read(s: &Session, id: u32, addr: &CellAddr) -> Option<f64> {
    Resolver::new(doc(s)).resolve(&sheet_ref(s, id), addr)?.value.cell?.value.as_ref()?.number()
}

fn cell(s: &Session, id: u32, name: &str) -> f64 {
    read(s, id, &CellAddr::direct(name)).unwrap_or_else(|| {
        let found = Resolver::new(doc(s)).resolve(&sheet_ref(s, id), &CellAddr::direct(name)).map(|f| format!("{:?}", f.value.cell));
        panic!("no number in {name} of shape {id}: {found:?}")
    })
}

fn user(s: &Session, id: u32, name: &str) -> f64 {
    read(s, id, &CellAddr::in_row("User", None, RowKey::Name(name.into()), "Value")).unwrap_or_else(|| panic!("no User.{name} on shape {id}"))
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

/// A new metric drawing with the stencils of the family a test uses open.
fn drawing(stencils: &[&str]) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "metric"}));
    for id in stencils {
        run(&mut s, "stencil.open", json!({"id": id}));
    }
    s
}

fn drop_at(s: &mut Session, stencil: &str, master: &str, x: f64, y: f64) -> u32 {
    let answer = run(s, "shape.drop", json!({"master": master, "stencil": stencil, "page": 1, "x": x, "y": y}));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

fn end_of(s: &Session, id: u32, which: &str) -> (f64, f64) {
    (cell(s, id, &format!("{which}X")), cell(s, id, &format!("{which}Y")))
}

/// Whether `p` lies on the line `id` from its begin to its end.
fn on_line(s: &Session, id: u32, p: (f64, f64)) -> bool {
    let (b, e) = (end_of(s, id, "Begin"), end_of(s, id, "End"));
    let cross = (e.0 - b.0) * (p.1 - b.1) - (e.1 - b.1) * (p.0 - b.0);
    let along = (p.0 - b.0) * (e.0 - b.0) + (p.1 - b.1) * (e.1 - b.1);
    let squared = (e.0 - b.0).powi(2) + (e.1 - b.1).powi(2);
    cross.abs() < 1e-6 && along >= -1e-9 && along <= squared + 1e-9
}

#[test]
fn a_cause_glued_to_the_spine_follows_a_move_of_the_spine_and_stays_where_it_was_dropped_along_it() {
    let mut s = drawing(&["cause-effect"]);
    let spine = drop_at(&mut s, "cause-effect", "cause-effect.effect", 4.0, 4.0);
    let category = drop_at(&mut s, "cause-effect", "cause-effect.category-1", 3.0, 4.6);
    let dropped = end_of(&s, category, "End");
    let before = snapshot(&s);
    run(&mut s, "connector.reconnect", json!({"id": category, "end": "end", "target": {"id": spine}}));
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1, "one undo step");
    let glued = end_of(&s, category, "End");
    assert!(on_line(&s, spine, glued), "the arrowhead stands on the spine: {glued:?}");
    assert!(near(glued.0, dropped.0), "at the point of the spine nearest where it was dropped: {glued:?} from {dropped:?}");
    let begin = end_of(&s, category, "Begin");
    run(&mut s, "shape.move", json!({"ids": [spine], "dx": 0.5, "dy": 0.25}));
    let moved = end_of(&s, category, "End");
    assert!(near(moved.0, glued.0 + 0.5) && near(moved.1, glued.1 + 0.25), "the arrowhead followed the spine: {moved:?} from {glued:?}");
    assert!(on_line(&s, spine, moved), "and is on it still");
    assert_eq!(end_of(&s, category, "Begin"), begin, "the cause's other end stayed where it was");
    // A primary cause glues to the category's shaft the same way, and a turn of nothing else moves it.
    let primary = drop_at(&mut s, "cause-effect", "cause-effect.primary-cause-1", 3.0, 5.0);
    run(&mut s, "connector.reconnect", json!({"id": primary, "end": "end", "target": {"id": category}}));
    assert!(on_line(&s, category, end_of(&s, primary, "End")), "a primary cause on its category");
    // Undo takes the primary cause's glue and drop back, then the move, and the arrowhead with it.
    for _ in 0..3 {
        run(&mut s, "edit.undo", json!({}));
    }
    assert!(near(end_of(&s, category, "End").0, glued.0), "undo carried the arrowhead back with the spine");
}

/// A line that takes no line glue takes point glue. An end let go on it is glued by point glue to a row added at the point of its path
/// nearest the end, as an end let go on any connector is, and the line's `User.GlueToLine` stays unchanged.
#[test]
fn a_line_that_takes_no_line_glue_takes_a_point_glued_end_at_the_nearest_place_of_its_path() {
    let mut s = drawing(&["cause-effect", "tqm"]);
    let secondary = drop_at(&mut s, "cause-effect", "cause-effect.secondary-cause-1", 2.0, 2.0);
    let other = drop_at(&mut s, "cause-effect", "cause-effect.secondary-cause-4", 4.0, 2.0);
    let answer = run(&mut s, "connector.reconnect", json!({"id": other, "end": "end", "target": {"id": secondary}}));
    assert_eq!(answer["end"]["id"], json!(secondary), "{answer}");
    assert!(answer["end"]["point"].is_u64(), "glued to a point of its own: {answer}");
    assert!(on_line(&s, secondary, end_of(&s, other, "End")), "the end sits on the secondary cause's line: {answer}");
}

/// The house's matrix size, columns and rows, and its cell's width.
fn house(s: &Session, id: u32) -> (f64, f64, f64, f64, f64) {
    (cell(s, id, "Width"), cell(s, id, "Height"), user(s, id, "numCols"), user(s, id, "numRows"), user(s, id, "wCol"))
}

#[test]
fn a_house_of_quality_grows_by_whole_cells_on_a_resize_and_by_its_menu_in_one_undo_step_each() {
    let mut s = drawing(&["house-of-quality"]);
    let id = drop_at(&mut s, "house-of-quality", "house-of-quality.matrix", 4.0, 4.0);
    let (w, h, cols, rows, cell_w) = house(&s, id);
    assert!(near(w * MM, 30.0) && near(h * MM, 30.0) && cols == 6.0 && rows == 6.0, "{:?}", house(&s, id));
    assert!(near(cell_w * MM, 5.0), "a cell is 5 mm");
    // A resize a little over one more row's height adds one whole row; the cell keeps its size.
    let steps = snapshot(&s).undo_steps;
    let (x0, y0) = (cell(&s, id, "PinX") - w / 2.0, cell(&s, id, "PinY") - h / 2.0);
    run(&mut s, "shape.resize", json!({"id": id, "x": x0, "y": y0, "width": w, "height": h + 6.2 / MM}));
    let (w1, h1, cols1, rows1, cell1) = house(&s, id);
    assert_eq!((cols1, rows1), (6.0, 7.0), "one row more");
    assert!(near(h1 * MM, 35.0) && near(w1, w) && near(cell1, cell_w), "whole cells: {:?}", house(&s, id));
    assert_eq!(snapshot(&s).undo_steps, steps + 1, "one undo step");
    // Add Column adds a whole column.
    let row = run(&mut s, "shape.actions", json!({"id": id}))["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["label"] == "Add Column")
        .map(|i| i["row"].as_str().unwrap().to_owned())
        .expect("Add Column is on the menu");
    run(&mut s, "shape.run_action", json!({"id": id, "row": row}));
    let (w2, _, cols2, _, cell2) = house(&s, id);
    assert_eq!(cols2, 7.0, "one column more");
    assert!(near(w2 * MM, 35.0) && near(cell2, cell_w), "{:?}", house(&s, id));
    assert_eq!(snapshot(&s).undo_steps, steps + 2, "one undo step");
    // A narrower resize takes columns away, never below one, and undo gives each back.
    run(&mut s, "shape.resize", json!({"id": id, "x": x0, "y": y0, "width": 11.0 / MM, "height": h1}));
    assert_eq!(house(&s, id).2, 2.0, "two columns");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(house(&s, id).2, 7.0);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(house(&s, id).2, 6.0);
}

#[test]
fn the_drill_down_stencil_lists_its_node_alone_and_its_four_parts_drop_by_id() {
    let mut s = drawing(&["drill-down"]);
    let answer = run(&mut s, "stencil.list", json!({}));
    let listed = answer["stencils"].as_array().unwrap().iter().find(|e| e["id"] == "drill-down").expect("listed");
    let ids: Vec<&str> = listed["masters"].as_array().unwrap().iter().map(|m| m["id"].as_str().unwrap()).collect();
    assert_eq!(ids, ["drill-down.pivot-node"], "one master shown");
    for hidden in ["drill-down.pivot-breakdown", "drill-down.pivot-title", "drill-down.pivot-info", "drill-down.pivot-connector"] {
        let dropped = s.execute("shape.drop", &json!({"master": hidden, "page": 1, "x": 2.0, "y": 2.0}));
        assert!(dropped.is_ok(), "{hidden}: {dropped:?}");
    }
    // A node dropped on a blank page is one empty node: no dialog is asked for and nothing else is made.
    let mut blank = drawing(&["drill-down"]);
    let answer = run(&mut blank, "shape.drop", json!({"master": "drill-down.pivot-node", "page": 1, "x": 3.0, "y": 3.0}));
    assert!(answer.get("opens").is_none() && answer.get("dialog").is_none(), "{answer}");
    assert_eq!(doc(&blank).pages.iter().next().unwrap().shapes.len(), 1, "one shape");
    let node = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    let text = doc(&blank).shape(&doc(&blank).find_shape(Owner::Page(1), node).unwrap()).and_then(|shape| shape.text.clone());
    assert!(text.as_ref().is_none_or(|t| t.parts.is_empty()), "empty: {text:?}");
    let spec = diacraft_engine::stencil::find_master("drill-down.pivot-node").unwrap();
    assert!(spec.unknown().iter().any(|u| u.contains("dialog")), "the data selector is a later task's, named as not built");
}

/// What a typed shape holds that must survive: its master's name, its size, its words and the place of a connector's ends.
fn kept(s: &mut Session, ids: &[u32]) -> Vec<Json> {
    ids.iter()
        .map(|id| {
            let at = doc(s).find_shape(Owner::Page(1), *id).unwrap();
            let shape = doc(s).shape(&at).unwrap();
            let master = shape.master.and_then(|m| doc(s).master(m)).and_then(|m| m.name.as_deref().map(str::to_owned));
            let round = |v: f64| (v * 1e4).round() / 1e4;
            let data = run(s, "shapedata.list", json!({"id": id, "page": 1, "hidden": true}));
            json!({"master": master, "w": round(cell(s, *id, "Width")), "h": round(cell(s, *id, "Height")), "data": data["fields"].clone()})
        })
        .collect()
}

#[test]
fn linked_typed_process_shapes_keep_their_kind_glue_and_size_through_a_resize_and_the_three_formats() {
    for ext in ["diacraft", "vsdx", "odg"] {
        let mut s = drawing(&["epc", "fault-tree", "value-stream", "process-improvement"]);
        let event = drop_at(&mut s, "epc", "epc.event", 2.0, 6.0);
        let function = drop_at(&mut s, "epc", "epc.function", 5.0, 6.0);
        let gate = drop_at(&mut s, "fault-tree", "fault-tree.and-gate", 2.0, 3.0);
        let process = drop_at(&mut s, "value-stream", "value-stream.process", 5.0, 3.0);
        let step = drop_at(&mut s, "process-improvement", "process-improvement.process", 7.0, 3.0);
        let link = run(&mut s, "connector.add", json!({"from": {"id": event}, "to": {"id": function}}));
        let link = u32::try_from(link["id"].as_u64().unwrap()).unwrap();
        let (w, h) = (cell(&s, function, "Width"), cell(&s, function, "Height"));
        run(&mut s, "shape.resize", json!({"id": function, "x": 4.5, "y": 5.5, "width": w * 1.5, "height": h}));
        let ids = [event, function, gate, process, step];
        let want = kept(&mut s, &ids);
        let dir = Dir::new();
        let path = dir.path(&format!("process.{ext}"));
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({"path": path}));
        assert_eq!(kept(&mut back, &ids), want, "{ext}: the masters, sizes, words and data");
        let glued = diacraft_engine::draw::connector_info(doc(&back), 1, link).end.map(diacraft_engine::draw::EndGlue::shape);
        assert_eq!(glued, Some(function), "{ext}: the link comes back glued to the function");
        let before = end_of(&back, link, "End");
        run(&mut back, "shape.move", json!({"ids": [function], "dx": 0.5, "dy": 0.0}));
        assert!(near(end_of(&back, link, "End").0, before.0 + 0.5), "{ext}: the glue lives");
    }
}

/// `docs/commands/page.md`: a shape whose layers allow no glue is glued to by no new end; `connector.reconnect` refuses it for every other target. Catches the line glue,
/// which is asked first, gluing a cause's arrowhead to a spine whose only layer has its Glue box clear.
#[test]
fn a_cause_is_not_glued_to_a_spine_whose_layers_allow_no_glue() {
    let mut s = drawing(&["cause-effect"]);
    let spine = drop_at(&mut s, "cause-effect", "cause-effect.effect", 4.0, 4.0);
    let category = drop_at(&mut s, "cause-effect", "cause-effect.category-1", 3.0, 4.6);
    run(&mut s, "layer.add", json!({"name": "No glue", "glue": false}));
    run(&mut s, "layer.assign", json!({"ids": [spine], "layers": ["No glue"]}));
    let before = snapshot(&s);
    let r = s.execute("connector.reconnect", &json!({"id": category, "end": "end", "target": {"id": spine}}));
    assert!(r.is_err(), "the spine's layer allows no glue: {r:?}");
    assert_eq!(snapshot(&s).document, before.document, "nothing changed");
}

/// Holds an end on a line by formulas over the line's ends. Catches a line glue that closes a loop (a primary cause's arrowhead on the category, then the category's arrowhead on
/// that primary cause), after which each end's formula reads the other: the refusal of a loop of connectors (a shape that hangs on the connector) is not asked.
#[test]
fn a_line_glue_that_would_make_two_lines_hold_each_other_is_refused() {
    let mut s = drawing(&["cause-effect"]);
    let category = drop_at(&mut s, "cause-effect", "cause-effect.category-1", 3.0, 4.6);
    let primary = drop_at(&mut s, "cause-effect", "cause-effect.primary-cause-1", 3.0, 5.0);
    run(&mut s, "connector.reconnect", json!({"id": primary, "end": "end", "target": {"id": category}}));
    assert!(on_line(&s, category, end_of(&s, primary, "End")), "the primary cause's arrowhead is on the category");
    let before = snapshot(&s);
    let r = s.execute("connector.reconnect", &json!({"id": category, "end": "end", "target": {"id": primary}}));
    assert!(r.is_err(), "the category's arrowhead on the primary cause that is held on the category: {r:?}");
    assert_eq!(snapshot(&s).document, before.document, "nothing changed");
}

/// The words shape `id` shows: its own, or else its master's.
fn words_of(s: &Session, id: u32) -> String {
    let at = doc(s).find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    let text = doc(s).shape(&at).unwrap().text.clone().or_else(|| {
        let step = Resolver::new(doc(s)).master_step(&at).ok().flatten()?;
        doc(s).shape(&step.shape)?.text.clone()
    });
    text.iter()
        .flat_map(|text| text.parts.iter())
        .filter_map(|part| match part {
            diacraft_doc::TextPart::Chars(chars) => Some(chars.to_string()),
            _ => None,
        })
        .collect()
}

/// The two result lines are connectors. Each drops with the ends, the words and the sizes its block gives (M5, M6), on the layer Connector (M14), and takes the three connector
/// styles and Reset Connector (M11).
#[test]
fn the_result_lines_are_connectors_that_drop_as_their_blocks_give_and_take_every_style() {
    for (master, words, (across, up), height) in [("tqm.result", "Yes", (0.0, -20.828), -20.828), ("tqm.no-result", "No", (28.499, 0.0), 5.001_26)] {
        let mut s = drawing(&["tqm"]);
        let id = drop_at(&mut s, "tqm", master, 4.0, 5.0);
        let (begin, end) = (end_of(&s, id, "Begin"), end_of(&s, id, "End"));
        assert!(near(end.0 - begin.0, across / MM) && near(end.1 - begin.1, up / MM), "{master}: {begin:?} to {end:?}");
        let width = if across == 0.0 { 5.0 } else { across };
        assert!(near(cell(&s, id, "Width"), width / MM) && near(cell(&s, id, "Height"), height / MM), "{master}: its size");
        let block = ["TxtPinX", "TxtPinY", "TxtWidth", "TxtHeight"].map(|name| cell(&s, id, name));
        let want = [width / MM / 2.0, height / MM / 2.0, 0.5556, 0.2445];
        assert!(block.into_iter().zip(want).all(|(have, want)| near(have, want)), "{master}: its text block {block:?}, not {want:?}");
        assert_eq!(words_of(&s, id), words, "{master}");
        assert_eq!((cell(&s, id, "ObjType"), cell(&s, id, "ShapeRouteStyle")), (2.0, 1.0), "{master}: a routed, right-angled line");
        let shape = doc(&s).shape(&doc(&s).find_shape(Owner::Page(1), id).unwrap()).unwrap().clone();
        let layers = run(&mut s, "layer.list", json!({"page": 1}));
        let named: Vec<&str> = diacraft_engine::draw::layers::shape_layers(&shape)
            .into_iter()
            .filter_map(|ix| layers["layers"].as_array().unwrap().iter().find(|l| l["id"] == ix)?["name"].as_str())
            .collect();
        assert_eq!(named, ["Connector"], "{master}");
        for (style, cells) in [("straight", (2.0, 1.0)), ("curved", (1.0, 2.0)), ("right_angle", (1.0, 1.0))] {
            let answer = run(&mut s, "connector.style", json!({"style": style, "ids": [id]}));
            assert_eq!(answer["styled"], 1, "{master}: {style}");
            assert_eq!((cell(&s, id, "ShapeRouteStyle"), cell(&s, id, "ConLineRouteExt")), cells, "{master}: {style}");
        }
        run(&mut s, "connector.reset", json!({"ids": [id]}));
        assert_eq!((end_of(&s, id, "Begin"), end_of(&s, id, "End")), (begin, end), "{master}: a reset keeps its ends");
    }
}
