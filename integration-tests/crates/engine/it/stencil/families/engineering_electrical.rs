//! The electrical engineering stencils (`/`: More Shapes > Engineering > Electrical Engineering, fifteen current stencils and five "(Classic)"
//! second files) reached through the commands a person and a program use: `stencil.list`, `stencil.open`, `stencil.search`, `stencil.quick`, `shape.drop`, `shape.actions`,
//! `shape.run_action`, `shapedata.list`, `shape.resize` and the saves. Each spec's inventory (SV1), units (SV2) and every master's M20 vectors are checked against the numbers the
//! specs give (`engineering_electrical/vectors.rs`), never against DiaCraft's own tables.

mod vectors;

use std::collections::BTreeMap;
use std::sync::LazyLock;

use diacraft_doc::{Document, Owner};
use diacraft_engine::Session;
use diacraft_engine::draw::{connection_points, shape_frame};
use serde_json::{Value, json};

use crate::stencil::model::stencil_meta::every_item;
use vectors::{Place, VECTORS, Want};

const TABLE: &str = include_str!("engineering_electrical.tsv");

/// The stencils, their titles and the counts of their masters shown and hidden (each spec's).
static STENCILS: LazyLock<Vec<(&'static str, &'static str, usize, usize)>> = LazyLock::new(|| {
    rows("stencils", 20)
        .iter()
        .map(|row| {
            (
                leak(row.get("stencil")),
                leak(row.get("title")),
                usize::try_from(row.i64("shown")).unwrap(),
                usize::try_from(row.i64("hidden")).unwrap(),
            )
        })
        .collect()
});

/// The one hidden master: the junction the connector tool places.
const HIDDEN: &str = "ee-fundamental-items.autojunction";

// ---- SV2: the units ---------------------------------------------------------------------------------------------------------------------

/// The masters whose US size a spec records (M5, the public sample census), in inches.
static US_SIZES: LazyLock<Vec<(&'static str, f64, f64)>> =
    LazyLock::new(|| rows("us_sizes", 30).iter().map(|row| (leak(row.get("stencil")), row.f64("width"), row.f64("height"))).collect());

// ---- no standard's name -----------------------------------------------------------------------------------------------------------------

/// The names of standards no shipped word may hold, as whole words in any letter case.
const STANDARDS: [&str; 4] = ["iec", "ieee", "ansi", "iso"];

fn rows(case: &str, count: usize) -> Vec<diacraft_testkit_base::tsv::Row> {
    let rows: Vec<_> = diacraft_testkit_base::tsv::rows(TABLE).into_iter().filter(|row| row.get("case") == case).collect();
    assert_eq!(rows.len(), count, "{case}");
    rows
}

fn leak(text: &str) -> &'static str {
    Box::leak(text.to_owned().into_boxed_str())
}

fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

/// A blank drawing of `units` (`us` or `metric`), whose page is unscaled.
fn blank(units: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": units }));
    s
}

fn page(s: &Session) -> u32 {
    s.document().unwrap().pages.iter().find(|p| !p.background).unwrap().id
}

fn id_of(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap_or_else(|| panic!("{answer}"))).unwrap()
}

/// Drops master `master` of `stencil` at `(x, y)` and gives its id; a drop by program opens nothing (each spec's E7).
fn drop(s: &mut Session, stencil: &str, master: &str, x: f64, y: f64) -> u32 {
    let page = page(s);
    let answer = run(s, "shape.drop", json!({ "stencil": stencil, "master": master, "x": x, "y": y, "page": page }));
    assert!(answer.get("opens").is_none(), "{master}: a drop by program opens nothing: {answer}");
    id_of(&answer)
}

fn stencil_of(master: &str) -> &str {
    master.split('.').next().unwrap()
}

/// Opens the built-in stencil and gives its entry of `stencil.list`, with its masters.
fn opened(s: &mut Session, stencil: &str) -> Value {
    run(s, "stencil.open", json!({ "id": stencil }));
    let listed = run(s, "stencil.list", json!({}));
    listed["stencils"].as_array().unwrap().iter().find(|e| e["id"] == stencil).unwrap_or_else(|| panic!("{stencil} is open: {listed}")).clone()
}

fn ids(list: &Value) -> Vec<String> {
    list.as_array().unwrap().iter().filter_map(|e| e["id"].as_str().map(str::to_owned)).collect()
}

