//! The tests of the Drawing Aids stencils: the inventory and the units (SV1, SV2 of each spec), every master's M20 vectors, every declared menu row run once, and the round trips of a drop.
//! The behaviours' own tests (dimensions, title blocks, patterns, icon sets) are in `tests/`. Every test drives the public commands.

mod behaviour;
mod vectors;

use std::collections::BTreeMap;
use std::sync::LazyLock;

use diacraft_doc::{CellAddr, Owner, Resolver, SheetRef};
use serde_json::{Value, json};
use vectors::VECTORS;

use crate::Session;
use crate::stencil::flowchart::b01_tests::every_item;

const TABLE: &str = include_str!("tests.tsv");

const MM_PER_INCH: f64 = 25.4;
/// The masters that take the page's size (S-R8).
pub(super) const PAGE_SIZED: [&str; 3] = ["title-blocks.zones-4", "title-blocks.zones-8", "title-blocks.frame"];
/// Where a test drops a shape: its centre, in page inches.
pub(super) const AT: (f64, f64) = (4.0, 5.0);

/// The ten stencils of the specs in the order the family lists them, their titles and how many masters each shows.
static STENCILS: LazyLock<Vec<(&'static str, &'static str, usize)>> = LazyLock::new(|| {
    rows("stencils", 10).iter().map(|row| (leak(row.get("stencil")), leak(row.get("title")), usize::try_from(row.i64("count")).unwrap())).collect()
});

/// The 26 names Dimensioning - Architectural lists, in its file's order (the names and the order of the engineering file).
pub(super) static ARCHITECTURAL: LazyLock<Vec<(&'static str, &'static str)>> =
    LazyLock::new(|| rows("architectural", 26).iter().map(|row| (leak(row.get("master")), leak(row.get("name")))).collect());

/// A master's vector that DiaCraft does not meet, with the reason (each is a named difference, not a slip).
static DIFFERENCES: LazyLock<Vec<(&'static str, &'static str)>> =
    LazyLock::new(|| rows("differences", 5).iter().map(|row| (leak(row.get("master")), leak(row.get("what")))).collect());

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

fn rows(case: &str, count: usize) -> Vec<diacraft_testkit_base::tsv::Row> {
    let rows: Vec<_> = diacraft_testkit_base::tsv::rows(TABLE).into_iter().filter(|row| row.get("case") == case).collect();
    assert_eq!(rows.len(), count, "{case}");
    rows
}

fn leak(text: &str) -> &'static str {
    Box::leak(text.to_owned().into_boxed_str())
}

pub(super) fn run(s: &mut Session, id: &str, params: Value) -> Value {
    s.execute(id, &params).unwrap_or_else(|e| panic!("{id} {params}: {e}"))
}

/// A blank drawing in `units`.
pub(super) fn drawing(units: &str) -> Session {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({"units": units}));
    s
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
    items["items"].as_array().unwrap().iter().map(|i| i["label"].as_str().unwrap().to_owned()).collect()
}

/// The menu label a vector names: the tester wrote the ampersand of Precision & Units... as a second space.
fn label_of(vector: &str) -> String {
    vector.replace("Precision  Units...", "Precision & Units...")
}

