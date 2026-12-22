//! The Business Process stencils against their specifications, through the commands a person's program runs: SV1 (each stencil's masters, in order, by id and name, the hidden ones
//! hidden), SV2 (the units) and every master's M20 vectors ([`vectors`], read from the vectors' sentences alone), and each declared menu row run through `shape.run_action`.

mod vectors;

use std::collections::BTreeMap;

use diacraft_doc::{CellAddr, Owner, Resolver, RowKey, SheetRef};
use serde_json::{Value, json};
use vectors::{VECTORS, Vector};

use crate::Session;
use crate::stencil::flowchart::b01_tests::{layers, menu, number, run};

/// The twelve stencils, their titles, and the masters each spec hides from the Shapes window (its R1 row).
const STENCILS: [(&str, &str); 12] = [
    ("compliance", "Compliance Shapes"),
    ("epc", "EPC Diagram Shapes"),
    ("fault-tree", "Fault Tree Analysis Shapes"),
    ("cause-effect", "Cause and Effect Diagram Shapes"),
    ("audit", "Audit Diagram Shapes"),
    ("it-service", "IT Service Management Shapes"),
    ("process-improvement", "Process Improvement Flowchart Shapes"),
    ("house-of-quality", "House of Quality Shapes"),
    ("tqm", "TQM Diagram Shapes"),
    ("value-stream", "Value Stream Map Shapes"),
    ("work-flow-diagram", "Work Flow Diagram Shapes"),
    ("drill-down", "Drill-down Diagram Shapes"),
];

const HIDDEN: [&str; 5] = [
    "process-improvement.dynamic-connector",
    "drill-down.pivot-breakdown",
    "drill-down.pivot-title",
    "drill-down.pivot-info",
    "drill-down.pivot-connector",
];

/// What DiaCraft does not do as a vector says, each by name: the master and the thing that differs. A gap that closes fails the test until it is taken off (`docs/gaps.md` F111 to F115).
const GAPS: [(&str, &str); 6] = [
    // Right-Angle, Straight and Curved Connector and Reset Connector are the window's connector rows: the reference's connectors and lines hold no Actions row for them (M11), so
    // `shape.actions` lists none.
    ("tqm.dynamic-connector", "menu"),
    ("process-improvement.dynamic-connector", "menu"),
    ("work-flow-diagram.dynamic-connector", "menu"),
    ("tqm.result", "menu"),
    ("tqm.no-result", "menu"),
    ("drill-down.pivot-connector", "menu"),
];

/// The US sizes the order tables give: the only masters of the batch with one.
const US_SIZES: [(&str, (f64, f64)); 5] = [
    ("process-improvement.process", (1.0, 0.75)),
    ("process-improvement.decision", (1.0, 0.75)),
    ("process-improvement.subprocess", (1.0, 0.75)),
    ("process-improvement.start-end", (1.0, 0.375)),
    ("process-improvement.external-data", (1.0, 0.75)),
];

/// A new drawing of `units` (`us` or `metric`) with every stencil of the family open.
fn drawing(units: &str) -> Session {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({"units": units}));
    for (id, _) in STENCILS {
        run(&mut s, "stencil.open", json!({"id": id}));
    }
    s
}

fn drop(s: &mut Session, stencil: &str, master: &str) -> u32 {
    let answer = run(s, "shape.drop", json!({"master": master, "stencil": stencil, "page": 1, "x": 4.0, "y": 4.0}));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// The cell of a shape on page 1 as a number, if the shape holds it or takes it from its master or styles.
fn held(s: &Session, id: u32, cell: &CellAddr) -> Option<f64> {
    let doc = s.document()?;
    let at = doc.find_shape(Owner::Page(1), id)?;
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at), cell)?;
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number)
}

/// The shape that holds the words: itself, or for a group whose `IsTextEditTarget` is 0 its member on top.
fn holder(s: &Session, id: u32) -> u32 {
    if held(s, id, &CellAddr::direct("IsTextEditTarget")) != Some(0.0) {
        return id;
    }
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    doc.shape(&at).and_then(|shape| shape.children.len().checked_sub(1).and_then(|k| shape.children.get(k)).map(|m| m.id)).unwrap_or(id)
}