/// A cell of the shape `id` on `page`, worked out, in inches for a length.
fn cell(doc: &Document, page: u32, id: u32, name: &str) -> Option<f64> {
    let at = doc.find_shape(Owner::Page(page), id)?;
    let res = diacraft_doc::Resolver::new(doc);
    res.resolve(&diacraft_doc::SheetRef::Shape(at), &diacraft_doc::CellAddr::direct(name))?.value.cell?.value.as_ref()?.number()
}

/// A cell of a row of the shape `id` on `page`, worked out.
fn row_cell(doc: &Document, page: u32, id: u32, section: &str, row: diacraft_doc::RowKey, name: &str) -> Option<f64> {
    let at = doc.find_shape(Owner::Page(page), id)?;
    let res = diacraft_doc::Resolver::new(doc);
    let addr = diacraft_doc::CellAddr::in_row(section, None, row, name);
    res.resolve(&diacraft_doc::SheetRef::Shape(at), &addr)?.value.cell?.value.as_ref()?.number()
}

/// The names of the layers the shape is on.
fn layers_of(doc: &Document, page: u32, id: u32) -> Vec<String> {
    let lists = diacraft_engine::draw::layers::lists_of(doc, page, &[id]).unwrap();
    let layers = diacraft_engine::draw::layers::read_layers(doc, page).unwrap();
    lists[0].iter().filter_map(|ix| layers.iter().find(|l| l.ix == *ix).map(|l| l.name.clone())).collect()
}

/// The shape that holds a shape's words: itself, or a group's last member, to which the group sends typing.
fn holder(doc: &Document, page: u32, id: u32) -> u32 {
    let shape = doc.find_shape(Owner::Page(page), id).and_then(|at| doc.shape(&at)).unwrap();
    shape.children.iter().next_back().map_or(id, |member| member.id)
}

/// The spec's master ids in DiaCraft's order, as each spec's R4 table lists them (the vectors' master ids run in that order).
fn spec_order(stencil: &str) -> Vec<&'static str> {
    let mut out: Vec<&str> = Vec::new();
    for (_, master, _) in VECTORS.iter() {
        if stencil_of(master) == stencil && !out.contains(master) {
            out.push(master);
        }
    }
    out
}

// ---- SV1: the inventory --------------------------------------------------------------------------------------------------------------------

#[test]
fn sv1_each_stencil_lists_the_specs_masters_in_order_with_the_junction_left_out() {
    assert_eq!(STENCILS.len(), 20);
    let mut s = blank("metric");
    let listed = run(&mut s, "stencil.list", json!({}));
    for (stencil, title, shown, hidden) in STENCILS.iter().copied() {
        let entry = listed["available"].as_array().unwrap().iter().find(|e| e["id"] == stencil).unwrap_or_else(|| panic!("{stencil}: {listed}"));
        assert_eq!(entry["name"], title, "{stencil}");
        let path: Vec<&str> = entry["category_path"].as_array().unwrap().iter().filter_map(|f| f["name"].as_str()).collect();
        assert_eq!(path, ["Engineering", "Electrical Engineering"], "{stencil}: {entry}");
        assert!(!ids(&listed["stencils"]).iter().any(|id| id == stencil), "{stencil}: closed in a new session");
        let opened = opened(&mut s, stencil);
        let masters = ids(&opened["masters"]);
        let order: Vec<&str> = spec_order(stencil).into_iter().filter(|m| *m != HIDDEN).collect();
        assert_eq!(order.len(), shown, "{stencil}: the spec's vectors name every shown master");
        assert_eq!(masters, order.iter().map(|m| (*m).to_owned()).collect::<Vec<_>>(), "{stencil}: DiaCraft's order");
        assert_eq!(spec_order(stencil).len(), shown + hidden, "{stencil}");
    }
    // The junction drops by id and stands in no listing.
    let fundamental = opened(&mut s, "ee-fundamental-items");
    assert!(!ids(&fundamental["masters"]).iter().any(|m| m == HIDDEN));
    let id = drop(&mut s, "ee-fundamental-items", HIDDEN, 2.0, 2.0);
    assert!(id > 0);
}

#[test]
fn sv1_search_finds_each_master_by_its_name() {
    assert_eq!(STENCILS.len(), 20);
    let mut s = blank("metric");
    for (stencil, _, _, _) in STENCILS.iter().copied() {
        let opened = opened(&mut s, stencil);
        for m in opened["masters"].as_array().unwrap() {
            let (id, name) = (m["id"].as_str().unwrap(), m["name"].as_str().unwrap());
            let found = run(&mut s, "stencil.search", json!({ "text": name }));
            let group = found["results"].as_array().unwrap().iter().find(|g| g["id"] == stencil).unwrap_or_else(|| panic!("{name}: {found}"));
            assert!(ids(&group["masters"]).iter().any(|m| m == id), "{name}: {group}");
        }
    }
}

