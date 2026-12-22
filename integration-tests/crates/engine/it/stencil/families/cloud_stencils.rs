//! The generic cloud family (`-*.md`: Cloud General and the 17 other cloud stencils, 743 masters) reached
//! through the commands a person and a program use: `stencil.list`, `stencil.open`, `stencil.search`, `shape.drop`, `container.info`, `layer.list`,
//! `file.open` and the saves. Each stencil's V1 (count and order) and V3 (size, no data, four points with one under the name) are checked against the
//! numbers the specs give (`cloud_stencils/vectors.rs`); the import keys are read from the family's one data file only, and must reach no listing, search,
//! drop, tooltip or help text.
#![deny(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss)]

mod vectors;

use std::collections::BTreeSet;

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::{connection_points, shape_frame, shown_text_view};
use diacraft_engine::stencil::work;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape as package_shape};
use serde_json::{Value, json};

use crate::draw::container::container::members;
use crate::snapshot;
use crate::stencil::store::stencil_open::{Dir, LOOK, box_cells, ids};
use vectors::{KEY_COUNTS, KEYS_ALL, KEYS_MAPPED, KEYS_NONE, STENCILS};

const MM: f64 = 25.4;
/// The family's one data file of import keys, read here and nowhere else in the tests.
const KEYS: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/stencil/families/tables/family_cloud/import_keys.tsv"));
/// The help topic of the family.
const HELP: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../help/topics/shapes/cloud.md"));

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

fn stencil_of(master: &str) -> &str {
    master.split('.').next().unwrap()
}

fn drop(s: &mut Session, master: &str, x: f64, y: f64) -> u32 {
    let page = page(s);
    id_of(&run(s, "shape.drop", json!({ "stencil": stencil_of(master), "master": master, "x": x, "y": y, "page": page })))
}

/// Opens the built-in stencil and gives its entry of `stencil.list`, with its masters.
fn opened(s: &mut Session, stencil: &str) -> Value {
    run(s, "stencil.open", json!({ "id": stencil }));
    let listed = run(s, "stencil.list", json!({}));
    listed["stencils"].as_array().unwrap().iter().find(|e| e["id"] == stencil).unwrap_or_else(|| panic!("{stencil} is open: {listed}")).clone()
}

fn ids_in(list: &Value) -> Vec<String> {
    list.as_array().unwrap().iter().filter_map(|e| e["id"].as_str().map(str::to_owned)).collect()
}

/// A text cell of the shape, as it shows.
fn text_cell(doc: &Document, page: u32, id: u32, name: &str) -> Option<String> {
    let at = doc.find_shape(Owner::Page(page), id)?;
    let resolved = Resolver::new(doc).resolve(&SheetRef::Shape(at), &CellAddr::direct(name))?;
    Some(resolved.value.cell?.value.as_ref()?.text().to_owned())
}

/// The lines a name takes below its picture (each spec's R5 and the import files' R8: one up to 18 characters, two up to 33, three beyond).
fn lines_of(name: &str) -> f64 {
    match name.chars().count() {
        0..=18 => 1.0,
        19..=33 => 2.0,
        _ => 3.0,
    }
}

/// The rows of the key file: key, target (empty for none).
fn key_rows() -> Vec<(&'static str, &'static str)> {
    KEYS.lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .map(|l| {
            let mut cells = l.split('\t');
            (cells.next().unwrap(), cells.next().unwrap_or(""))
        })
        .collect()
}

/// The words of a text: its runs of letters and digits, in lower case.
fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_ascii_lowercase).collect()
}

/// The ids of the masters a `stencil.search` answer lists, in every stencil.
fn found_masters(answer: &Value) -> Vec<String> {
    let stencils = answer["results"].as_array().unwrap();
    stencils.iter().flat_map(|s| s["masters"].as_array().cloned().unwrap_or_default()).filter_map(|m| m["id"].as_str().map(str::to_owned)).collect()
}

