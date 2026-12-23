//! The tests of the Schedule stencils: the inventory and the units (SV1, SV2 of each spec), every master's M20 vectors, every declared menu row run once, and the round trips of a drop. The
//! builders' own tests (a calendar, a Gantt chart, a timeline) are in `tests/`. Every test drives the public commands.

mod builders;
mod vectors;

use std::collections::BTreeMap;

use diacraft_doc::{CellAddr, Owner, Resolver, SheetRef};
use serde_json::{Value, json};
use vectors::VECTORS;

use crate::Session;
use crate::stencil::flowchart::b01_tests::every_item;

const MM_PER_INCH: f64 = 25.4;
/// Where a test drops a shape: its centre, in page inches.
pub(super) const AT: (f64, f64) = (5.0, 5.0);

/// The stencils in the order the family lists them, their titles and how many masters each shows.
const STENCILS: [(&str, &str, usize); 4] =
    [("calendar", "Calendar Shapes", 40), ("gantt", "Gantt Chart Shapes", 14), ("pert", "PERT Chart Shapes", 9), ("timeline", "Timeline Shapes", 20)];

/// A master's vector that DiaCraft does not meet, with the reason (each is a named difference, not a slip).
const DIFFERENCES: [(&str, &str); 4] = [
    // The reference's tenth row of a text entry has no label: DiaCraft's menu lists no item without words.
    ("gantt.text-entry", "menu"),
    // Right-Angle, Straight and Curved Connector and Reset Connector are the window's connector rows: no Actions row of a routed connector holds them.
    ("gantt.dynamic-connector", "menu"),
    ("pert.dynamic-connector", "menu"),
    ("timeline.dynamic-connector", "menu"),
];

/// The masters that follow another shape and refuse a page with nothing to follow: a test drops what they follow first, as the tester did.
const FOLLOWERS: [&str; 3] = ["timeline.expanded-timeline", "timeline.synchronized-milestone", "timeline.synchronized-interval"];

/// One master's vectors, from its M20 line and its stencil's order table.
pub(super) struct Vector {
    pub stencil: &'static str,
    pub id: &'static str,
    pub name: &'static str,
    /// The reference's universal name: the import key.
    pub reference: &'static str,
    pub hidden: bool,
    pub size_mm: Option<(f64, f64)>,
    pub line_mm: Option<f64>,
    pub points: usize,
    pub first_point: Option<(f64, f64)>,
    pub handles: usize,
    /// How many Shape Data rows, and the label of the first.
    pub data: Option<(usize, &'static str)>,
    /// How many menu items show, and the first.
    pub menu: Option<(usize, &'static str)>,
    pub locks: &'static [&'static str],
    pub layer: Option<&'static str>,
}

pub(super) fn run(s: &mut Session, id: &str, params: Value) -> Value {
    s.execute(id, &params).unwrap_or_else(|e| panic!("{id} {params}: {e}"))
}

/// A blank drawing in `units` whose clock reads `today` (`YYYY-MM-DD`, midnight UTC).
#[expect(clippy::cast_possible_truncation, reason = "a test date's whole seconds lie within jiff's years -9999 to 9999 and fit i64")]
pub(super) fn drawing_on(units: &str, today: &str) -> Session {
    let mut s = Session::new();
    let day = crate::schedule::dates::parse(today).unwrap();
    let seconds = (crate::schedule::dates::serial(day) - 25_569.0) * 86_400.0;
    s.pin_clock(Some(seconds as i64));
    run(&mut s, "file.new", json!({"units": units}));
    s
}

pub(super) fn drawing(units: &str) -> Session {
    drawing_on(units, "2026-11-28")
}

/// Drops on the page what the master `id` needs to follow, away from where the tests drop it.
pub(super) fn prepare(s: &mut Session, id: &str) {
    if FOLLOWERS.contains(&id) {
        drop_at(s, "timeline.block-timeline", (AT.0, AT.1 + 3.0));
        drop_at(s, "timeline.diamond-milestone", (AT.0 - 1.0, AT.1 + 3.0));
        drop_at(s, "timeline.block-interval", (AT.0 + 1.0, AT.1 + 3.0));
    }
}

pub(super) fn drop_at(s: &mut Session, master: &str, (x, y): (f64, f64)) -> u32 {
    let answer = run(s, "shape.drop", json!({"master": master, "page": 1, "x": x, "y": y}));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// The number shape `id` holds or inherits in `cell`.
pub(super) fn held(s: &Session, id: u32, cell: &CellAddr) -> Option<f64> {
    let doc = s.document()?;
    let at = doc.find_shape(Owner::Page(1), id)?;
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at), cell)?;
    found.value.cell?.value.as_ref()?.number()
}