#[test]
fn sv1_the_quick_shapes_are_the_references_in_its_order() {
    let mut s = blank("metric");
    for (stencil, want) in [
        ("ee-fundamental-items", vec!["resistor", "capacitor", "ac-source", "dc-source", "equipotentiality", "ground", "inductor", "crystal"]),
        (
            "ee-fundamental-items-classic",
            vec!["resistor", "capacitor", "ac-source", "dc-source", "equipotentiality", "ground", "inductor", "crystal"],
        ),
        ("ee-semiconductors", vec!["bipolar", "diode", "photodiode", "mosfet-n-type"]),
        ("ee-semiconductors-classic", vec!["bipolar", "diode", "photodiode", "mosfet"]),
        ("ee-switches-relays", vec!["relay", "relay-contacts", "switch-disconnector", "fuse"]),
        ("ee-switches-relays-classic", vec!["relay", "relay-contacts", "switch-disconnector", "fuse"]),
        ("ee-transmission-paths", vec!["bus-width", "straight-bus"]),
        ("ee-transmission-paths-classic", vec!["bus-width", "straight-bus"]),
        ("ee-qualifying-symbols", vec!["3-phase-zigzag", "4-phase"]),
        ("ee-qualifying-symbols-classic", vec!["3-phase-zigzag", "4-phase"]),
        (
            "ee-ic-components",
            vec!["4x-building-block-complete", "negative-logic-dot", "mux-4", "4-bit-counter", "4-bit-d-a-converter", "4-bit-register"],
        ),
        ("ee-composite-assemblies", vec!["amplifier", "rectifier", "1-way-repeater", "2-way-repeater", "bridge-rectifier", "demodulator"]),
        ("ee-analog-digital-logic", vec!["logic-gate-2", "inverter", "flip-flop", "negative-logic-dot", "i-o-port", "signal-waveforms"]),
        ("ee-maintenance-symbols", vec!["signal-generator", "linear-element"]),
        ("ee-maps-charts", vec!["radio-station-1", "radio-station-2", "portable-station", "mobile-station"]),
        ("ee-rotating-mechanical", vec!["rotating-machine", "armature", "brush", "field"]),
        ("ee-telecom", vec!["frequency-band", "frequency-spectrum-element"]),
        ("ee-terminals-connectors", vec!["adapter", "circuit-terminal"]),
        ("ee-transformers-windings", vec!["transformer", "magnetic-core", "inductor", "choke"]),
        ("ee-vhf-uhf-shf", vec!["discontinuity", "equivalent-series", "capacitive-reactance", "inductive-reactance"]),
    ] {
        let quick = run(&mut s, "stencil.quick", json!({ "stencil": stencil }));
        let got: Vec<String> = ids(&quick["stencils"][0]["masters"]);
        let want: Vec<String> = want.iter().map(|m| format!("{stencil}.{m}")).collect();
        assert_eq!(got, want, "{stencil}: {quick}");
    }
}

/// The master a drop of `key` from `stencil` makes, by its name in the drawing.
fn dropped_name(s: &mut Session, stencil: Option<&str>, key: &str) -> String {
    let p = page(s);
    let mut params = json!({ "master": key, "x": 3.0, "y": 3.0, "page": p });
    if let Some(stencil) = stencil {
        params["stencil"] = json!(stencil);
    }
    let id = id_of(&run(s, "shape.drop", params));
    let doc = s.document().unwrap();
    let shape = doc.find_shape(Owner::Page(page(s)), id).and_then(|at| doc.shape(&at)).unwrap();
    doc.master(shape.master.unwrap()).unwrap().name.as_deref().unwrap_or_default().to_owned()
}

#[test]
fn sv1_a_drawing_that_names_the_reference_master_finds_diacrafts_and_the_renames_are_import_keys() {
    let mut s = blank("metric");
    // Spacing made regular, abbreviations written out, a dash closed up: the reference's name drops DiaCraft's master.
    for row in rows("renamed", 9) {
        let (stencil, key, name) = (row.get("stencil"), row.get("key"), row.get("name"));
        assert_eq!(dropped_name(&mut s, Some(stencil), key), name, "{key}");
    }
    // The maker's word is an import key only: a drop finds the master, a search and a listing never show the word.
    let maker = concat!("Position transmitter ", "Des", "ynn");
    assert_eq!(dropped_name(&mut s, Some("ee-composite-assemblies"), maker), "Position transmitter (DC resistive)");
    let found = run(&mut s, "stencil.search", json!({ "text": concat!("Des", "ynn") }));
    assert!(!found.to_string().contains("position-transmitter"), "{found}");
    let listing = opened(&mut s, "ee-composite-assemblies").to_string();
    assert!(!listing.to_lowercase().contains(concat!("des", "ynn")), "{listing}");
}