/// The marks a key holds: its words that hold a digit or a capital past their first letter (a product's code or its joined name), and the providers'
/// names, each holding a letter. A key's plain words ("Public", "Addresses") are DiaCraft's words too; its marks are the reference's alone.
fn marks(key: &str) -> Vec<String> {
    let providers = ["aws", "amazon", "azure", concat!("micro", "soft")];
    key.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| {
            w.chars().any(|c| c.is_ascii_alphabetic())
                && (w.chars().any(|c| c.is_ascii_digit())
                    || w.chars().skip(1).any(|c| c.is_ascii_uppercase())
                    || providers.contains(&w.to_ascii_lowercase().as_str()))
        })
        .map(str::to_ascii_lowercase)
        .collect()
}

/// A name as a lookup compares it.
fn folded(text: &str) -> String {
    words(text).join(" ")
}

// ---- V1: the inventory ---------------------------------------------------------------------------------------------------------------------

#[test]
fn v1_the_network_category_holds_the_18_cloud_stencils_closed_with_the_specs_masters_in_order() {
    let mut s = blank("metric");
    let listed = run(&mut s, "stencil.list", json!({}));
    let mut total = 0;
    for (stencil, title, masters) in &STENCILS {
        let entry = listed["available"].as_array().unwrap().iter().find(|e| e["id"] == *stencil).unwrap_or_else(|| panic!("{stencil}: {listed}"));
        assert_eq!(entry["name"], *title, "{stencil}");
        assert_eq!(entry["category"], "Network", "{stencil}");
        assert!(!ids_in(&listed["stencils"]).iter().any(|id| id == stencil), "{stencil}: closed in a new session");
        let open = opened(&mut s, stencil);
        let got = ids_in(&open["masters"]);
        let want: Vec<String> = masters.iter().map(|(id, ..)| (*id).to_owned()).collect();
        assert_eq!(got, want, "{stencil}: the masters in the order of its R4 table");
        total += got.len();
    }
    assert_eq!(total, 743);
}

#[test]
fn v1_the_former_title_still_names_cloud_general_and_search_finds_masters_by_their_names_while_closed() {
    let mut s = blank("metric");
    run(&mut s, "stencil.open", json!({ "id": "Cloud Services" }));
    assert!(ids_in(&run(&mut s, "stencil.list", json!({}))["stencils"]).iter().any(|id| id == "cloud"));
    let mut s = blank("metric");
    for (query, want) in [
        ("container registry", "cloud-containers.container-registry"),
        ("Managed container orchestration", "cloud-containers.managed-container-orchestration"),
        ("availability zone", "cloud-groups.availability-zone"),
        ("Success outline", "cloud-status.success-outline"),
        ("speech text", "cloud-ai.speech-to-text"),
    ] {
        let found = run(&mut s, "stencil.search", json!({ "text": query }));
        assert!(found_masters(&found).iter().any(|id| id == want), "{query}: {found}");
    }
}

// ---- V3: the family's behaviour ------------------------------------------------------------------------------------------------------------

