//! The Building Plan stencils against their specifications, through the commands a person's program runs: SV1 (each stencil's masters, in order, by id and name), SV2
//! (the units), every master's M20 vectors ([`vectors`], read from the vectors' sentences alone), the older files'
//! stencils and the five report masters.

mod vectors;

use std::collections::BTreeMap;
use std::sync::LazyLock;

use diacraft_doc::{CellAddr, Owner, Resolver, RowKey, SheetRef};
use serde_json::{Value, json};
use vectors::{US_SIZES, VECTORS, Vector};

use crate::Session;
use crate::stencil::flowchart::b01_tests::{layers, menu, number, run};

use crate::stencil::{Units, find_master};

const TABLE: &str = include_str!("tests.tsv");

/// The sixteen current stencils and their titles (each spec's R8).
static STENCILS: LazyLock<Vec<(&'static str, &'static str)>> =
    LazyLock::new(|| rows("stencils", 16).iter().map(|row| (leak(row.get("stencil")), leak(row.get("title")))).collect());

/// The older files (each spec's older-file row): the current stencil, its count of masters, and one namesake and one master of its own.
static CLASSICS: LazyLock<Vec<(&'static str, usize, &'static str, &'static str)>> = LazyLock::new(|| {
    rows("classics", 9)
        .iter()
        .map(|row| (leak(row.get("current")), usize::try_from(row.i64("count")).unwrap(), leak(row.get("namesake")), leak(row.get("own"))))
        .collect()
});

/// What DiaCraft does not do as a vector says, each by name: the master and the thing that differs, with the reason. A gap that closes fails the test until it is taken off.
static GAPS: LazyLock<Vec<(&'static str, &'static str)>> =
    LazyLock::new(|| rows("gaps", 18).iter().map(|row| (leak(row.get("master")), leak(row.get("what")))).collect());

/// The eleven asset rows, in order, after the three hidden class rows: Belongs to is hidden.
static ASSET_ROWS: LazyLock<Vec<(&'static str, bool)>> =
    LazyLock::new(|| rows("asset_rows", 11).iter().map(|row| (leak(row.get("master")), row.bool("hidden"))).collect());

/// The masters of the US file only that the scale table measures: hidden, dropped by id.
const US_ONLY: [&str; 4] = [
    "electrical-telecom.track-light",
    "electrical-telecom.troffer-fluores",
    "electrical-telecom.surface-fluores",
    "electrical-telecom.surface-ceiling-light",
];

fn rows(case: &str, count: usize) -> Vec<diacraft_testkit_base::tsv::Row> {
    let rows: Vec<_> = diacraft_testkit_base::tsv::rows(TABLE).into_iter().filter(|row| row.get("case") == case).collect();
    assert_eq!(rows.len(), count, "{case}");
    rows
}

fn leak(text: &str) -> &'static str {
    Box::leak(text.to_owned().into_boxed_str())
}

/// A new drawing of `units` (`us` or `metric`) with `stencil` open.
fn drawing(units: &str, stencil: &str) -> Session {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({"units": units}));
    run(&mut s, "stencil.open", json!({"id": stencil}));
    s
}

/// Sets page 1's drawing scale to 1 : `denominator`, in the page's own units.
fn scale(s: &mut Session, denominator: f64) {
    run(s, "page.scale", json!({"page": 1, "paper": 1.0, "drawing": denominator}));
}

fn drop_on(s: &mut Session, stencil: &str, master: &str) -> Value {
    run(s, "shape.drop", json!({"master": master, "stencil": stencil, "page": 1, "x": 4.0, "y": 4.0}))
}

fn drop(s: &mut Session, stencil: &str, master: &str) -> u32 {
    let answer = drop_on(s, stencil, master);
    u32::try_from(answer["id"].as_u64().unwrap_or_else(|| panic!("{master}: {answer}"))).unwrap()
}

/// The listing of a stencil: its masters' ids, in order, as `stencil.list` gives them.
fn listing(s: &mut Session, stencil: &str) -> (Value, Vec<String>) {
    let answer = run(s, "stencil.list", json!({}));
    let found =
        answer["stencils"].as_array().unwrap().iter().find(|e| e["id"] == stencil).cloned().unwrap_or_else(|| panic!("{stencil} is not listed"));
    let ids = found["masters"].as_array().unwrap().iter().map(|m| m["id"].as_str().unwrap().to_owned()).collect();
    (found, ids)
}