#[test]
fn a_classic_stencil_holds_its_own_masters_at_their_own_sizes_and_takes_its_reference_title() {
    for row in rows("classic", 5) {
        let (classic, current) = (row.get("stencil"), row.get("current"));
        let mut s = blank("metric");
        let classic_masters = ids(&opened(&mut s, classic)["masters"]);
        let current_masters = ids(&opened(&mut s, current)["masters"]);
        // A master of the classic stencil is its own: its id and identity, not the current one's.
        let first = &classic_masters[0];
        let twin = format!("{current}.{}", first.split('.').nth(1).unwrap());
        assert!(current_masters.contains(&twin), "{first}");
        let a = drop(&mut s, classic, first, 2.0, 2.0);
        let b = drop(&mut s, current, &twin, 4.0, 4.0);
        let doc = s.document().unwrap();
        let p = page(&s);
        let guid = |id: u32| {
            let shape = doc.find_shape(Owner::Page(p), id).and_then(|at| doc.shape(&at)).unwrap();
            doc.master(shape.master.unwrap()).unwrap().unique_id.clone()
        };
        assert_ne!(guid(a), guid(b), "{first}: a master of its own");
        // A name the two share, given in the classic stencil, is the classic master.
        let name = opened(&mut s, classic)["masters"][0]["name"].as_str().unwrap().to_owned();
        let p = page(&s);
        let id = id_of(&run(&mut s, "shape.drop", json!({ "stencil": classic, "master": name, "x": 5.0, "y": 5.0, "page": p })));
        let doc = s.document().unwrap();
        assert_eq!(guid_of(doc, p, id), guid_of(doc, p, a), "{name} in {classic}");
        // The reference title without the product's name opens the classic stencil.
        let title = format!("{} - 2013", opened(&mut s, current)["name"].as_str().unwrap());
        let found = run(&mut s, "stencil.open", json!({ "id": title }));
        assert!(found.to_string().contains(classic), "{title}: {found}");
    }
}

fn guid_of(doc: &Document, page: u32, id: u32) -> Option<String> {
    let shape = doc.find_shape(Owner::Page(page), id).and_then(|at| doc.shape(&at))?;
    doc.master(shape.master?)?.unique_id.as_deref().map(str::to_owned)
}

/// The metric size each vector of a master gives, in inches: its box, or a one-dimensional master's length and no height.
fn metric_size(master: &str) -> (f64, f64) {
    VECTORS
        .iter()
        .find_map(|(_, m, w)| match (m == &master, w) {
            (true, Want::Size(w, h)) => Some((*w, *h)),
            (true, Want::Long(l)) => Some((*l, 0.0)),
            _ => None,
        })
        .unwrap_or_else(|| panic!("{master}: a size vector"))
}

/// The size of a dropped shape on paper: a two-dimensional one's box, a one-dimensional one's length.
fn dropped_size(doc: &Document, p: u32, id: u32, one_d: bool) -> (f64, f64) {
    let f = shape_frame(doc, p, id).unwrap();
    if one_d {
        let (bx, by, ex, ey) = (
            cell(doc, p, id, "BeginX").unwrap(),
            cell(doc, p, id, "BeginY").unwrap(),
            cell(doc, p, id, "EndX").unwrap(),
            cell(doc, p, id, "EndY").unwrap(),
        );
        ((ex - bx).hypot(ey - by), 0.0)
    } else {
        (f.width, f.height)
    }
}

#[test]
fn sv2_a_us_drawing_drops_the_recorded_us_sizes_and_the_metric_size_elsewhere() {
    assert_eq!(STENCILS.len(), 20);
    assert_eq!(US_SIZES.len(), 30);
    for (stencil, _, _, _) in STENCILS.iter().copied() {
        for master in spec_order(stencil) {
            let us = US_SIZES.iter().find(|(m, _, _)| *m == master).map(|(_, w, h)| (*w, *h));
            let metric = metric_size(master);
            let one_d = VECTORS.iter().any(|(_, m, w)| *m == master && matches!(w, Want::Long(_)));
            for (units, want) in [("us", us.unwrap_or(metric)), ("metric", metric)] {
                let mut s = blank(units);
                let id = drop(&mut s, stencil, master, 4.0, 4.0);
                let doc = s.document().unwrap();
                let got = dropped_size(doc, page(&s), id, one_d);
                assert!((got.0 - want.0).abs() < 6e-4 && (got.1 - want.1).abs() < 6e-4, "{master} on a {units} page: {got:?}, want {want:?}");
            }
        }
    }
}