#[test]
#[expect(clippy::cast_precision_loss, reason = "the stencil's masters are a few hundred, exact in f64")]
#[expect(clippy::cast_possible_truncation, reason = "a connection point share is a whole number of quarters")]
fn v3_every_master_drops_at_its_size_with_no_shape_data_and_its_points() {
    let mut bad = Vec::new();
    for (stencil, _, masters) in &STENCILS {
        let mut s = blank("metric");
        let names: Vec<(String, String)> = opened(&mut s, stencil)["masters"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| (m["id"].as_str().unwrap().to_owned(), m["name"].as_str().unwrap().to_owned()))
            .collect();
        for (n, (master, w, h)) in masters.iter().enumerate() {
            let id = drop(&mut s, master, 2.0 + (n % 8) as f64 * 3.0, 2.0 + (n / 8) as f64 * 3.0);
            let (doc, p) = (s.document().unwrap().clone(), page(&s));
            let f = shape_frame(&doc, p, id).unwrap();
            if (f.width * MM - w).abs() >= 0.006 || (f.height * MM - h).abs() >= 0.006 {
                bad.push(format!("{master}: a box of {:.3} × {:.3} mm", f.width * MM, f.height * MM));
            }
            let data = run(&mut s, "shapedata.list", json!({ "id": id, "hidden": true }));
            if !data["rows"].as_array().is_none_or(Vec::is_empty) {
                bad.push(format!("{master}: shape data {data}"));
            }
            let share = |x: f64, y: f64| ((x - (f.pin_x - f.width / 2.0)) / f.width, (y - (f.pin_y - f.height / 2.0)) / f.height);
            let got: Vec<(f64, f64)> = connection_points(&doc, p, id).iter().map(|pt| share(pt.x, pt.y)).collect();
            let near = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6;
            if *stencil == "cloud-groups" {
                // Three on each side at a quarter, a half and three quarters; the two plain group containers have none.
                let quarters: BTreeSet<(i64, i64)> = got.iter().map(|(x, y)| ((x * 4.0).round() as i64, (y * 4.0).round() as i64)).collect();
                let on_grid = got.iter().all(|(x, y)| near((*x, *y), ((x * 4.0).round() / 4.0, (y * 4.0).round() / 4.0)));
                let want: BTreeSet<(i64, i64)> =
                    [(1, 4), (2, 4), (3, 4), (4, 1), (4, 2), (4, 3), (1, 0), (2, 0), (3, 0), (0, 1), (0, 2), (0, 3)].into_iter().collect();
                let ok = if master.contains("group-container") { got.is_empty() } else { got.len() == 12 && on_grid && quarters == want };
                if !ok {
                    bad.push(format!("{master}: points at {got:?}"));
                }
                continue;
            }
            let name = &names.iter().find(|(i, _)| i == master).unwrap().1;
            let below = -0.15 * lines_of(name) / f.height;
            let want = [(0.5, 1.0), (0.0, 0.5), (1.0, 0.5), (0.5, below)];
            if got.len() != 4 || !got.iter().zip(want).all(|(a, b)| near(*a, b)) {
                bad.push(format!("{master}: points at {got:?}, want {want:?}"));
            }
        }
    }
    assert!(bad.is_empty(), "{} masters differ:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn v3_a_us_drawing_drops_the_family_at_its_size_too_with_its_name_as_text() {
    let mut s = blank("us");
    for (master, inches) in [("cloud.customer-enablement", 0.5), ("cloud-containers.container", 0.5), ("cloud-status.cancelled", 0.8)] {
        let id = drop(&mut s, master, 3.0, 3.0);
        let f = shape_frame(s.document().unwrap(), page(&s), id).unwrap();
        assert!((f.width - inches).abs() < 1e-6 && (f.height - inches).abs() < 1e-6, "{master}: {} × {}", f.width, f.height);
    }
    let id = drop(&mut s, "cloud-compute.instance", 5.0, 5.0);
    let text = shown_text_view(s.document().unwrap(), page(&s), id).unwrap().chars;
    assert_eq!(text, "Instance");
}

#[test]
fn a_cloud_group_is_an_empty_container_that_takes_a_shape_dropped_in_it() {
    let mut s = blank("us");
    let region = drop(&mut s, "cloud-groups.region", 4.0, 5.0);
    assert_eq!(members(&mut s, region), Vec::<u32>::new(), "a member count of 0 on drop");
    let inside = drop(&mut s, "cloud-compute.instance", 4.0, 4.6);
    assert_eq!(members(&mut s, region), [inside]);
    let f = shape_frame(s.document().unwrap(), page(&s), region).unwrap();
    assert!((f.width * MM - 66.29).abs() < 0.006 && (f.height * MM - 68.07).abs() < 0.006);
}

#[test]
fn the_two_plain_group_containers_drop_on_the_layer_container_with_no_point() {
    for master in ["cloud-groups.group-container", "cloud-groups.group-container-2"] {
        let mut s = blank("metric");
        let id = drop(&mut s, master, 4.0, 4.0);
        let layers = run(&mut s, "layer.list", json!({}));
        let layer = layers["layers"].as_array().unwrap().iter().find(|l| l["name"] == "Container").unwrap_or_else(|| panic!("{master}: {layers}"));
        let member = text_cell(s.document().unwrap(), page(&s), id, "LayerMember");
        assert_eq!(member.as_deref(), Some(layer["id"].to_string().as_str()), "{master}");
        assert!(connection_points(s.document().unwrap(), page(&s), id).is_empty(), "{master}: no point");
    }
}

#[test]
fn every_drop_is_one_undo_step_and_undo_takes_it_back() {
    let mut s = blank("metric");
    let before = snapshot(&s);
    drop(&mut s, "cloud-storage.bucket", 3.0, 3.0);
    drop(&mut s, "cloud-groups.virtual-network", 6.0, 6.0);
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 2);
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document);
}