/// The listing of a stencil: its masters' ids, in order, as `stencil.list` gives them.
fn listing(s: &mut Session, stencil: &str) -> (Value, Vec<String>) {
    let answer = run(s, "stencil.list", json!({}));
    let found =
        answer["stencils"].as_array().unwrap().iter().find(|e| e["id"] == stencil).cloned().unwrap_or_else(|| panic!("{stencil} is not listed"));
    let ids = found["masters"].as_array().unwrap().iter().map(|m| m["id"].as_str().unwrap().to_owned()).collect();
    (found, ids)
}

#[test]
fn the_twelve_stencils_are_closed_in_a_new_drawing_and_stand_in_business() {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({"units": "metric"}));
    let answer = run(&mut s, "stencil.list", json!({}));
    for (id, title) in STENCILS {
        assert!(!answer["stencils"].as_array().unwrap().iter().any(|e| e["id"] == id), "{id}: closed in a new drawing");
        let found = answer["available"].as_array().unwrap().iter().find(|e| e["id"] == id).unwrap_or_else(|| panic!("{id} is not available"));
        assert_eq!(found["name"], title, "{id}");
        let shown = VECTORS.iter().filter(|v| v.stencil == id && !HIDDEN.contains(&v.id)).count();
        assert_eq!(found["masters_total"], shown, "{id}: the masters a person sees");
        let path = found["category_path"].to_string();
        let folder = if id == "drill-down" { "Drill-down Diagram" } else { "Business Process" };
        assert!(path.contains("Business") && path.contains(folder), "{id}: {path}");
    }
}