// ---- the M20 vectors --------------------------------------------------------------------------------------------------------------------

/// The way a point faces, as a unit vector.
fn unit((x, y): (f64, f64)) -> (f64, f64) {
    let l = x.hypot(y);
    if l == 0.0 { (0.0, 0.0) } else { (x / l, y / l) }
}

/// Checks the vectors of one master on a fresh metric drop, and says what is wrong.
fn check_master(master: &str, wants: &[(&str, Want)]) -> Vec<String> {
    let mut s = blank("metric");
    let id = drop(&mut s, stencil_of(master), master, 4.0, 4.0);
    let p = page(&s);
    let doc = s.document().unwrap().clone();
    let near = |a: f64, b: f64, slack: f64| (a - b).abs() <= slack;
    let mut bad = Vec::new();
    for (vector, want) in wants {
        let wrong = match *want {
            Want::Size(w, h) => {
                let f = shape_frame(&doc, p, id).unwrap();
                (!(near(f.width, w, 6e-4) && near(f.height, h, 6e-4))).then(|| format!("{:.4} × {:.4} in", f.width, f.height))
            }
            Want::Long(l) => {
                let (got, _) = dropped_size(&doc, p, id, true);
                (!near(got, l, 6e-4)).then(|| format!("{got:.4} in long"))
            }
            Want::Points(n, places, more) => check_points(&doc, p, id, n, places, more),
            Want::Data(labels) => {
                let listed = run(&mut s, "shapedata.list", json!({ "id": id, "hidden": true }));
                let got: Vec<&str> = listed["fields"].as_array().unwrap().iter().filter_map(|f| f["label"].as_str()).collect();
                (got != labels).then(|| format!("rows {got:?}"))
            }
            Want::Menu(items) => {
                let menu = run(&mut s, "shape.actions", json!({ "id": id }));
                let got: Vec<&str> = menu["items"].as_array().unwrap().iter().filter_map(|i| i["label"].as_str()).collect();
                (got.iter().take(items.len()).copied().collect::<Vec<_>>() != items).then(|| format!("items {got:?}"))
            }
            Want::Text(pt, across, upright) => {
                let h = holder(&doc, p, id);
                let size = row_cell(&doc, p, h, "Character", diacraft_doc::RowKey::Ix(0), "Size").map(|inches| inches * 72.0);
                let align = row_cell(&doc, p, h, "Paragraph", diacraft_doc::RowKey::Ix(0), "HorzAlign");
                let vertical = cell(&doc, p, h, "VerticalAlign");
                (!(size.is_some_and(|z| near(z, pt, 1e-6)) && align == Some(f64::from(across)) && vertical == Some(f64::from(upright))))
                    .then(|| format!("{size:?} pt, across {align:?}, up and down {vertical:?}"))
            }
            Want::Proportions => {
                let before = shape_frame(&doc, p, id).unwrap();
                let ratio = if before.height == 0.0 { None } else { Some(before.width / before.height) };
                let locked = cell(&doc, p, id, "LockAspect") == Some(1.0);
                (!locked || ratio.is_none()).then(|| format!("LockAspect {:?}", cell(&doc, p, id, "LockAspect")))
            }
            Want::Layer(layer) => {
                let got = layers_of(&doc, p, id);
                (!got.iter().any(|l| l == layer)).then(|| format!("layers {got:?}"))
            }
        };
        if let Some(wrong) = wrong {
            bad.push(format!("{vector} ({master}): {wrong}"));
        }
    }
    bad
}