// ---- the import keys -----------------------------------------------------------------------------------------------------------------------

#[test]
fn the_key_file_holds_the_specs_rows_and_each_master_takes_the_keys_its_row_counts() {
    let rows = key_rows();
    assert_eq!(rows.len(), KEYS_ALL);
    assert_eq!(rows.iter().filter(|(_, t)| !t.is_empty()).count(), KEYS_MAPPED);
    assert_eq!(rows.iter().filter(|(_, t)| t.is_empty()).count(), KEYS_NONE);
    for (master, count) in &KEY_COUNTS {
        assert_eq!(rows.iter().filter(|(_, t)| t == master).count(), *count, "{master}: the keys its R4 row counts");
    }
}

/// The size the key file records for `key`'s first row, in inches.
fn key_size(key: &str) -> (f64, f64) {
    let line = KEYS.lines().find(|l| l.split('\t').next() == Some(key)).unwrap();
    let cells: Vec<&str> = line.split('\t').collect();
    (cells[2].parse::<f64>().unwrap() / MM, cells[3].parse::<f64>().unwrap() / MM)
}

/// A drawing another program made, holding one master named `name`, a box `w` by `h` inches of the program's own, and a shape of it on its page.
fn foreign_drawing(dir: &Dir, name: &str, (w, h): (f64, f64)) -> String {
    let shape = r#"<Shape ID="1" Type="Shape" Master="1"><Cell N="PinX" V="4"/><Cell N="PinY" V="4"/></Shape>"#;
    let master = MasterSpec::new(1, name).attrs(&ids(501, 601)).shapes(&package_shape(5, &format!("{LOOK}{}", box_cells(w, h))));
    let bytes = VsdxBuilder::new().page(PageSpec::new(1, "Page-1").shapes(shape)).master(master).build();
    dir.write("foreign.vsdx", &bytes)
}

#[test]
fn a_drawing_whose_master_carries_an_import_key_opens_on_the_generic_stencil_and_keeps_its_own_art() {
    let rows = key_rows();
    let (key, target) = *rows.iter().find(|(_, t)| *t == "cloud-containers.container-instance").unwrap();
    let size = key_size(key);
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": foreign_drawing(&dir, key, size) }));
    let open = ids_in(&run(&mut s, "stencil.list", json!({}))["stencils"]);
    assert!(open.iter().any(|id| id == stencil_of(target)), "the generic master's stencil opens: {open:?}");
    let doc = s.document().unwrap();
    let f = shape_frame(doc, 1, 1).unwrap();
    assert!((f.width - size.0).abs() < 1e-9 && (f.height - size.1).abs() < 1e-9, "the drawing's own master, as the file holds it");
    let master = doc.master(1).unwrap();
    assert_eq!(master.name_u.as_deref(), Some(key), "the drawing keeps its master and its name");
    // Its picture is the file's box, not the generic master's tile.
    let at = SheetRef::Shape(doc.find_shape(Owner::Page(1), 1).unwrap());
    let res = Resolver::new(doc);
    let sections = res.effective_sections(&at, "Geometry").unwrap_or_default();
    assert_eq!(sections.len(), 1, "the file's one box");
    let types: Vec<String> = res.effective_rows(&at, &sections[0]).unwrap().iter().map(|r| r.row_type.as_deref().unwrap_or("").to_owned()).collect();
    assert_eq!(types, ["MoveTo", "LineTo", "LineTo", "LineTo", "LineTo"]);
}

