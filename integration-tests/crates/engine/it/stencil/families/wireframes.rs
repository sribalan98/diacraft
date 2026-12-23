//! The wireframe stencils (`/`: Dialogs, Toolbars, Controls and the ten Wireframe stencils of web and mobile screens) reached through the commands a
//! person and a program use: `stencil.list`, `stencil.open`, `stencil.search`, `stencil.quick`, `shape.drop`, `shape.actions`, `shape.run_action`, `shapedata.list` and the saves. Each spec's
//! inventory (SV1), units (SV2) and every master's M20 vectors are checked against the numbers the specs give (`wireframes/vectors.rs`), never against DiaCraft's own tables.

mod behaviour;
mod vectors;

use std::collections::BTreeMap;

use diacraft_doc::{Document, Owner};
use diacraft_engine::Session;
use diacraft_engine::draw::{connection_points, shape_frame, shown_text_view};
use serde_json::{Value, json};
use vectors::{VECTORS, Want};

/// The stencils, their title, folder and count of masters (each spec's).
pub(crate) const STENCILS: [(&str, &str, &str, usize); 13] = [
    ("ui-dialogs", "Dialogs", "Software", 18),
    ("ui-toolbars", "Toolbars", "Software", 19),
    ("ui-controls", "Controls", "Software", 16),
    ("wireframe-web-containers", "Web Containers", "Wireframe", 15),
    ("wireframe-web-controls", "Web Controls", "Wireframe", 20),
    ("wireframe-web-media", "Web Media", "Wireframe", 12),
    ("wireframe-web-navigation", "Web Navigation", "Wireframe", 12),
    ("wireframe-web-text-and-annotations", "Web Text and Annotations", "Wireframe", 17),
    ("wireframe-mobile-cards-and-containers", "Mobile Cards and Containers", "Wireframe", 22),
    ("wireframe-mobile-controls", "Mobile Controls", "Wireframe", 20),
    ("wireframe-mobile-media", "Mobile Media", "Wireframe", 13),
    ("wireframe-mobile-navigation", "Mobile Navigation", "Wireframe", 15),
    ("wireframe-mobile-text-and-annotations", "Mobile Text and Annotations", "Wireframe", 19),
];

/// The vectors DiaCraft holds to something else, each with what it does instead (the report's gaps): the Alert Box's two menu rows have no label (M11), so no item of its menu stands for
/// them where the vector names two empty items.
const DIFFERS: [(&str, Want); 1] = [("WC", Want::Menu(&[]))];

pub(crate) fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

/// A blank drawing of `units` (`us` or `metric`), whose page is unscaled.
pub(crate) fn blank(units: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": units }));
    s
}

pub(crate) fn page(s: &Session) -> u32 {
    s.document().unwrap().pages.iter().find(|p| !p.background).unwrap().id
}

pub(crate) fn id_of(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap_or_else(|| panic!("{answer}"))).unwrap()
}

/// Drops master `master` of `stencil` at `(x, y)` by program and gives its id.
pub(crate) fn drop(s: &mut Session, stencil: &str, master: &str, x: f64, y: f64) -> u32 {
    let page = page(s);
    id_of(&run(s, "shape.drop", json!({ "stencil": stencil, "master": master, "x": x, "y": y, "page": page })))
}