/// The count and places of a master's connection points, with the way each faces, checked against one vector: what is wrong, if anything.
fn check_points(doc: &Document, p: u32, id: u32, n: usize, places: &[Place], more: bool) -> Option<String> {
    let near = |a: f64, b: f64, slack: f64| (a - b).abs() <= slack;
    let points = connection_points(doc, p, id);
    // The spec's places are fractions of the shape's own width and height, so they are read in its own frame: a turned drop turns its points on the page.
    let (w, h) = (cell(doc, p, id, "Width").unwrap_or(0.0), cell(doc, p, id, "Height").unwrap_or(0.0));
    let share = |k: usize| {
        let row = || diacraft_doc::RowKey::Ix(u32::try_from(k).unwrap());
        let x = row_cell(doc, p, id, "Connection", row(), "X").unwrap_or(f64::NAN);
        let y = row_cell(doc, p, id, "Connection", row(), "Y").unwrap_or(f64::NAN);
        (if w == 0.0 { 0.0 } else { x / w }, if h == 0.0 { 0.0 } else { y / h })
    };
    if points.len() != n {
        Some(format!("{} points", points.len()))
    } else if !more && places.len() != n && !places.is_empty() {
        Some(format!("the vector lists {} places", places.len()))
    } else {
        let mut wrong = None;
        for (k, ((x, y), facing)) in places.iter().enumerate() {
            let rows = diacraft_doc::RowKey::Ix(u32::try_from(k).unwrap());
            let got = share(k);
            if !(near(got.0, *x, 2e-3) && near(got.1, *y, 2e-3)) {
                wrong = Some(format!("point {}: ({:.4}, {:.4}), want ({x}, {y})", k + 1, got.0, got.1));
                break;
            }
            if let Some(dir) = facing {
                let dx = row_cell(doc, p, id, "Connection", rows.clone(), "DirX").unwrap_or(0.0);
                let dy = row_cell(doc, p, id, "Connection", rows, "DirY").unwrap_or(0.0);
                let (gx, gy) = unit((dx, dy));
                let (wx, wy) = unit(*dir);
                if !(near(gx, wx, 1e-3) && near(gy, wy, 1e-3)) {
                    wrong = Some(format!("point {}: facing ({gx:.4}, {gy:.4}), want ({wx:.4}, {wy:.4})", k + 1));
                    break;
                }
            }
        }
        wrong
    }
}

/// Runs every vector of the stencils `which` and gathers what is wrong.
fn vectors_of(which: &[&str]) {
    let mut by_master: BTreeMap<&str, Vec<(&str, Want)>> = BTreeMap::new();
    for (v, m, w) in VECTORS.iter() {
        if which.contains(&stencil_of(m)) {
            by_master.entry(m).or_default().push((v, *w));
        }
    }
    let bad: Vec<String> = by_master.iter().flat_map(|(m, wants)| check_master(m, wants)).collect();
    assert!(bad.is_empty(), "{} vectors fail:\n{}", bad.len(), bad.iter().take(80).cloned().collect::<Vec<_>>().join("\n"));
}

#[test]
fn m20_fundamental_items() {
    vectors_of(&["ee-fundamental-items", "ee-fundamental-items-classic"]);
}

#[test]
fn m20_semiconductors() {
    vectors_of(&["ee-semiconductors", "ee-semiconductors-classic"]);
}

#[test]
fn m20_switches_and_relays() {
    vectors_of(&["ee-switches-relays", "ee-switches-relays-classic"]);
}

#[test]
fn m20_transmission_paths() {
    vectors_of(&["ee-transmission-paths", "ee-transmission-paths-classic"]);
}

#[test]
fn m20_qualifying_symbols() {
    vectors_of(&["ee-qualifying-symbols", "ee-qualifying-symbols-classic"]);
}

#[test]
fn m20_circuits_and_logic() {
    vectors_of(&["ee-ic-components", "ee-composite-assemblies", "ee-analog-digital-logic"]);
}

#[test]
fn m20_the_other_stencils() {
    vectors_of(&[
        "ee-maintenance-symbols",
        "ee-maps-charts",
        "ee-rotating-mechanical",
        "ee-telecom",
        "ee-terminals-connectors",
        "ee-transformers-windings",
        "ee-vhf-uhf-shf",
    ]);
}

#[test]
fn every_master_of_the_twenty_specs_has_vectors() {
    let mut by_master: BTreeMap<&str, usize> = BTreeMap::new();
    for (_, master, _) in VECTORS.iter() {
        *by_master.entry(master).or_default() += 1;
    }
    assert_eq!(by_master.len(), 630);
}

fn names_a_standard(text: &str) -> Option<&'static str> {
    let words: Vec<String> = text.split(|c: char| !c.is_ascii_alphanumeric()).map(str::to_ascii_lowercase).collect();
    STANDARDS.iter().find(|s| words.iter().any(|w| w == *s)).copied()
}