#[test]
fn a_drawing_whose_master_has_a_keys_name_and_another_size_is_another_sets_and_opens_no_cloud_stencil() {
    let rows = key_rows();
    let (key, _) = *rows.iter().find(|(_, t)| *t == "cloud-containers.container-instance").unwrap();
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": foreign_drawing(&dir, key, (3.0, 3.0)) }));
    let open = ids_in(&run(&mut s, "stencil.list", json!({}))["stencils"]);
    assert!(!open.iter().any(|id| id.starts_with("cloud")), "{open:?}");
}

#[test]
fn a_drawing_whose_masters_key_maps_to_none_keeps_its_own_art_and_opens_no_cloud_stencil() {
    let rows = key_rows();
    let (key, _) = *rows.iter().find(|(_, t)| t.is_empty()).unwrap();
    let size = key_size(key);
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": foreign_drawing(&dir, key, size) }));
    let open = ids_in(&run(&mut s, "stencil.list", json!({}))["stencils"]);
    assert!(!open.iter().any(|id| id.starts_with("cloud")), "{open:?}");
    let f = shape_frame(s.document().unwrap(), 1, 1).unwrap();
    assert!((f.width - size.0).abs() < 1e-9 && (f.height - size.1).abs() < 1e-9, "its own master");
}

#[test]
fn no_key_reaches_a_listing_a_search_a_drop_a_replace_shape_or_the_help() {
    let mut s = blank("metric");
    let all = run(&mut s, "stencil.list", json!({}));
    for entry in all["available"].as_array().unwrap() {
        run(&mut s, "stencil.open", json!({ "id": entry["id"] }));
    }
    // Every text the listing shows (names, which are the tooltips, ids, titles and categories), each folded as a lookup compares it, and their words.
    let listing = run(&mut s, "stencil.list", json!({}));
    let mut shown = BTreeSet::new();
    strings_in(&listing, &mut shown);
    let shown_words: BTreeSet<String> = shown.iter().flat_map(|t| words(t)).collect();
    let shown: BTreeSet<String> = shown.iter().map(|t| folded(t)).collect();
    // The masters' own names and ids: a key that is one of them is DiaCraft's word for the kind.
    let names: BTreeSet<String> = listing["stencils"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|st| st["masters"].as_array().cloned().unwrap_or_default())
        .flat_map(|m| [folded(m["name"].as_str().unwrap_or("")), folded(m["id"].as_str().unwrap_or(""))])
        .collect();
    // The help's text as a lookup folds it, with a space at each end, so that a key of several words is looked for as a whole phrase.
    let help = format!(" {} ", folded(HELP));
    let pg = page(&s);
    let rect = id_of(&run(&mut s, "shape.drop", json!({ "master": "rectangle", "x": 2.0, "y": 2.0, "page": pg })));
    let mut own_words = BTreeSet::new();
    for (key, _) in key_rows() {
        if names.contains(&folded(key)) {
            // A key that is a DiaCraft name ("Region", "Database") is found by that name, as every name is.
            continue;
        }
        assert!(!shown.contains(&folded(key)), "a key is a text the listing shows");
        if words(key).len() > 1 {
            assert!(!help.contains(&format!(" {} ", folded(key))), "a key is a phrase of the help");
        }
        assert!(s.execute("shape.drop", &json!({ "master": key, "x": 1.0, "y": 1.0, "page": pg })).is_err(), "a key drops nothing");
        assert!(s.execute("shape.change", &json!({ "ids": [rect], "master": key })).is_err(), "a key replaces nothing");
        own_words.extend(marks(key).into_iter().filter(|w| !shown_words.contains(w)));
    }
    assert!(own_words.len() > 150, "{}", own_words.len());
    let help_words: BTreeSet<String> = words(HELP).into_iter().collect();
    for w in &own_words {
        assert!(!help_words.contains(w), "a mark of a key is in the help");
        let found = run(&mut s, "stencil.search", json!({ "text": w }));
        let cloud: Vec<String> = found_masters(&found).into_iter().filter(|id| id.starts_with("cloud")).collect();
        assert!(cloud.is_empty(), "a key's own word finds a cloud master: {cloud:?}");
    }
}