pub(crate) fn stencil_of(master: &str) -> &str {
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
pub(crate) fn cell(doc: &Document, page: u32, id: u32, name: &str) -> Option<f64> {
    let at = doc.find_shape(Owner::Page(page), id)?;
    let res = diacraft_doc::Resolver::new(doc);
    res.resolve(&diacraft_doc::SheetRef::Shape(at), &diacraft_doc::CellAddr::direct(name))?.value.cell?.value.as_ref()?.number()
}

/// The names of the layers the shape is on.
fn layers_of(doc: &Document, page: u32, id: u32) -> Vec<String> {
    let lists = diacraft_engine::draw::layers::lists_of(doc, page, &[id]).unwrap();
    let layers = diacraft_engine::draw::layers::read_layers(doc, page).unwrap();
    lists[0].iter().filter_map(|ix| layers.iter().find(|l| l.ix == *ix).map(|l| l.name.clone())).collect()
}

/// The shape that holds a shape's words: itself, or a group's last member, to which the group sends typing.
pub(crate) fn holder(doc: &Document, page: u32, id: u32) -> u32 {
    let shape = doc.find_shape(Owner::Page(page), id).and_then(|at| doc.shape(&at)).unwrap();
    shape.children.iter().next_back().map_or(id, |member| member.id)
}

/// The shape's text and its size in points.
pub(crate) fn words(doc: &Document, page: u32, id: u32) -> (String, Option<f64>) {
    let id = holder(doc, page, id);
    let view = shown_text_view(doc, page, id).unwrap();
    let at = doc.find_shape(Owner::Page(page), id).unwrap();
    let res = diacraft_doc::Resolver::new(doc);
    let addr = diacraft_doc::CellAddr::in_row("Character", None, diacraft_doc::RowKey::Ix(0), "Size");
    let size =
        res.resolve(&diacraft_doc::SheetRef::Shape(at), &addr).and_then(|r| r.value.cell?.value.as_ref()?.number()).map(|inches| inches * 72.0);
    (view.chars, size)
}

// ---- SV1: the inventory --------------------------------------------------------------------------------------------------------------------

/// The spec's master ids in DiaCraft's order, as each spec's R4 table lists them (transcribed with the vectors' master ids, which run in that order).
fn spec_order(stencil: &str) -> Vec<&'static str> {
    let mut out: Vec<&str> = Vec::new();
    for (_, master, _) in VECTORS.iter() {
        if stencil_of(master) == stencil && !out.contains(master) {
            out.push(master);
        }
    }
    out
}

#[test]
fn sv1_each_stencil_lists_the_specs_masters_in_order_closed_in_a_new_session() {
    let mut s = blank("metric");
    let listed = run(&mut s, "stencil.list", json!({}));
    for (stencil, title, folder, count) in STENCILS {
        let entry = listed["available"].as_array().unwrap().iter().find(|e| e["id"] == stencil).unwrap_or_else(|| panic!("{stencil}: {listed}"));
        assert_eq!(entry["name"], title, "{stencil}");
        assert_eq!(entry["category"], "Software and Database", "{stencil}");
        let path: Vec<&str> = entry["category_path"].as_array().unwrap().iter().filter_map(|f| f["name"].as_str()).collect();
        assert_eq!(path, ["Software and Database", folder], "{stencil}: {entry}");
        assert!(!ids(&listed["stencils"]).iter().any(|id| id == stencil), "{stencil}: closed in a new session");
        let opened = opened(&mut s, stencil);
        let masters = ids(&opened["masters"]);
        assert_eq!(masters.len(), count, "{stencil}: {masters:?}");
        let order = spec_order(stencil);
        assert_eq!(masters, order.iter().map(|m| (*m).to_owned()).collect::<Vec<_>>(), "{stencil}: DiaCraft's order");
    }
}