/// What differs between a drop of the master and its vectors, in words.
fn differences(v: &Vector) -> Vec<String> {
    let mut s = drawing("metric");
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
        if got.len() != count || got.first().map(String::as_str) != Some(label_of(first).as_str()) {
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
    assert_eq!(DIFFERENCES.len(), 5);
    let wrong: Vec<String> = VECTORS.iter().flat_map(differences).collect();
    assert!(wrong.is_empty(), "{} differences:\n{}", wrong.len(), wrong.join("\n"));
}

/// The masters a stencil lists, in order: id and name.
pub(super) fn listing(s: &mut Session, stencil: &str) -> Vec<(String, String)> {
    run(s, "stencil.open", json!({"id": stencil}));
    let answer = run(s, "stencil.list", json!({}));
    let found = answer["stencils"].as_array().unwrap().iter().find(|e| e["id"] == stencil).unwrap_or_else(|| panic!("{stencil} is not listed"));
    found["masters"].as_array().unwrap().iter().map(|m| (m["id"].as_str().unwrap().to_owned(), m["name"].as_str().unwrap().to_owned())).collect()
}

#[test]
fn sv1_each_stencil_lists_its_specs_masters_in_order_under_drawing_aids() {
    assert_eq!(STENCILS.len(), 10);
    let mut want: BTreeMap<&str, Vec<(String, String)>> = BTreeMap::new();
    for v in VECTORS.iter().filter(|v| !v.hidden) {
        want.entry(v.stencil).or_default().push((v.id.to_owned(), v.name.to_owned()));
    }
    let mut s = drawing("metric");
    let mut wrong = Vec::new();
    for (stencil, title, count) in STENCILS.iter().copied() {
        let listed = listing(&mut s, stencil);
        if listed.len() != count || Some(&listed) != want.get(stencil) {
            wrong.push(format!("{stencil}: {listed:?}"));
        }
        let spec = crate::stencil::builtin_stencil(stencil).unwrap();
        assert_eq!(spec.name, title);
        assert_eq!(spec.folder.id, "drawing-aids", "{stencil}'s folder");
        assert_eq!(spec.category(), "Drawing Aids", "{stencil}'s category");
        assert_eq!(spec.shown_masters(), count, "{stencil}: the shown masters");
    }
    assert_eq!(VECTORS.len(), 280, "the ten specs hold 280 masters");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn sv1_dimensioning_architectural_lists_its_26_names_in_its_files_order() {
    assert_eq!(ARCHITECTURAL.len(), 26);
    let mut s = drawing("us");
    let listed = listing(&mut s, "dimensioning-architectural");
    let want: Vec<(String, String)> = ARCHITECTURAL.iter().map(|(id, name)| ((*id).to_owned(), (*name).to_owned())).collect();
    assert_eq!(listed, want);
    let spec = crate::stencil::builtin_stencil("dimensioning-architectural").unwrap();
    assert_eq!(spec.name, "Dimensioning - Architectural");
    assert_eq!(spec.category(), "Drawing Aids");
    // Each name maps to the master it lists, as a drawing of the reference's US file opens.
    for (id, name) in ARCHITECTURAL.iter().copied() {
        assert_eq!(crate::stencil::find_master_in(spec, name).map(|m| m.id), Some(id), "{name}");
    }
    // Its own two are definitions of its own: another identity than the engineering masters of the same name.
    for own in ["horizontal-baseline", "room-measure"] {
        let arch = crate::stencil::find_master(&format!("dimensioning-architectural.{own}")).unwrap();
        let eng = crate::stencil::find_master(&format!("dimensioning-engineering.{own}")).unwrap();
        assert_ne!(arch.guid(), eng.guid(), "{own}");
    }
}

#[test]
fn sv1_a_search_finds_each_master_by_its_name_and_its_import_key_maps_to_it() {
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
fn sv2_a_us_drawing_drops_a_master_at_its_us_size_where_one_is_known_and_else_at_its_metric_size() {
    let mut wrong = Vec::new();
    for v in VECTORS.iter().filter(|v| v.size_mm.is_some()) {
        let mut s = drawing("us");
        let id = drop_at(&mut s, v.id, AT);
        let spec = crate::stencil::find_master(v.id).unwrap();
        let want = match spec.catalog().map(|c| c.sizes) {
            // The page-sized masters take the page's size (S-R8): US Letter.
            _ if PAGE_SIZED.contains(&v.id) => (8.5, 11.0),
            Some(crate::stencil::meta::Sizes::Variants { us, .. }) => (us.width, us.height),
            _ => v.size_mm.map(|(w, h)| (w / MM_PER_INCH, h / MM_PER_INCH)).unwrap(),
        };
        let got = (cell(&s, id, "Width"), cell(&s, id, "Height"));
        if (got.0 - want.0).abs() > 1e-6 || (got.1 - want.1).abs() > 1e-6 {
            wrong.push(format!("{}: {got:?} for {want:?}", v.id));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The probe of the formulas the dimensions read (kept as a check of the calc functions they rely on).
#[test]
fn the_page_unit_formula_reads_the_drawing_unit_of_the_page() {
    for (units, scale, want) in [("metric", None, 6.0), ("us", None, 3.0), ("us", Some((0.25, "in", 1.0, "ft")), 10.0)] {
        let mut s = drawing(units);
        if let Some((paper, pu, drawing, du)) = scale {
            run(&mut s, "page.scale", json!({"paper": paper, "paper_unit": pu, "drawing": drawing, "drawing_unit": du}));
        }
        let id = drop_at(&mut s, "dimensioning-engineering.room-measure", AT);
        let page_unit = run(&mut s, "sheet.evaluate", json!({"id": id, "page": 1, "formula": "User.PageUnit"}));
        let got = page_unit["value"].as_f64();
        let mut shown = Vec::new();
        for formula in [
            "Width/(1 in)",
            "\"\"&(Width/1 in)",
            "\"\"&(ThePage!PageWidth/(1 in))",
            "\"\"&ThePage!PageWidth",
            "FORMAT(ThePage!PageWidth,\"0.00\")",
            "FORMAT(ThePage!PageWidth/(1 in),\"0.00\")",
            "\"\"&INT(ThePage!PageWidth/(1 in))",
            "\"\"&INT(Width)",
            "User.WidthText",
            "User.Unit",
            "User.PageUnit",
            "Prop.Shp_text",
            "User.WidthText&\" X \"&User.HeightText",
        ] {
            let got = run(&mut s, "sheet.evaluate", json!({"id": id, "page": 1, "formula": formula}));
            shown.push(format!("{formula} => {} {} {}", got["shown"], got["unit"], got["error"]));
        }
        eprintln!("PROBE {units} {scale:?} shows {:?}\n{}", super::dims::tests::shown(&s, id), shown.join("\n"));
        let shown = shown.join(" | ");
        assert_eq!(got, Some(want), "{units} {scale:?}: {shown}");
    }
}

/// Every row a master declares an effect for runs once through `shape.run_action`, as one undo step or none (a dialog opener, a write that changes nothing).
#[test]
fn every_declared_menu_row_runs_once_in_one_undo_step() {
    let mut wrong = Vec::new();
    let mut ran = 0;
    for v in &VECTORS {
        let mut s = drawing("metric");
        let id = drop_at(&mut s, v.id, AT);
        let items = run(&mut s, "shape.actions", json!({"id": id, "page": 1}));
        for item in every_item(&items) {
            let (Some(row), Some(effect)) = (item["row"].as_str(), item["effect"].as_str()) else { continue };
            if item["disabled"].as_bool() == Some(true) {
                continue;
            }
            let before = s.history().map_or(0, |h| h.undo_len());
            match s.execute("shape.run_action", &json!({"id": id, "page": 1, "row": row})) {
                Ok(answer) => {
                    ran += 1;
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
    assert!(ran > 60, "{ran} rows ran");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