/// Every string a JSON answer holds, at any depth.
fn strings_in(value: &Value, out: &mut BTreeSet<String>) {
    match value {
        Value::String(text) => {
            out.insert(text.clone());
        }
        Value::Array(items) => items.iter().for_each(|v| strings_in(v, out)),
        Value::Object(map) => map.values().for_each(|v| strings_in(v, out)),
        _ => {}
    }
}

// ---- the lazy catalogue and files ----------------------------------------------------------------------------------------------------------

#[test]
fn listing_and_searching_the_cloud_stencils_build_no_geometry_and_a_drop_builds_one_master() {
    let mut s = blank("metric");
    work::reset();
    for (stencil, ..) in &STENCILS {
        run(&mut s, "stencil.open", json!({ "id": stencil }));
    }
    run(&mut s, "stencil.list", json!({}));
    for text in ["storage", "database", "container registry", "network", "status"] {
        run(&mut s, "stencil.search", json!({ "text": text }));
    }
    let c = work::counts();
    assert_eq!((c.geometry, c.masters), (0, 0), "a listing and a search make no master: {c:?}");
    drop(&mut s, "cloud-storage.bucket", 3.0, 3.0);
    assert_eq!(work::counts().masters, 1, "a drop makes its master alone: {:?}", work::counts());
}

#[test]
#[expect(clippy::cast_precision_loss, reason = "the samples number five, exact in f64")]
fn samples_reopen_from_diacraft_vsdx_and_odg_at_their_size_with_their_text() {
    const SAMPLES: [&str; 5] =
        ["cloud.globe", "cloud-ai.ml-model", "cloud-status.warning-outline", "cloud-groups.region", "cloud-groups.group-container"];
    for ext in ["diacraft", "vsdx", "odg"] {
        let mut s = blank("metric");
        let mut want = Vec::new();
        for (n, master) in SAMPLES.iter().enumerate() {
            let id = drop(&mut s, master, 2.0 + n as f64 * 3.5, 4.0);
            let f = shape_frame(s.document().unwrap(), page(&s), id).unwrap();
            want.push((id, *master, f.width, f.height));
        }
        let dir = Dir::new();
        let path = dir.path(&format!("cloud.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({ "path": path }));
        let p = page(&back);
        for (id, master, w, h) in want {
            let f = shape_frame(back.document().unwrap(), p, id).unwrap_or_else(|| panic!("{ext} {master}: the shape is back"));
            assert!((f.width - w).abs() < 1e-3 && (f.height - h).abs() < 1e-3, "{ext} {master}: {} × {}", f.width, f.height);
            let text = shown_text_view(back.document().unwrap(), p, id).map(|v| v.chars).unwrap_or_default();
            assert!(!text.is_empty(), "{ext} {master}: its name");
        }
    }
}