pub(super) fn cell(s: &Session, id: u32, name: &str) -> f64 {
    held(s, id, &CellAddr::direct(name)).unwrap_or(f64::NAN)
}

fn menu(s: &mut Session, id: u32) -> Vec<String> {
    let items = run(s, "shape.actions", json!({"id": id, "page": 1}));
    every_item(&items).iter().map(|i| i["label"].as_str().unwrap().to_owned()).collect()
}

/// What differs between a drop of the master and its vectors, in words.
fn differences(v: &Vector) -> Vec<String> {
    let mut s = drawing("metric");
    prepare(&mut s, v.id);
    let id = drop_at(&mut s, v.id, AT);
    let mut wrong = Vec::new();
    let skip = |what: &str| DIFFERENCES.iter().any(|(m, w)| *m == v.id && *w == what);
    let mut say = |what: &str, got: Value, want: Value| {
        if !skip(what) {
            wrong.push(format!("{}: {what}: got {got}, expected {want}", v.id));
        }
    };
    if let Some((mw, mh)) = v.size_mm {
        let (gw, gh) = (cell(&s, id, "Width") * MM_PER_INCH, cell(&s, id, "Height") * MM_PER_INCH);
        if !gw.is_finite() || !gh.is_finite() || (gw - mw).abs() > 0.01 || (gh - mh).abs() > 0.01 {
            say("size mm", json!([gw, gh]), json!([mw, mh]));
        }
    }
    if let Some(mm) = v.line_mm {
        let long = (cell(&s, id, "EndX") - cell(&s, id, "BeginX")).hypot(cell(&s, id, "EndY") - cell(&s, id, "BeginY")) * MM_PER_INCH;
        if !long.is_finite() || (long - mm).abs() > 0.01 {
            say("length mm", json!(long), json!(mm));
        }
    }
    let points = crate::draw::connection_points(s.document().unwrap(), 1, id);
    if points.len() != v.points {
        say("connection points", json!(points.len()), json!(v.points));
    }
    if let (Some((fx, fy)), Some(first)) = (v.first_point, points.first()) {
        let (w, h) = (cell(&s, id, "Width"), cell(&s, id, "Height"));
        let (x0, y0) = (cell(&s, id, "PinX") - w / 2.0, cell(&s, id, "PinY") - h / 2.0);
        let got = ((first.x - x0) / w, (first.y - y0) / h);
        if (got.0 - fx).abs() > 0.0015 || (got.1 - fy).abs() > 0.0015 {
            say("first point", json!([got.0, got.1]), json!([fx, fy]));
        }
    }
    let controls = run(&mut s, "shape.controls", json!({"id": id, "page": 1}));
    let handles = controls["handles"].as_array().map_or(0, Vec::len);
    if handles != v.handles {
        say("control handles", json!(handles), json!(v.handles));
    }
    if let Some((count, first)) = v.data {
        let fields = run(&mut s, "shapedata.list", json!({"id": id, "page": 1, "hidden": true}));
        let labels: Vec<String> = fields["fields"].as_array().unwrap().iter().map(|f| f["label"].as_str().unwrap_or("").to_owned()).collect();
        if labels.len() != count || labels.first().map(String::as_str) != Some(first) {
            say("shape data", json!(labels), json!([count, first]));
        }
    }
    if let Some((count, first)) = v.menu {
        let got = menu(&mut s, id);
        if got.len() != count || got.first().map(String::as_str) != Some(first) {
            say("menu", json!(got), json!([count, first]));
        }
    }
    for lock in v.locks {
        if cell(&s, id, lock) != 1.0 {
            say("lock", json!(cell(&s, id, lock)), json!(lock));
        }
    }
    if let Some(layer) = v.layer {
        let layers = run(&mut s, "layer.list", json!({"page": 1}));
        if !layers.to_string().contains(layer) {
            say("layer", layers, json!(layer));
        }
    }
    wrong
}