#[test]
fn no_listing_tooltip_or_search_answer_of_the_family_names_a_standard_or_claims_conformance() {
    let mut s = blank("metric");
    let listed = run(&mut s, "stencil.list", json!({}));
    assert_eq!(STENCILS.len(), 20);
    for (stencil, _, _, _) in STENCILS.iter().copied() {
        let entry = listed["available"].as_array().unwrap().iter().find(|e| e["id"] == stencil).unwrap();
        assert_eq!(names_a_standard(&entry.to_string()), None, "{stencil}: {entry}");
        let opened = opened(&mut s, stencil);
        let text = opened.to_string();
        assert_eq!(names_a_standard(&text), None, "{stencil}: the listing");
        for claim in ["compliant", "certified", "conforms", "official"] {
            assert!(!text.to_lowercase().contains(claim), "{stencil}: {claim}");
        }
        for m in opened["masters"].as_array().unwrap() {
            let name = m["name"].as_str().unwrap();
            let found = run(&mut s, "stencil.search", json!({ "text": name }));
            assert_eq!(names_a_standard(&found.to_string()), None, "{name}: the search answer");
        }
    }
    for word in STANDARDS {
        let found = run(&mut s, "stencil.search", json!({ "text": word }));
        assert!(!found.to_string().contains("\"ee-"), "{word}: {found}");
    }
}

// ---- edits, undo and saves --------------------------------------------------------------------------------------------------------------