#[test]
fn sv1_search_finds_each_master_by_its_name() {
    let mut s = blank("metric");
    for (stencil, ..) in STENCILS {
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
fn sv1_the_quick_shapes_are_the_references_above_its_divider_or_every_master() {
    let mut s = blank("metric");
    for (stencil, want) in [
        ("ui-dialogs", vec!["ui-dialogs.dialog-form", "ui-dialogs.application-form", "ui-dialogs.panel", "ui-dialogs.dialog-button"]),
        (
            "ui-toolbars",
            vec![
                "ui-toolbars.menu-bar",
                "ui-toolbars.menu-bar-item",
                "ui-toolbars.drop-down-menu",
                "ui-toolbars.menu-item",
                "ui-toolbars.menu-item-separator",
            ],
        ),
        ("ui-controls", vec!["ui-controls.label", "ui-controls.text-box", "ui-controls.hyperlink", "ui-controls.button"]),
    ] {
        let quick = run(&mut s, "stencil.quick", json!({ "stencil": stencil }));
        assert_eq!(ids(&quick["stencils"][0]["masters"]), want, "{stencil}: {quick}");
    }
    for (stencil, _, folder, count) in STENCILS {
        if folder != "Wireframe" {
            continue;
        }
        let quick = run(&mut s, "stencil.quick", json!({ "stencil": stencil }));
        assert_eq!(ids(&quick["stencils"][0]["masters"]), spec_order(stencil), "{stencil}: every master ({count})");
    }
}

// ---- SV2: the units ---------------------------------------------------------------------------------------------------------------------

#[test]
fn sv2_every_master_drops_at_its_metric_size_on_a_us_page_and_a_metric_page() {
    // No spec records a US size: a US page takes the metric file's size (each spec's R5).
    for (stencil, ..) in STENCILS {
        for master in spec_order(stencil) {
            let mut sizes = Vec::new();
            for units in ["us", "metric"] {
                let mut s = blank(units);
                let id = drop(&mut s, stencil, master, 4.0, 4.0);
                let doc = s.document().unwrap();
                let p = page(&s);
                sizes.push((cell(doc, p, id, "Width").unwrap(), cell(doc, p, id, "Height").unwrap()));
            }
            assert!((sizes[0].0 - sizes[1].0).abs() < 1e-9 && (sizes[0].1 - sizes[1].1).abs() < 1e-9, "{master}: {sizes:?}");
        }
    }
}

// ---- the M20 vectors --------------------------------------------------------------------------------------------------------------------

/// The shape `id`'s frame on the page, unturned: its width and height in inches.
fn size(doc: &Document, page: u32, id: u32) -> (f64, f64) {
    let f = shape_frame(doc, page, id).unwrap();
    (f.width, f.height)
}

/// Checks one vector on a fresh metric drop, and says what is wrong.
fn check(vector: &str, master: &str, want: Want) -> Option<String> {
    let mut s = blank("metric");
    let id = drop(&mut s, stencil_of(master), master, 4.0, 4.0);
    let p = page(&s);
    let doc = s.document().unwrap().clone();
    let near = |a: f64, b: f64, slack: f64| (a - b).abs() <= slack;
    match want {
        Want::Size(w, h) => {
            let (gw, gh) = size(&doc, p, id);
            (!(near(gw, w, 6e-4) && near(gh, h, 6e-4))).then(|| format!("{gw:.4} × {gh:.4} in"))
        }
        Want::Cells(w, h) => {
            let (gw, gh) = (cell(&doc, p, id, "Width").unwrap_or(f64::NAN), cell(&doc, p, id, "Height").unwrap_or(f64::NAN));
            (!(near(gw, w, 6e-4) && near(gh, h, 6e-4))).then(|| format!("Width {gw:.4}, Height {gh:.4}"))
        }
        Want::Points(n, places, ends) => {
            let points = connection_points(&doc, p, id);
            if points.len() != n {
                return Some(format!("{} points", points.len()));
            }
            let f = shape_frame(&doc, p, id).unwrap();
            let share = |pt: &diacraft_engine::draw::ConnectionPoint| {
                ((pt.x - (f.pin_x - f.width / 2.0)) / f.width, (pt.y - (f.pin_y - f.height / 2.0)) / f.height)
            };
            let close = |a: (f64, f64), b: (f64, f64)| near(a.0, b.0, 2e-3) && near(a.1, b.1, 2e-3);
            let got: Vec<(f64, f64)> = points.iter().map(share).collect();
            if !places.is_empty() && !got.iter().zip(places).all(|(a, b)| close(*a, *b)) {
                return Some(format!("points at {got:?}"));
            }
            if let Some((first, last)) = ends
                && !(close(got[0], first) && close(got[got.len() - 1], last))
            {
                return Some(format!("first {:?}, last {:?}", got[0], got[got.len() - 1]));
            }
            None
        }
        Want::Data(labels) => {
            let listed = run(&mut s, "shapedata.list", json!({ "id": id, "hidden": true }));
            let got: Vec<&str> = listed["fields"].as_array().unwrap().iter().filter_map(|f| f["label"].as_str()).collect();
            (got != labels).then(|| format!("rows {got:?}"))
        }
        Want::Menu(items) => {
            let menu = run(&mut s, "shape.actions", json!({ "id": id }));
            // The items of a flyout stand under the item that opens it: the menu's own items are the others.
            let flyout = |row: &str| {
                let addr = diacraft_doc::CellAddr::in_row("Actions", None, diacraft_doc::RowKey::name(row), "FlyoutChild");
                let at = doc.find_shape(Owner::Page(p), id).unwrap();
                diacraft_doc::Resolver::new(&doc)
                    .resolve(&diacraft_doc::SheetRef::Shape(at), &addr)
                    .and_then(|r| r.value.cell?.value.as_ref()?.number())
                    .is_some_and(|n| n != 0.0)
            };
            let got: Vec<&str> = menu["items"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|i| !flyout(i["row"].as_str().unwrap_or("")))
                .filter_map(|i| i["label"].as_str())
                .collect();
            // The shape's own items, in that order, and nothing else (a connector's menu adds the application's items after them).
            let own: Vec<&str> = got.iter().take(items.len()).copied().collect();
            let connector = diacraft_engine::stencil::find_master(master).is_some_and(|m| m.is_connector());
            (own != items || (got.len() > items.len() && !connector)).then(|| format!("items {got:?}"))
        }
        Want::Text(text, pt) => {
            let (got, size) = words(&doc, p, id);
            (got != text || !size.is_some_and(|z| near(z, pt, 1e-6))).then(|| format!("text {got:?} in {size:?} pt"))
        }
        Want::Layers(want) => {
            let got = layers_of(&doc, p, id);
            (!want.iter().all(|l| got.iter().any(|g| g == l))).then(|| format!("layers {got:?}"))
        }
    }
    .map(|bad| format!("{vector} ({master}): {bad}"))
}

/// Runs every vector of one kind and gathers what is wrong: a vector of [`DIFFERS`] is held to what DiaCraft does instead.
fn vectors_of(kind: fn(&Want) -> bool) {
    let bad: Vec<String> = VECTORS
        .iter()
        .filter(|(_, _, w)| kind(w))
        .filter_map(|(v, m, w)| {
            let want = DIFFERS.iter().find(|(d, _)| d == v).map_or(*w, |(_, instead)| *instead);
            check(v, m, want)
        })
        .collect();
    assert!(bad.is_empty(), "{} vectors fail:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn m20_sizes() {
    vectors_of(|w| matches!(w, Want::Size(..)));
}

#[test]
fn m20_one_dimensional_cells() {
    vectors_of(|w| matches!(w, Want::Cells(..)));
}

#[test]
fn m20_connection_points() {
    vectors_of(|w| matches!(w, Want::Points(..)));
}

#[test]
fn m20_shape_data() {
    vectors_of(|w| matches!(w, Want::Data(..)));
}

#[test]
fn m20_menus() {
    vectors_of(|w| matches!(w, Want::Menu(..)));
}

#[test]
fn m20_text() {
    vectors_of(|w| matches!(w, Want::Text(..)));
}

#[test]
fn m20_layers() {
    vectors_of(|w| matches!(w, Want::Layers(..)));
}

#[test]
fn every_master_of_the_thirteen_specs_has_vectors() {
    let mut by_master: BTreeMap<&str, usize> = BTreeMap::new();
    for (_, master, _) in VECTORS.iter() {
        *by_master.entry(master).or_default() += 1;
    }
    assert_eq!(by_master.len(), STENCILS.iter().map(|s| s.3).sum::<usize>());
}