#[test]
fn every_master_drops_as_its_vectors_say_on_a_metric_page() {
    let wrong: Vec<String> = VECTORS.iter().flat_map(differences).collect();
    assert!(wrong.is_empty(), "{} differences:\n{}", wrong.len(), wrong.join("\n"));
}

/// The masters a stencil lists, in order: id and name.
fn listing(s: &mut Session, stencil: &str) -> Vec<(String, String)> {
    run(s, "stencil.open", json!({"id": stencil}));
    let answer = run(s, "stencil.list", json!({}));
    let found = answer["stencils"].as_array().unwrap().iter().find(|e| e["id"] == stencil).unwrap_or_else(|| panic!("{stencil} is not listed"));
    found["masters"].as_array().unwrap().iter().map(|m| (m["id"].as_str().unwrap().to_owned(), m["name"].as_str().unwrap().to_owned())).collect()
}

#[test]
fn sv1_each_stencil_lists_its_specs_shown_masters_in_order_under_schedule_and_keeps_the_hidden_ones_droppable() {
    let mut want: BTreeMap<&str, Vec<(String, String)>> = BTreeMap::new();
    for v in VECTORS.iter().filter(|v| !v.hidden) {
        want.entry(v.stencil).or_default().push((v.id.to_owned(), v.name.to_owned()));
    }
    let mut s = drawing("metric");
    let mut wrong = Vec::new();
    for (stencil, title, count) in STENCILS {
        let listed = listing(&mut s, stencil);
        if listed.len() != count || Some(&listed) != want.get(stencil) {
            wrong.push(format!("{stencil}: {listed:?}"));
        }
        let spec = crate::stencil::builtin_stencil(stencil).unwrap();
        assert_eq!(spec.name, title);
        assert_eq!(spec.folder.id, "schedule", "{stencil}'s folder");
        assert_eq!(spec.category(), "Schedule", "{stencil}'s category");
        assert_eq!(spec.shown_masters(), count, "{stencil}: the shown masters");
    }
    for v in VECTORS.iter().filter(|v| v.hidden) {
        assert_eq!(crate::stencil::find_master(v.id).map(|m| m.id), Some(v.id), "a hidden master still drops by its id");
    }
    assert_eq!(VECTORS.len(), 94, "the four specs hold 94 masters");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn sv1_a_search_finds_each_shown_master_by_its_name_and_its_import_key_maps_to_it() {
    let mut s = drawing("metric");
    let mut wrong = Vec::new();
    for v in VECTORS.iter().filter(|v| !v.hidden) {
        let found = run(&mut s, "stencil.search", json!({"text": v.name}));
        if !found.to_string().contains(v.id) {
            wrong.push(format!("{}: a search for {:?} misses it", v.id, v.name));
        }
    }
    for v in &VECTORS {
        let by_key = crate::stencil::find_master_in(crate::stencil::builtin_stencil(v.stencil).unwrap(), v.reference).map(|m| m.id);
        if by_key != Some(v.id) {
            wrong.push(format!("{}: the import key {:?} maps to {by_key:?}", v.id, v.reference));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn sv2_a_us_drawing_drops_every_master_at_its_metric_size_until_a_us_size_is_read() {
    let mut wrong = Vec::new();
    for v in VECTORS.iter().filter(|v| v.size_mm.is_some()) {
        let mut s = drawing("us");
        prepare(&mut s, v.id);
        let id = drop_at(&mut s, v.id, AT);
        let want = v.size_mm.map(|(w, h)| (w / MM_PER_INCH, h / MM_PER_INCH)).unwrap();
        let got = (cell(&s, id, "Width"), cell(&s, id, "Height"));
        if (got.0 - want.0).abs() > 1e-6 || (got.1 - want.1).abs() > 1e-6 {
            wrong.push(format!("{}: {got:?} for {want:?}", v.id));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Every row a master declares an effect for runs once through `shape.run_action`, as one undo step or none, and leaves a drawing that saves.
#[test]
fn every_declared_menu_row_runs_once_in_one_undo_step() {
    let mut wrong = Vec::new();
    for v in VECTORS.iter().filter(|v| !v.id.ends_with("dynamic-connector")) {
        let mut s = drawing("metric");
        prepare(&mut s, if v.stencil == "timeline" { FOLLOWERS[0] } else { v.id });
        let id = match s.execute("shape.drop", &json!({"master": v.id, "page": 1, "x": AT.0, "y": AT.1})) {
            Ok(answer) => u32::try_from(answer["id"].as_u64().unwrap()).unwrap(),
            Err(e) => {
                wrong.push(format!("{}: drop: {e}", v.id));
                continue;
            }
        };
        // A part of a Gantt chart works on its chart: the menu is run on the part of that master a frame's drop built.
        // (Its last part of the master: the last task, which a task above lets link; a command builds the chart again, so the part is found again after each row.)
        let chart =
            (v.stencil == "gantt" && v.id != "gantt.gantt-chart-frame").then(|| drop_at(&mut s, "gantt.gantt-chart-frame", (AT.0, AT.1 + 4.0)));
        if let (Some(frame), "gantt.milestone") = (chart, v.id) {
            // The last task becomes a milestone: no duration, and the chart built again.
            let doc = s.document().unwrap();
            let last = crate::schedule::parts::tied(doc, 1, "GanttChart", frame)
                .into_iter()
                .rfind(|p| crate::schedule::parts::master_id(doc, 1, *p) == Some("gantt.task-bar"))
                .unwrap();
            run(&mut s, "shapedata.set", json!({"id": last, "page": 1, "row": "Duration", "value": "0d"}));
            run(&mut s, "gantt.chart", json!({"id": frame}));
        }
        // `None` once the chart holds no part of the master (Delete Task took the milestone).
        let part = |s: &Session| -> Option<u32> {
            let Some(frame) = chart else { return Some(id) };
            let doc = s.document().unwrap();
            crate::schedule::parts::tied(doc, 1, "GanttChart", frame)
                .into_iter()
                .rfind(|p| crate::schedule::parts::master_id(doc, 1, *p) == Some(v.id))
        };
        let id = part(&s).unwrap_or(id);
        let items = run(&mut s, "shape.actions", json!({"id": id, "page": 1}));
        for item in every_item(&items) {
            let (Some(row), Some(effect)) = (item["row"].as_str(), item["effect"].as_str()) else { continue };
            if item["disabled"].as_bool() == Some(true) {
                continue;
            }
            let before = s.history().map_or(0, |h| h.undo_len());
            let Some(id) = part(&s) else { break };
            match s.execute("shape.run_action", &json!({"id": id, "page": 1, "row": row})) {
                Ok(answer) => {
                    let steps = s.history().map_or(0, |h| h.undo_len()) - before;
                    let changed = answer["changed"].as_bool().unwrap_or(false);
                    if steps > 1 || (changed && steps != 1) {
                        wrong.push(format!("{} {row} ({effect}): {steps} undo steps", v.id));
                    }
                }
                Err(e) => wrong.push(format!("{} {row} ({effect}): {e}", v.id)),
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_master_of_each_stencil_saves_to_the_native_format_vsdx_and_odg_and_reopens_with_its_size() {
    let dir = std::env::temp_dir().join(format!("schedule-formats-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut wrong = Vec::new();
    for master in [
        "calendar.clock",
        "calendar.appointment",
        "gantt.title",
        "gantt.link-lines",
        "pert.pert-1",
        "pert.line-curve-connector",
        "timeline.diamond-milestone",
    ] {
        for ext in ["diacraft", "vsdx", "odg"] {
            let mut s = drawing("metric");
            let id = drop_at(&mut s, master, AT);
            let (w, h) = (cell(&s, id, "Width"), cell(&s, id, "Height"));
            let path = dir.join(format!("{}.{ext}", master.replace('.', "-")));
            if let Err(e) = s.execute("file.save_as", &json!({"path": path.to_str().unwrap()})) {
                wrong.push(format!("{master} .{ext}: save: {e}"));
                continue;
            }
            let mut t = Session::new();
            run(&mut t, "file.open", json!({"path": path.to_str().unwrap()}));
            let shapes = t.document().unwrap().page(1).unwrap().shapes.len();
            let back = t.document().unwrap().page(1).unwrap().shapes.iter().next().map(|sh| sh.id).unwrap_or(0);
            let (bw, bh) = (cell(&t, back, "Width"), cell(&t, back, "Height"));
            if shapes != 1 || (bw - w).abs() > 1e-4 || (bh - h).abs() > 1e-4 {
                wrong.push(format!("{master} .{ext}: {shapes} shapes, {bw} x {bh} for {w} x {h}"));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