fn steps_of(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

#[test]
fn a_drop_is_one_undo_step_and_a_menu_item_with_no_known_effect_changes_nothing() {
    assert_eq!(STENCILS.len(), 20);
    for (stencil, _, _, _) in STENCILS.iter().copied() {
        for master in spec_order(stencil) {
            let mut s = blank("metric");
            let before = steps_of(&s);
            let id = drop(&mut s, stencil, master, 4.0, 4.0);
            assert_eq!(steps_of(&s), before + 1, "{master}: one undo step");
            let menu = run(&mut s, "shape.actions", json!({ "id": id }));
            let own: Vec<String> = every_item(&menu).iter().filter_map(|i| i["row"].as_str().map(str::to_owned)).collect();
            for row in own.iter().filter(|r| r.starts_with("Row_")) {
                let doc = s.document().unwrap().clone();
                let steps = steps_of(&s);
                if s.execute("shape.run_action", &json!({ "id": id, "row": row })).is_err() {
                    assert_eq!(s.document().unwrap(), &doc, "{master} {row}: a refused item changes nothing");
                    assert_eq!(steps_of(&s), steps, "{master} {row}: and records no step");
                }
            }
            run(&mut s, "edit.undo", json!({}));
            let doc = s.document().unwrap();
            assert!(doc.find_shape(Owner::Page(page(&s)), id).is_none(), "{master}: undone");
        }
    }
}

#[test]
fn the_first_master_and_a_group_of_each_stencil_save_and_reopen_as_diacraft_vsdx_and_odg() {
    let dir = std::env::temp_dir().join(format!("b13-saves-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    assert_eq!(STENCILS.len(), 20);
    for (stencil, _, _, _) in STENCILS.iter().copied() {
        let order = spec_order(stencil);
        for master in [order[0], order[order.len() / 2], order[order.len() - 1]] {
            for ext in ["diacraft", "vsdx", "odg"] {
                let mut s = blank("metric");
                let id = drop(&mut s, stencil, master, 4.0, 4.0);
                let path = dir.join(format!("x.{ext}"));
                let _ = std::fs::remove_file(&path);
                run(&mut s, "file.save_as", json!({ "path": path }));
                let mut back = Session::isolated();
                run(&mut back, "file.open", json!({ "path": path }));
                let (made, read) = (s.document().unwrap(), back.document().unwrap());
                let (p, q) = (page(&s), page(&back));
                let what = format!("{master} as {ext}");
                let a = connection_points(made, p, id);
                let b = connection_points(read, q, id);
                assert_eq!(a.len(), b.len(), "{what}: points");
                if ext != "odg" {
                    for (x, y) in a.iter().zip(&b) {
                        assert!((x.x - y.x).abs() < 1e-6 && (x.y - y.y).abs() < 1e-6, "{what}: {x:?} {y:?}");
                    }
                    assert_eq!(guid_of(made, p, id), guid_of(read, q, id), "{what}: the master's GUID");
                }
            }
        }
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

// ---- the templates that open these stencils --------------------------------------------------------------------------------------------

#[test]
fn the_electrical_templates_are_listed_and_open_their_stencils() {
    let mut s = blank("metric");
    let listed = run(&mut s, "template.list", json!({}));
    let mut seen = 0;
    for t in listed["templates"].as_array().unwrap() {
        let id = t["id"].as_str().unwrap();
        let mut n = Session::isolated();
        run(&mut n, "file.new", json!({ "template": id }));
        let open = ids(&run(&mut n, "stencil.list", json!({}))["stencils"]);
        if open.iter().any(|o| o.starts_with("ee-")) {
            seen += 1;
            for o in open.iter().filter(|o| o.starts_with("ee-")) {
                assert!(STENCILS.iter().any(|(st, _, _, _)| st == o), "{id} opens {o}");
            }
        }
    }
    assert!(seen > 0, "a template opens the electrical stencils");
}

// ---- the text block's least size -------------------------------------------------------------------------------------------------------

/// A part's text block is at least half an inch wide however narrow the part is made, not only as it drops.
#[test]
fn a_halved_part_keeps_its_text_block_half_an_inch_wide() {
    let mut s = blank("us");
    let id = drop(&mut s, "ee-fundamental-items", "ee-fundamental-items.resistor", 4.0, 4.0);
    let page = page(&s);
    // A resistor is a group; its words are the last member's.
    let words = |s: &Session| {
        let doc = s.document().unwrap();
        let at = doc.find_shape(Owner::Page(page), id).unwrap();
        let last = u32::try_from(doc.shape(&at).unwrap().children.len() - 1).unwrap();
        let res = diacraft_doc::Resolver::new(doc);
        let read = |name: &str| {
            let found = res.resolve(&diacraft_doc::SheetRef::Shape(at.child(last)), &diacraft_doc::CellAddr::direct(name)).unwrap();
            found.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap()
        };
        (read("TxtWidth"), read("TxtHeight"))
    };
    let (width, height) = words(&s);
    assert!(width >= 0.5 - 1e-9, "as it drops: {width}");
    let frame = shape_frame(s.document().unwrap(), page, id).unwrap();
    let part = frame.width;
    let to = json!({ "id": id, "x": frame.pin_x - frame.width / 4.0, "y": frame.pin_y - frame.height / 4.0, "width": part / 2.0, "height": frame.height / 2.0 });
    run(&mut s, "shape.resize", to);
    assert!((cell(s.document().unwrap(), page, id, "Width").unwrap() - part / 2.0).abs() < 1e-9, "the part is halved");
    let (narrow, low) = words(&s);
    assert!(narrow >= 0.5 - 1e-9, "halved: the text block is {narrow} wide, was {width}");
    // The resistor keeps its aspect (LockAspect), so its height is halved with it: the block stays tall enough for a line too.
    assert!(low >= height - 1e-9, "halved: the text block is {low} tall, was {height}");
}

/// The longer side of the box round the ink of page `p`, in inches, in the square inch round `at`.
fn ink_length(doc: &Document, p: u32, at: (f64, f64)) -> f64 {
    const SIDE: u32 = 400;
    let k = f64::from(SIDE);
    let to_px = kurbo::Affine::new([k, 0.0, 0.0, -k, (0.5 - at.0) * k, (0.5 + at.1) * k]);
    let frame = diacraft_render::Renderer::new().render(doc, p, &diacraft_render::View { to_px, width: SIDE, height: SIDE });
    let places = (0..SIDE).flat_map(|y| (0..SIDE).map(move |x| (x, y)));
    let inked: Vec<(u32, u32)> =
        places.zip(frame.rgba_premul.as_chunks::<4>().0).filter(|(_, pixel)| pixel[..3].iter().any(|c| *c < 200)).map(|(place, _)| place).collect();
    let side = |of: fn(&(u32, u32)) -> u32| {
        let least = inked.iter().map(of).min()?;
        inked.iter().map(of).max().map(|most| f64::from(most - least + 1) / k)
    };
    side(|place| place.0).unwrap_or(0.0).max(side(|place| place.1).unwrap_or(0.0))
}

/// A classic master draws its figure across its box, whatever connection points it has: some have two at one end, or fewer than their current namesake.
/// The crystal, the step function and the capacitor are dropped turned by 90 degrees.
#[test]
fn a_classic_master_with_points_of_its_own_draws_its_figure_across_its_box() {
    let masters = [
        ("resistor", 0.1969),
        ("inductor", 0.3937),
        ("crystal", 0.0787),
        ("delay-element", 0.1969),
        ("step-function", 0.1969),
        ("oscillator", 0.2362),
        // Its two points are its two ends, as its namesake's are.
        ("capacitor", 0.3937),
    ];
    let narrow: Vec<String> = masters
        .iter()
        .filter_map(|(name, width)| {
            let mut s = blank("metric");
            let master = format!("ee-fundamental-items-classic.{name}");
            drop(&mut s, "ee-fundamental-items-classic", &master, 4.0, 6.0);
            let ink = ink_length(s.document().unwrap(), page(&s), (4.0, 6.0));
            (ink < 0.5 * width).then(|| format!("{name}: {ink:.4} in of ink in a box {width} in wide"))
        })
        .collect();
    assert!(narrow.is_empty(), "{narrow:#?}");
}