/// A cell of a shape on page 1 as a number, if it holds one.
fn held(s: &Session, id: u32, cell: &CellAddr) -> Option<f64> {
    let doc = s.document()?;
    let at = doc.find_shape(Owner::Page(1), id)?;
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at), cell)?;
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number)
}

fn number_of(doc: &diacraft_doc::Document, id: u32, cell: &str) -> f64 {
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    Resolver::new(doc)
        .resolve(&SheetRef::Shape(at), &CellAddr::direct(cell))
        .and_then(|found| found.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number))
        .unwrap_or(0.0)
}

/// Connection points as shares of the width and height from the box's lower left corner (a line's from its begin), to a thousandth.
fn shares(s: &mut Session, id: u32) -> Vec<(f64, f64)> {
    let (w, h) = (number(s, id, "Width"), number(s, id, "Height"));
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let reader = crate::draw::Reader::new(doc);
    let pose = reader.pose(&SheetRef::Shape(at));
    let round = |v: f64| (v * 1000.0).round() / 1000.0;
    crate::draw::connection_points(doc, 1, id)
        .iter()
        .map(|p| {
            let (x, y) = pose.down_vector((p.x - pose.pin.0, p.y - pose.pin.1));
            let (lx, ly) = (x + number_of(doc, id, "LocPinX"), y + number_of(doc, id, "LocPinY"));
            (round(lx / w), if h.abs() > 1e-9 { round(ly / h) } else { round(ly) })
        })
        .collect()
}

/// The shown Shape Data labels of a shape, in order.
fn shown_data(s: &mut Session, id: u32) -> Vec<String> {
    let fields = run(s, "shapedata.list", json!({"id": id, "page": 1, "hidden": true}));
    fields["fields"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|f| !f["invisible"].as_bool().unwrap_or(false))
        .map(|f| f["label"].as_str().unwrap().trim().to_owned())
        .collect()
}