#[test]
fn sv1_each_stencil_lists_its_specs_masters_in_order_and_hides_the_hidden_ones() {
    let mut want: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for v in &VECTORS {
        want.entry(v.stencil).or_default().push(v.id);
    }
    let mut s = drawing("metric");
    let mut wrong = Vec::new();
    for (stencil, ids) in &want {
        let shown: Vec<&str> = ids.iter().copied().filter(|id| !HIDDEN.contains(id)).collect();
        let (_, listed) = listing(&mut s, stencil);
        if listed != shown {
            wrong.push(format!("{stencil}: listed {listed:?}, the spec's order {shown:?}"));
        }
        // A hidden master drops by its id all the same, and every master is found by its name in its stencil.
        for id in ids {
            let name = crate::stencil::find_master(id).map(|m| m.name).unwrap_or_else(|| panic!("{id} is a master"));
            let answer = s.execute("shape.drop", &json!({"master": name, "stencil": stencil, "page": 1, "x": 3.0, "y": 3.0}));
            match answer {
                Ok(answer) if answer["master"].as_str().is_some_and(|m| m == *id) || answer["master_id"].as_str().is_some_and(|m| m == *id) => {}
                Ok(answer) => {
                    let dropped = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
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
fn sv1_a_search_finds_each_shown_master_by_its_name() {
    let mut s = drawing("metric");
    let mut missed = Vec::new();
    for v in VECTORS.iter().filter(|v| !HIDDEN.contains(&v.id)) {
        let name = crate::stencil::find_master(v.id).unwrap().name;
        let found = run(&mut s, "stencil.search", json!({"text": name}));
        if !found.to_string().contains(&format!("\"{}\"", v.id)) {
            missed.push(format!("{} by {name:?}", v.id));
        }
    }
    assert!(missed.is_empty(), "not found: {missed:?}");
}

#[test]
fn sv2_a_us_drawing_drops_the_masters_with_a_us_size_at_it_and_the_others_at_the_metric_size() {
    let mut wrong = Vec::new();
    for v in VECTORS.iter().filter(|v| v.size_mm.is_some()) {
        let mut s = drawing("us");
        let id = drop(&mut s, v.stencil, v.id);
        let got = (number(&mut s, id, "Width"), number(&mut s, id, "Height"));
        let want = US_SIZES.iter().find(|(m, _)| *m == v.id).map_or_else(|| v.size_mm.map(|(w, h)| (w / 25.4, h / 25.4)).unwrap(), |(_, size)| *size);
        if (got.0 - want.0).abs() > 1e-6 || (got.1 - want.1).abs() > 1e-6 {
            wrong.push(format!("{}: {got:?} in, expected {want:?}", v.id));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Connection points as shares of the width and height from the box's lower left corner (a line's from its begin, across its length), to a thousandth.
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

fn number_of(doc: &diacraft_doc::Document, id: u32, cell: &str) -> f64 {
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    Resolver::new(doc)
        .resolve(&SheetRef::Shape(at), &CellAddr::direct(cell))
        .and_then(|found| found.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number))
        .unwrap_or(0.0)
}

/// What differs between a drop and its vectors, in words.
fn differences(v: &Vector) -> Vec<String> {
    let mut s = drawing("metric");
    let answer = match s.execute("shape.drop", &json!({"master": v.id, "stencil": v.stencil, "page": 1, "x": 4.0, "y": 4.0})) {
        Ok(answer) => answer,
        Err(why) => return vec![format!("{}: not dropped: {why}", v.id)],
    };
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    let mut wrong = Vec::new();
    let mut say = |what: &str, got: Value, want: Value| wrong.push(format!("{} {what}: {got} expected {want} ({})", v.id, v.key));
    if let Some((w, h)) = v.size_mm {
        let got = (number(&mut s, id, "Width") * 25.4, number(&mut s, id, "Height") * 25.4);
        if (got.0 - w).abs() > 0.005 || (got.1 - h).abs() > 0.005 {
            say("size mm", json!(got), json!((w, h)));
        }
    }
    if let Some(length) = v.line_mm {
        let (dx, dy) = (number(&mut s, id, "EndX") - number(&mut s, id, "BeginX"), number(&mut s, id, "EndY") - number(&mut s, id, "BeginY"));
        let got = dx.hypot(dy) * 25.4;
        if (got - length).abs() > 0.005 {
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
    if let Some(rows) = v.data {
        let fields = run(&mut s, "shapedata.list", json!({"id": id, "page": 1, "hidden": true}));
        let got: Vec<(String, bool)> = fields["fields"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| (f["label"].as_str().unwrap().trim().to_owned(), f["invisible"].as_bool().unwrap_or(false)))
            .collect();
        let want: Vec<(String, bool)> = rows.iter().map(|(label, hidden)| (label.trim().to_owned(), *hidden)).collect();
        if got != want {
            say("shape data", json!(got), json!(want));
        }
    }
    if let Some(items) = v.menu {
        let got = menu(&mut s, id);
        if got != items {
            say("menu", json!(got), json!(items));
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
    if let Some((pt, across, down)) = v.text {
        let words = holder(&s, id);
        let size = held(&s, words, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Size")).map(|inches| inches * 72.0);
        if size.is_none_or(|got| (got - pt).abs() > 0.01) {
            say("text size pt", json!(size), json!(pt));
        }
        let horizontal = held(&s, words, &CellAddr::in_row("Paragraph", None, RowKey::Ix(0), "HorzAlign")).unwrap_or(1.0);
        let vertical = held(&s, words, &CellAddr::direct("VerticalAlign")).unwrap_or(1.0);
        if (horizontal - f64::from(across)).abs() > 0.5 || (vertical - f64::from(down)).abs() > 0.5 {
            say("alignment", json!((horizontal, vertical)), json!((across, down)));
        }
    }
    if let Some(count) = v.handles {
        let answer = run(&mut s, "shape.controls", json!({"id": id, "page": 1}));
        let got = answer["handles"].as_array().map_or(0, Vec::len);
        if got != count {
            say("control handles", json!(got), json!(count));
        }
    }
    wrong
}

#[test]
fn each_master_drops_as_its_m20_vectors_say() {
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
    for (id, what) in GAPS {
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
    for v in &VECTORS {
        let Some(spec) = crate::stencil::find_master(v.id) else { continue };
        let Some(catalog) = spec.catalog() else { continue };
        for row in catalog.actions.iter().filter(|a| a.does.is_some() && a.invisible == crate::stencil::Flag::Off) {
            let mut s = drawing("metric");
            let id = drop(&mut s, v.stencil, v.id);
            let before = undo_steps(&mut s);
            match s.execute("shape.run_action", &json!({"id": id, "page": 1, "row": row.row})) {
                Ok(answer) => {
                    ran += 1;
                    // A choice already made changes nothing, and a dialog's item writes nothing: no step. Any other run is one step.
                    let still = answer.get("opens").is_some() || answer["changed"] == false;
                    let want = before + usize::from(!still);
                    let after = undo_steps(&mut s);
                    if after != want {
                        wrong.push(format!("{} {}: {} undo steps ({answer})", v.id, row.row, after - before));
                    }
                }
                Err(why) => {
                    // A choice already made (the row ticked) changes nothing and records no step.
                    if !why.to_string().contains("nothing") && !why.to_string().contains("already") {
                        wrong.push(format!("{} {}: {why}", v.id, row.row));
                    }
                }
            }
        }
    }
    assert!(ran > 0, "no menu row ran");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