/// A menu label as the specs write it: they drop the ampersand of an item's label ("Precision  Units...").
fn plain_label(label: &str) -> String {
    label.replace('&', "").split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn the_sixteen_stencils_and_the_nine_older_files_are_closed_in_a_new_drawing_and_stand_in_building_plan() {
    assert_eq!(STENCILS.len(), 16);
    assert_eq!(CLASSICS.len(), 9);
    let mut s = Session::new();
    run(&mut s, "file.new", json!({"units": "metric"}));
    let answer = run(&mut s, "stencil.list", json!({}));
    let available = answer["available"].as_array().unwrap();
    let titles = STENCILS.iter().map(|(id, title)| ((*id).to_owned(), (*title).to_owned()));
    let classic = CLASSICS.iter().map(|(id, ..)| {
        let title = STENCILS.iter().find(|(s, _)| s == id).unwrap().1;
        (format!("{id}-classic"), format!("{title} (Classic)"))
    });
    for (id, title) in titles.chain(classic) {
        assert!(!answer["stencils"].as_array().unwrap().iter().any(|e| e["id"] == id), "{id}: closed in a new drawing");
        let found = available.iter().find(|e| e["id"] == id).unwrap_or_else(|| panic!("{id} is not available"));
        assert_eq!(found["name"], title, "{id}");
        let path = found["category_path"].to_string();
        assert!(path.contains("Maps and Floor Plans") && path.contains("Building Plan"), "{id}: {path}");
    }
}

#[test]
fn sv1_each_stencil_lists_its_specs_masters_in_order_and_each_drops_by_its_name() {
    let mut want: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for v in &VECTORS {
        want.entry(v.stencil).or_default().push(v.id);
    }
    let mut wrong = Vec::new();
    for (stencil, ids) in &want {
        let mut s = drawing("metric", stencil);
        let (_, listed) = listing(&mut s, stencil);
        if listed != *ids {
            wrong.push(format!("{stencil}: listed {listed:?}, the spec's order {ids:?}"));
        }
        for id in ids {
            let name = find_master(id).map(|m| m.name).unwrap_or_else(|| panic!("{id} is a master"));
            let vector = VECTORS.iter().find(|v| v.id == *id).unwrap_or_else(|| panic!("{id} is a vector"));
            match s.execute("shape.drop", &json!({"master": name, "stencil": stencil, "page": 1, "x": 3.0, "y": 3.0})) {
                // A report master runs its report and places no master.
                Ok(answer) if vector.report => {
                    if !answer["master"].is_null() || !answer["report"].is_string() {
                        wrong.push(format!("{stencil}: the report {name:?} answered {answer}"));
                    }
                }
                Ok(answer) => {
                    if answer["master"].is_null() {
                        wrong.push(format!("{stencil}: the name {name:?} placed no master: {answer}"));
                        continue;
                    }
                    let Some(dropped) = answer["id"].as_u64() else {
                        wrong.push(format!("{stencil}: the name {name:?} placed no shape: {answer}"));
                        continue;
                    };
                    let dropped = u32::try_from(dropped).unwrap();
                    let doc = s.document().unwrap();
                    let at = doc.find_shape(Owner::Page(1), dropped).unwrap();
                    let master =
                        doc.shape(&at).and_then(|shape| shape.master).and_then(|m| doc.master(m)).and_then(|m| m.name.as_deref().map(str::to_owned));
                    if master.as_deref() != Some(name) {
                        wrong.push(format!("{stencil}: the name {name:?} dropped {master:?}"));
                    }
                }
                Err(why) => wrong.push(format!("{stencil}: {name:?} not dropped: {why}")),
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn sv1_a_search_finds_each_master_by_its_name() {
    let mut s = drawing("metric", "walls-shell-structure");
    let mut missed = Vec::new();
    for v in &VECTORS {
        let name = find_master(v.id).unwrap().name;
        let found = run(&mut s, "stencil.search", json!({"text": name}));
        if !found.to_string().contains(&format!("\"{}\"", v.id)) {
            missed.push(format!("{} by {name:?}", v.id));
        }
    }
    assert!(missed.is_empty(), "not found: {missed:?}");
}

#[test]
fn sv1_the_us_file_masters_are_hidden_and_drop_by_their_ids() {
    let mut s = drawing("us", "electrical-telecom");
    let (_, listed) = listing(&mut s, "electrical-telecom");
    for id in US_ONLY {
        assert!(!listed.iter().any(|l| l == id), "{id} is hidden");
        let dropped = drop(&mut s, "electrical-telecom", id);
        assert!(dropped > 0, "{id}");
    }
}

#[test]
fn sv2_a_us_drawing_drops_the_masters_with_a_us_size_at_it_and_the_others_at_the_metric_size() {
    let mut wrong = Vec::new();
    for v in &VECTORS {
        let spec = find_master(v.id).unwrap();
        if spec.report().is_some() {
            continue;
        }
        let mut s = drawing("us", v.stencil);
        // On a page at the master's own scale a drop keeps its size in drawing units.
        scale(&mut s, spec.master_scale(Units::Us).denominator());
        let id = drop(&mut s, v.stencil, v.id);
        let got = (number(&mut s, id, "Width"), number(&mut s, id, "Height"));
        let want = US_SIZES.iter().find(|(m, _)| *m == v.id).map_or_else(|| spec.size_in(Units::Metric), |(_, size)| *size);
        let length = if spec.is_fixed_1d() {
            (number(&mut s, id, "EndX") - number(&mut s, id, "BeginX")).hypot(number(&mut s, id, "EndY") - number(&mut s, id, "BeginY"))
        } else {
            got.0
        };
        if (length - want.0).abs() > 1e-6 * want.0.max(1.0) || (!spec.is_fixed_1d() && (got.1 - want.1).abs() > 1e-6 * want.1.max(1.0)) {
            wrong.push(format!("{}: {got:?} in, expected {want:?}", v.id));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// What differs between a drop and its vectors, in words.
fn differences(v: &Vector) -> Vec<String> {
    let mut wrong = Vec::new();
    let mut say = |what: &str, got: Value, want: Value| wrong.push(format!("{} {what}: {got} expected {want} ({})", v.id, v.key));
    let mut s = drawing("metric", v.stencil);
    let answer = match s.execute("shape.drop", &json!({"master": v.id, "stencil": v.stencil, "page": 1, "x": 4.0, "y": 4.0})) {
        Ok(answer) => answer,
        Err(why) => return vec![format!("{} drop: {why}", v.id)],
    };
    if v.report {
        if !answer["master"].is_null() {
            say("report", answer.clone(), json!("no master placed"));
        }
        return wrong;
    }
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    if let Some((w, h)) = v.size_mm {
        let got = (number(&mut s, id, "Width") * 25.4, number(&mut s, id, "Height") * 25.4);
        if (got.0 - w).abs() > 0.01 * w.max(1.0) || (got.1 - h).abs() > 0.01 * h.max(1.0) {
            say("size mm", json!(got), json!((w, h)));
        }
    }
    if let Some(length) = v.line_mm {
        let (dx, dy) = (number(&mut s, id, "EndX") - number(&mut s, id, "BeginX"), number(&mut s, id, "EndY") - number(&mut s, id, "BeginY"));
        let got = dx.hypot(dy) * 25.4;
        if (got - length).abs() > 0.01 * length {
            say("length mm", json!(got), json!(length));
        }
    }
    if let Some(count) = v.points {
        let got = shares(&mut s, id);
        let first_ok = v.first_point.is_none_or(|(x, y)| got.first().is_some_and(|p| (p.0 - x).abs() <= 0.0015 && (p.1 - y).abs() <= 0.0015));
        if got.len() != count || !first_ok {
            say("connection points", json!(got), json!((count, v.first_point)));
        }
    }
    if let Some((labels, more)) = v.data {
        let got = shown_data(&mut s, id);
        let fits = if more {
            got.len() >= labels.len() && got.iter().zip(labels).all(|(g, w)| g.eq_ignore_ascii_case(w))
        } else {
            got.len() == labels.len() && got.iter().zip(labels).all(|(g, w)| g.eq_ignore_ascii_case(w))
        };
        if !fits {
            say("shape data", json!(got), json!(labels));
        }
    }
    if let Some(items) = v.menu {
        let got: Vec<String> = menu(&mut s, id).iter().map(|l| plain_label(l)).collect();
        let want: Vec<String> = items.iter().map(|l| plain_label(l)).collect();
        if got != want {
            say("menu", json!(got), json!(want));
        }
    }
    if let Some(names) = v.layers {
        let mut want: Vec<&str> = names.to_vec();
        want.sort_unstable();
        let got = layers(&mut s, id);
        if got != want {
            say("layers", json!(got), json!(want));
        }
    }
    if let Some((denominator, drawing_mm, paper_mm)) = v.scaled {
        let mut s = drawing("metric", v.stencil);
        run(&mut s, "page.scale", json!({"page": 1, "paper": 1.0, "paper_unit": "mm", "drawing": denominator, "drawing_unit": "mm"}));
        let id = drop(&mut s, v.stencil, v.id);
        let got = (number(&mut s, id, "Width") * 25.4, number(&mut s, id, "Height") * 25.4);
        // The specs round the paper sizes to a hundredth of a millimetre and the drawing sizes to four figures: each is held to its own rounding.
        let paper = |a: f64, b: f64| (a / denominator - b).abs() <= 0.006;
        let drawing = |a: f64, b: f64| (a - b).abs() <= (0.006 * denominator).max(0.001 * b.abs());
        if !(paper(got.0, paper_mm.0) && paper(got.1, paper_mm.1) && drawing(got.0, drawing_mm.0) && drawing(got.1, drawing_mm.1)) {
            say("size at the scale", json!(got), json!((denominator, drawing_mm, paper_mm)));
        }
    }
    wrong
}

#[test]
fn each_master_drops_as_its_m20_vectors_say() {
    assert_eq!(GAPS.len(), 18);
    let mut wrong = Vec::new();
    let mut tested: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    let mut named = Vec::new();
    for v in &VECTORS {
        let (gaps, found): (Vec<String>, Vec<String>) =
            differences(v).into_iter().partition(|line| GAPS.iter().any(|(id, what)| line.starts_with(&format!("{id} {what}:"))));
        let count = tested.entry(v.stencil).or_default();
        count.0 += 1;
        count.1 += usize::from(found.is_empty() && gaps.is_empty());
        named.extend(gaps);
        wrong.extend(found);
    }
    println!("vectors per stencil (masters, masters that agree): {tested:?}");
    for (id, what) in GAPS.iter() {
        assert!(named.iter().any(|line| line.starts_with(&format!("{id} {what}:"))), "{id}: its {what} now agree; take the gap off the list");
    }
    assert!(wrong.is_empty(), "{} differences\n{}", wrong.len(), wrong.join("\n"));
}

/// The number of undo steps a session holds.
fn undo_steps(s: &mut Session) -> usize {
    s.history().map_or(0, crate::history::History::undo_len)
}

#[test]
fn each_menu_row_with_an_effect_runs_through_shape_run_action_in_one_undo_step() {
    let mut wrong = Vec::new();
    let mut ran = 0usize;
    for spec in crate::stencil::all_masters().filter(|m| super::fixtures::owns(m.id)) {
        let Some(catalog) = spec.catalog() else { continue };
        let stencil = spec.id.split('.').next().unwrap();
        for row in catalog.actions.iter().filter(|a| a.does.is_some()) {
            let mut s = drawing("metric", stencil);
            let id = drop(&mut s, stencil, spec.id);
            let before = undo_steps(&mut s);
            match s.execute("shape.run_action", &json!({"id": id, "page": 1, "row": row.row})) {
                Ok(answer) => {
                    ran += 1;
                    let still = answer.get("opens").is_some() || answer["changed"] == false;
                    let after = undo_steps(&mut s);
                    if after != before + usize::from(!still) {
                        wrong.push(format!("{} {}: {} undo steps ({answer})", spec.id, row.row, after - before));
                    }
                }
                Err(why) => wrong.push(format!("{} {}: {why}", spec.id, row.row)),
            }
        }
    }
    assert!(ran > 0, "no menu row ran");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn maps_common_v1_a_furniture_master_holds_the_class_rows_then_the_asset_rows_all_empty_on_drop() {
    let mut s = drawing("metric", "furniture");
    let id = drop(&mut s, "furniture", "furniture.chair");
    let fields = run(&mut s, "shapedata.list", json!({"id": id, "page": 1, "hidden": true}));
    let got: Vec<(String, bool, String)> = fields["fields"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| (f["label"].as_str().unwrap().to_owned(), f["invisible"].as_bool().unwrap_or(false), f["value"].to_string()))
        .collect();
    assert_eq!(ASSET_ROWS.len(), 11);
    let class_rows = rows("classes", 3);
    let classes: Vec<(&str, bool)> = class_rows.iter().map(|row| (row.get("master"), row.bool("hidden"))).collect();
    assert_eq!(got.iter().take(3).map(|(l, h, _)| (l.as_str(), *h)).collect::<Vec<_>>(), classes);
    let asset: Vec<(&str, bool)> = got.iter().skip(3).take(11).map(|(l, h, _)| (l.as_str(), *h)).collect();
    assert_eq!(asset, ASSET_ROWS.iter().copied().collect::<Vec<_>>());
    for (label, _, value) in got.iter().skip(3).take(10) {
        assert!(matches!(value.as_str(), "\"\"" | "null" | "0" | "\"0\""), "{label}: {value}");
    }
}

#[test]
fn maps_common_v2_the_door_joins_the_layers_building_envelope_and_door_on_a_page_with_none() {
    let mut s = drawing("metric", "walls-shell-structure");
    let id = drop(&mut s, "walls-shell-structure", "walls-shell-structure.door");
    assert_eq!(layers(&mut s, id), ["Building Envelope", "Door"]);
}

#[test]
fn maps_common_v3_properties_is_the_last_of_the_shapes_own_items() {
    let mut wrong = Vec::new();
    for v in VECTORS.iter().filter(|v| v.menu.is_some_and(|m| m.contains(&"Properties"))) {
        let mut s = drawing("metric", v.stencil);
        let id = drop(&mut s, v.stencil, v.id);
        let items = menu(&mut s, id);
        if items.last().map(String::as_str) != Some("Properties") {
            wrong.push(format!("{}: {items:?}", v.id));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A metric drawing at 1 : `denominator` with `stencil` open.
fn metric_at(stencil: &str, denominator: f64) -> Session {
    let mut s = drawing("metric", stencil);
    run(&mut s, "page.scale", json!({"page": 1, "paper": 1.0, "paper_unit": "mm", "drawing": denominator, "drawing_unit": "mm"}));
    s
}

#[test]
fn maps_scale_v1_the_door_keeps_its_drawing_size_within_the_range_and_its_paper_size_beyond() {
    for (denominator, drawing, factor) in
        [(100.0, (900.0, 150.0), None), (50.0, (900.0, 150.0), None), (1.0, (9.0, 1.5), Some(0.01)), (1000.0, (9000.0, 1500.0), Some(10.0))]
    {
        let mut s = metric_at("walls-shell-structure", denominator);
        let id = drop(&mut s, "walls-shell-structure", "walls-shell-structure.door");
        let got = (number(&mut s, id, "Width") * 25.4, number(&mut s, id, "Height") * 25.4);
        assert!((got.0 - drawing.0).abs() < 1e-6 && (got.1 - drawing.1).abs() < 1e-6, "1:{denominator}: {got:?}");
        let written = held(&s, id, &CellAddr::direct("DropOnPageScale"));
        match factor {
            Some(f) => assert!(written.is_some_and(|w| (w - f).abs() < 1e-12), "1:{denominator}: DropOnPageScale {written:?}"),
            None => assert!(written.is_none_or(|w| w == 0.0 || w == 1.0), "1:{denominator}: DropOnPageScale {written:?}"),
        }
    }
}

#[test]
fn maps_scale_v2_the_us_wall_keeps_96_by_4_inches_on_a_page_at_a_quarter_inch_to_the_foot() {
    let mut s = drawing("us", "walls-shell-structure");
    run(&mut s, "page.scale", json!({"page": 1, "paper": 0.25, "drawing": 12.0}));
    let id = drop(&mut s, "walls-shell-structure", "walls-shell-structure.wall");
    let length = (number(&mut s, id, "EndX") - number(&mut s, id, "BeginX")).hypot(number(&mut s, id, "EndY") - number(&mut s, id, "BeginY"));
    assert!((length - 96.0).abs() < 1e-6, "{length}");
    assert!((number(&mut s, id, "Height") - 4.0).abs() < 1e-6);
    assert!((length / 48.0 - 2.0).abs() < 1e-9, "2 inches on paper");
}

#[test]
fn maps_scale_v4_text_size_and_line_weight_are_the_same_on_paper_at_1_to_1_and_1_to_100() {
    let mut seen = Vec::new();
    for denominator in [1.0, 100.0] {
        let mut s = metric_at("furniture", denominator);
        let id = drop(&mut s, "furniture", "furniture.chair");
        let size = held(&s, id, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Size")).unwrap();
        let weight = held(&s, id, &CellAddr::direct("LineWeight")).unwrap();
        seen.push((size, weight));
    }
    assert_eq!(seen[0], seen[1]);
    // Furniture's Chair writes 10 pt (M6).
    assert!((seen[0].0 * 72.0 - 10.0).abs() < 1e-6, "10 pt: {}", seen[0].0 * 72.0);
}

#[test]
fn maps_scale_v5_a_resized_door_keeps_its_new_size_in_drawing_units() {
    let mut s = metric_at("walls-shell-structure", 100.0);
    let id = drop(&mut s, "walls-shell-structure", "walls-shell-structure.door");
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "Width", "formula": "1200 mm"}));
    assert!((number(&mut s, id, "Width") * 25.4 - 1200.0).abs() < 1e-6);
    assert!((number(&mut s, id, "Width") * 25.4 / 100.0 - 12.0).abs() < 1e-6, "12 mm on paper");
}

#[test]
fn maps_scale_v7_the_us_track_light_and_surface_ceiling_light_on_the_us_floor_plan_and_crime_scene_pages() {
    for row in rows("scale", 2) {
        let (denominator, ceiling) = (row.f64("denominator"), row.f64("ceiling"));
        let mut s = drawing("us", "electrical-telecom");
        run(&mut s, "page.scale", json!({"page": 1, "paper": 1.0, "drawing": denominator}));
        let track = drop(&mut s, "electrical-telecom", "electrical-telecom.track-light");
        assert!((number(&mut s, track, "Width") - 96.0).abs() < 1e-6, "1:{denominator}: track light {}", number(&mut s, track, "Width"));
        let light = drop(&mut s, "electrical-telecom", "electrical-telecom.surface-ceiling-light");
        let width = number(&mut s, light, "Width");
        assert!((width - ceiling).abs() < 1e-6, "1:{denominator}: surface ceiling light {width}");
        assert!((width / denominator - 0.25).abs() < 1e-9, "a quarter inch on paper");
    }
}

// ---- the older files ---------------------------------------------------------------------------------------------------------------------

#[test]
fn an_older_file_lists_its_own_masters_under_its_classic_title_and_its_namesakes_drop_at_the_older_size() {
    assert_eq!(CLASSICS.len(), 9);
    for (current, count, namesake, own) in CLASSICS.iter().copied() {
        let id = format!("{current}-classic");
        let mut s = drawing("metric", &id);
        let (found, listed) = listing(&mut s, &id);
        assert_eq!(listed.len(), count, "{id}: {listed:?}");
        assert!(found["name"].as_str().unwrap().ends_with(" (Classic)"), "{id}: {}", found["name"]);
        let older = find_master(&listed[0]).unwrap();
        assert!(older.id.starts_with(&id), "{id}: its masters are its own");
        for name in [namesake, own] {
            let dropped = drop(&mut s, &id, name);
            let doc = s.document().unwrap();
            let at = doc.find_shape(Owner::Page(1), dropped).unwrap();
            let master = doc.shape(&at).and_then(|shape| shape.master).and_then(|m| doc.master(m)).unwrap();
            assert_eq!(master.name.as_deref(), Some(name), "{id}");
        }
    }
    // A namesake whose older size the spec records drops at it (the older file: Stair landing 10 by 22 mm).
    let mut s = drawing("metric", "building-core-classic");
    let id = drop(&mut s, "building-core-classic", "building-core-classic.stair-landing");
    let got = (number(&mut s, id, "Width") * 25.4, number(&mut s, id, "Height") * 25.4);
    assert!((got.0 - 10.0).abs() < 1e-6 && (got.1 - 22.0).abs() < 1e-6, "{got:?}");
    let current = drop(&mut s, "building-core", "building-core.stair-landing");
    assert!((number(&mut s, current, "Width") * 25.4 - 10.51).abs() < 1e-6, "the current master keeps its own size");
    let classic = find_master("building-core-classic.stair-landing").unwrap();
    let now = find_master("building-core.stair-landing").unwrap();
    assert_ne!(classic.guid(), now.guid(), "an older master is a definition of its own");
}

#[test]
fn a_search_for_the_older_files_reference_title_finds_its_masters() {
    let mut s = drawing("metric", "building-core");
    let found = run(&mut s, "stencil.search", json!({"text": "Building Core - 2013"}));
    let text = found.to_string();
    assert!(text.contains("\"building-core-classic.straight-staircase\""), "{text}");
    assert!(!text.contains("\"building-core.straight-staircase\""), "the current file is not the older one");
}

// ---- the report masters ------------------------------------------------------------------------------------------------------------------

#[test]
fn the_five_report_masters_run_their_report_and_place_no_shape() {
    for row in rows("reports", 5) {
        let (stencil, id) = (row.get("stencil"), row.get("master"));
        assert!(find_master(id).unwrap().report().is_some(), "{id} declares its report");
        let mut s = drawing("metric", stencil);
        let answer = drop_on(&mut s, stencil, id);
        assert!(answer["master"].is_null(), "{id}: {answer}");
        let shapes = s.document().unwrap().page(1).map_or(0, |p| p.shapes.len());
        assert_eq!(shapes, 0, "{id}: nothing to report on an empty page places nothing");
    }
    // A door on the page makes the schedule a table of one row.
    let mut s = drawing("metric", "walls-shell-structure");
    drop(&mut s, "walls-shell-structure", "walls-shell-structure.door");
    let answer = drop_on(&mut s, "walls-shell-structure", "walls-shell-structure.door-schedule");
    assert!(answer["master"].is_null() && answer["matched"] == 1, "{answer}");
}

// ---- evidence measured from a reference point --------------------------------------------------------------

#[test]
fn an_evidence_markers_handle_let_go_on_a_reference_point_measures_it_and_follows_it() {
    let mut s = drawing("metric", "crime-scene-evidence");
    let evidence = drop(&mut s, "crime-scene-evidence", "crime-scene-evidence.generic-evidence");
    let reference = drop(&mut s, "crime-scene-evidence", "crime-scene-evidence.reference-point");
    run(&mut s, "shape.move", json!({"ids": [evidence], "dx": -1.0, "dy": -1.0}));
    run(&mut s, "shape.move", json!({"ids": [reference], "dx": 1.0, "dy": 2.0}));
    let (px, py) = (number(&mut s, reference, "PinX"), number(&mut s, reference, "PinY"));
    let steps = undo_steps(&mut s);
    run(&mut s, "shape.move_control", json!({"id": evidence, "page": 1, "row": "Row_1", "x": px, "y": py}));
    assert_eq!(undo_steps(&mut s), steps + 1, "one undo step");
    let row = |s: &Session, name: &str| held(s, evidence, &CellAddr::in_row("Property", None, RowKey::name(name), "Value")).unwrap();
    // The marker stands 2 in left of and 3 in below the reference point: 3.606 in away, at 56.31 degrees.
    assert!((row(&s, "Distance") - 13f64.sqrt()).abs() < 1e-6, "distance {}", row(&s, "Distance"));
    assert!((row(&s, "Angle") - 3f64.atan2(2.0)).abs() < 1e-6, "angle {}", row(&s, "Angle"));
    assert!((row(&s, "horizontal") - 2.0).abs() < 1e-6 && (row(&s, "Vertical") - 3.0).abs() < 1e-6);
    // The reference point moves: the line and the data follow it.
    run(&mut s, "shape.move", json!({"ids": [reference], "dx": 1.0, "dy": 0.0}));
    assert!((row(&s, "Distance") - 18f64.sqrt()).abs() < 1e-6, "distance after the move {}", row(&s, "Distance"));
    // Hide Reference Line hides the line and keeps the data.
    run(&mut s, "shape.run_action", json!({"id": evidence, "page": 1, "row": "HideReferenceLine"}));
    assert!((row(&s, "Distance") - 18f64.sqrt()).abs() < 1e-6);
    // A handle let go anywhere else is the generic drag: it holds to nothing, so a move of the reference point leaves it.
    let other = drop(&mut s, "crime-scene-evidence", "crime-scene-evidence.generic-evidence");
    run(&mut s, "shape.move_control", json!({"id": other, "page": 1, "row": "Row_1", "dx": 0.5, "dy": 0.0}));
    let handle = |s: &Session| held(s, other, &CellAddr::in_row("Control", None, RowKey::name("Row_1"), "X")).unwrap();
    let before = handle(&s);
    run(&mut s, "shape.move", json!({"ids": [reference], "dx": 1.0, "dy": 0.0}));
    assert!((handle(&s) - before).abs() < 1e-9);
}

/// A handle holds to a Reference point only where it is let go on the shape, not up to its whole width and height from its middle.
#[test]
fn an_evidence_markers_handle_holds_to_a_reference_point_only_where_it_is_let_go_on_it() {
    // → whether a move of the reference point carries the handle, let go `shares` of the reference point's width from its middle.
    let held_at = |shares: f64| {
        let mut s = drawing("metric", "crime-scene-evidence");
        let evidence = drop(&mut s, "crime-scene-evidence", "crime-scene-evidence.generic-evidence");
        let reference = drop(&mut s, "crime-scene-evidence", "crime-scene-evidence.reference-point");
        run(&mut s, "shape.move", json!({"ids": [evidence], "dx": -2.0, "dy": -2.0}));
        run(&mut s, "shape.move", json!({"ids": [reference], "dx": 1.0, "dy": 2.0}));
        let (px, py) = (number(&mut s, reference, "PinX"), number(&mut s, reference, "PinY"));
        let width = number(&mut s, reference, "Width");
        run(&mut s, "shape.move_control", json!({"id": evidence, "page": 1, "row": "Row_1", "x": px + shares * width, "y": py}));
        let handle = |s: &Session| held(s, evidence, &CellAddr::in_row("Control", None, RowKey::name("Row_1"), "X")).unwrap();
        let before = handle(&s);
        run(&mut s, "shape.move", json!({"ids": [reference], "dx": 1.0, "dy": 0.0}));
        (handle(&s) - before).abs() > 0.5
    };
    assert!(held_at(0.4), "inside the box: the handle holds to the reference point");
    assert!(!held_at(0.75), "three quarters of a width from the middle is outside the box: the handle holds to nothing");
}
