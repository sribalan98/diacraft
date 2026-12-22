//! The six software icon and cursor stencils (`/`: Cursors, Common Icons and Web and Media Icons in the
//! Software folder; Common Icons, Web and Media Icons and Cursors and Gestures in the Wireframe folder) reached through the commands a person and a
//! program use: `stencil.list`, `stencil.open`, `stencil.quick`, `stencil.search`, `shape.drop`, `shape.actions`, `shape.run_action`,
//! `shape.controls`, `layer.list`, `edit.undo` and the saves. Each spec's inventory (SV1, the R4 tables), units (SV2) and every master's M20 vector
//! are checked against the numbers the specs give (`software_icons/vectors.rs`), never against DiaCraft's own tables.
#![deny(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss)]

mod vectors;

use std::collections::BTreeSet;

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SectionKey, ShapeType, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::{connection_points, shape_frame, shown_text_view};
use diacraft_engine::stencil::work;
use serde_json::{Value, json};

use crate::snapshot;
use crate::stencil::model::stencil_meta::every_item;
use crate::stencil::store::stencil_open::Dir;
use vectors::{KEYS, LAYERS, MENUS, POINTS, SIZES, STENCILS};

const MM: f64 = 25.4;

/// A master drawn from a Tabler icon and one of DiaCraft's own drawing (or a second mapped one), for each stencil.
const SAMPLES: [(&str, &str); 6] = [
    ("ui-cursors.select", "ui-cursors.tooltip"),
    ("ui-common-icons.add", "ui-common-icons.hard-drive"),
    ("ui-web-media-icons.home", "ui-web-media-icons.rss"),
    ("wireframe-common-icons.calendar", "wireframe-common-icons.wireless"),
    ("wireframe-web-media-icons.album", "wireframe-web-media-icons.webcam"),
    ("wireframe-cursors-gestures.swipe-left", "wireframe-cursors-gestures.pinch-and-zoom"),
];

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

/// Drops master `master` of `stencil` at `(x, y)` and gives its id.
fn drop(s: &mut Session, stencil: &str, master: &str, x: f64, y: f64) -> u32 {
    let page = page(s);
    id_of(&run(s, "shape.drop", json!({ "stencil": stencil, "master": master, "x": x, "y": y, "page": page })))
}

/// Drops `master` at the place `n` of a grid.
#[expect(clippy::cast_precision_loss, reason = "the sample masters are a small count, exact in f64")]
fn drop_at(s: &mut Session, master: &str, n: usize) -> u32 {
    drop(s, stencil_of(master), master, 0.5 + (n % 12) as f64 * 0.7, 0.5 + (n / 12) as f64 * 0.7)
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

/// A cell of the shape `id` on `page`, worked out (in inches for a length).
fn cell(doc: &Document, page: u32, id: u32, addr: &CellAddr) -> Option<f64> {
    let at = doc.find_shape(Owner::Page(page), id)?;
    Resolver::new(doc).resolve(&SheetRef::Shape(at), addr)?.value.cell?.value.as_ref()?.number()
}

/// The formula of a cell of the shape, as it holds it or inherits it.
fn formula(doc: &Document, page: u32, id: u32, addr: &CellAddr) -> Option<String> {
    let at = doc.find_shape(Owner::Page(page), id)?;
    let resolved = Resolver::new(doc).resolve(&SheetRef::Shape(at), addr)?;
    Some(resolved.value.cell?.formula.text()?.to_owned())
}

fn direct(doc: &Document, page: u32, id: u32, name: &str) -> f64 {
    cell(doc, page, id, &CellAddr::direct(name)).unwrap_or_else(|| panic!("{id}: no {name}"))
}

/// The `Geometry` sections of the shape, as it holds them or inherits them.
fn geometry(doc: &Document, page: u32, id: u32) -> Vec<SectionKey> {
    let at = doc.find_shape(Owner::Page(page), id).unwrap();
    Resolver::new(doc).effective_sections(&SheetRef::Shape(at), "Geometry").unwrap_or_default()
}

/// The row types of each `Geometry` section of the shape.
fn row_types(doc: &Document, page: u32, id: u32) -> Vec<Vec<String>> {
    let at = SheetRef::Shape(doc.find_shape(Owner::Page(page), id).unwrap());
    let res = Resolver::new(doc);
    geometry(doc, page, id)
        .iter()
        .map(|key| res.effective_rows(&at, key).unwrap().iter().map(|r| r.row_type.as_deref().unwrap_or("").to_owned()).collect())
        .collect()
}

/// Whether the master is drawn as a group of its own parts: the cursors and the Wireframe folder's masters; the Software folder's icons are one shape.
fn grouped(master: &str) -> bool {
    !matches!(stencil_of(master), "ui-common-icons" | "ui-web-media-icons")
}

/// The shapes that draw the picture of the dropped shape `id`: a group's members, else the shape itself.
fn drawn(doc: &Document, page: u32, id: u32) -> Vec<u32> {
    let shape = doc.shape(&doc.find_shape(Owner::Page(page), id).unwrap()).unwrap();
    if shape.kind == ShapeType::Group { shape.children.iter().map(|c| c.id).collect() } else { vec![id] }
}

/// The `LineColor` formulas the master of the dropped shape `id` draws its picture with: its own for one shape, its parts' for a group (an instance's
/// parts inherit theirs from the master's).
fn line_colours(doc: &Document, page: u32, id: u32) -> Vec<String> {
    let shape = doc.shape(&doc.find_shape(Owner::Page(page), id).unwrap()).unwrap();
    if shape.kind != ShapeType::Group {
        return vec![formula(doc, page, id, &CellAddr::direct("LineColor")).unwrap_or_default()];
    }
    let master = doc.master(shape.master.unwrap()).unwrap();
    let top = master.shapes.get(0).unwrap();
    top.children
        .iter()
        .map(|part| {
            part.sheet.cells.get(&diacraft_doc::CellName::new("LineColor")).and_then(|c| c.formula.text().map(str::to_owned)).unwrap_or_default()
        })
        .collect()
}

/// The `FlyoutChild` rows of the shape's own or master's `Actions` section: the items of a submenu.
fn flyout_rows(doc: &Document, page: u32, id: u32) -> BTreeSet<String> {
    let at = doc.find_shape(Owner::Page(page), id).unwrap();
    let sheet = SheetRef::Shape(at);
    let res = Resolver::new(doc);
    let mut out = BTreeSet::new();
    for key in res.effective_sections(&sheet, "Actions").unwrap_or_default() {
        for row in res.effective_rows(&sheet, &key).unwrap_or_default() {
            let addr = CellAddr::in_row("Actions", key.ix, row.key.clone(), "FlyoutChild");
            let on = res.resolve(&sheet, &addr).and_then(|r| r.value.cell?.value.as_ref()?.number()).is_some_and(|n| n != 0.0);
            if let (true, RowKey::Name(name)) = (on, &row.key) {
                out.insert(name.to_string());
            }
        }
    }
    out
}

/// The menu items of the shape, those of its submenus too: `(label, row, checked, enabled)`.
fn menu(s: &mut Session, id: u32) -> Vec<(String, String, bool, bool)> {
    let answer = run(s, "shape.actions", json!({ "id": id }));
    every_item(&answer)
        .iter()
        .map(|i| (i["label"].as_str().unwrap().to_owned(), i["row"].as_str().unwrap().to_owned(), i["checked"] == true, i["enabled"] == true))
        .collect()
}

/// The names of the layers the shape is on.
fn layers_of(s: &mut Session, id: u32) -> Vec<String> {
    let p = page(s);
    let listed = run(s, "layer.list", json!({ "page": p }));
    let doc = s.document().unwrap();
    let shape = doc.shape(&doc.find_shape(Owner::Page(p), id).unwrap()).unwrap();
    diacraft_engine::draw::layers::shape_layers(shape)
        .into_iter()
        .map(|ix| {
            let layer = listed["layers"].as_array().unwrap().iter().find(|l| l["id"] == ix).unwrap_or_else(|| panic!("layer {ix}: {listed}"));
            layer["name"].as_str().unwrap().to_owned()
        })
        .collect()
}

// ---- SV1: the inventory --------------------------------------------------------------------------------------------------------------------

#[test]
fn sv1_the_six_stencils_stand_closed_in_their_folders_with_the_specs_masters_in_order() {
    let mut s = blank("metric");
    let listed = run(&mut s, "stencil.list", json!({}));
    let mut total = 0;
    for (stencil, title, folder, order, _) in &STENCILS {
        let entry = listed["available"].as_array().unwrap().iter().find(|e| e["id"] == *stencil).unwrap_or_else(|| panic!("{stencil}: {listed}"));
        assert_eq!(entry["name"], *title, "{stencil}");
        assert_eq!(entry["category"], "Software and Database", "{stencil}");
        let path: Vec<&str> = entry["category_path"].as_array().unwrap().iter().filter_map(|f| f["id"].as_str()).collect();
        assert_eq!(path, ["software-database", folder], "{stencil}: {entry}");
        assert!(!ids(&listed["stencils"]).iter().any(|id| id == stencil), "{stencil}: closed in a new session");
        let opened = opened(&mut s, stencil);
        assert_eq!(ids(&opened["masters"]), *order, "{stencil}: DiaCraft's order");
        for m in opened["masters"].as_array().unwrap() {
            let (_, _, name, _) = KEYS.iter().find(|(_, id, ..)| m["id"] == *id).unwrap();
            assert_eq!(m["name"], *name, "{m}");
            assert_ne!(m["hidden"], true, "{m}: every master is shown");
        }
        total += order.len();
    }
    assert_eq!(total, 203, "the six specs' masters");
}

#[test]
fn sv1_the_quick_shapes_are_those_the_reference_shows_above_its_divider_and_the_first_four_where_it_showed_none() {
    let mut s = blank("metric");
    for (stencil, _, _, order, names) in &STENCILS {
        let quick = run(&mut s, "stencil.quick", json!({ "stencil": stencil }));
        let got: Vec<String> = ids(&quick["stencils"][0]["masters"]);
        let want: Vec<&str> = if names.is_empty() {
            order.iter().take(4).copied().collect()
        } else {
            names.iter().map(|n| KEYS.iter().find(|(r, id, name, _)| stencil_of(id) == *stencil && (r == n || name == n)).unwrap().1).collect()
        };
        assert_eq!(got, want, "{stencil}: {quick}");
    }
}

#[test]
fn sv1_search_finds_each_master_by_its_name_its_first_word_and_its_reference_name_while_it_is_closed() {
    let mut s = blank("metric");
    let mut bad = Vec::new();
    for (reference, id, name, word) in &KEYS {
        let stencil = stencil_of(id);
        for text in [*name, *word, *reference] {
            let found = run(&mut s, "stencil.search", json!({ "text": text }));
            let hit =
                found["results"].as_array().unwrap().iter().find(|g| g["id"] == stencil).is_some_and(|g| ids(&g["masters"]).iter().any(|m| m == id));
            if !hit {
                bad.push(format!("{text:?} does not find {id}"));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
#[expect(clippy::cast_precision_loss, reason = "the inventory's masters are a small count, exact in f64")]
fn sv1_a_drawing_that_names_the_reference_master_drops_diacrafts() {
    let mut s = blank("metric");
    for (n, (reference, id, name, _)) in KEYS.iter().enumerate() {
        let shape = drop(&mut s, stencil_of(id), reference, 0.5 + (n % 12) as f64 * 0.7, 0.5 + (n / 12) as f64 * 0.7);
        let doc = s.document().unwrap();
        let at = doc.find_shape(Owner::Page(page(&s)), shape).unwrap();
        let master = doc.shape(&at).unwrap().master.unwrap();
        assert_eq!(doc.master(master).unwrap().name.as_deref(), Some(*name), "{reference} is {id}");
    }
}

#[test]
fn sv1_no_listing_or_search_answer_shows_wi_fi_or_a_misspelt_name_and_the_old_names_find_the_masters() {
    let mut s = blank("metric");
    let old = ["Wi-Fi", "Permision", "Fast foward"];
    let shown = |v: &Value| v.to_string();
    for (stencil, ..) in &STENCILS {
        let entry = opened(&mut s, stencil);
        for word in old {
            assert!(!shown(&entry).contains(word), "{stencil} lists {word}");
        }
    }
    for (word, id, name) in [
        ("Wi-Fi", "wireframe-common-icons.wireless", "Wireless"),
        ("Permision", "wireframe-common-icons.permission", "Permission"),
        ("Fast foward", "ui-web-media-icons.fast-forward", "Fast forward"),
    ] {
        let found = run(&mut s, "stencil.search", json!({ "text": word }));
        let masters: Vec<&Value> = found["results"].as_array().unwrap().iter().flat_map(|g| g["masters"].as_array().unwrap()).collect();
        let hit = masters.iter().find(|m| m["id"] == id).unwrap_or_else(|| panic!("{word} finds {id}: {found}"));
        assert_eq!(hit["name"], name, "the old name finds the new one");
        // What the answer shows: the groups' and the masters' names (the answer also says what was searched for).
        let names: Vec<&str> = found["results"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|g| std::iter::once(&g["name"]).chain(g["masters"].as_array().unwrap().iter().map(|m| &m["name"])))
            .filter_map(Value::as_str)
            .collect();
        for word in old {
            assert!(!names.iter().any(|n| n.contains(word)), "the answer shows {word}: {names:?}");
        }
        let page = page(&s);
        let dropped = id_of(&run(&mut s, "shape.drop", json!({ "master": word, "x": 2.0, "y": 2.0, "page": page })));
        let doc = s.document().unwrap();
        let master = doc.shape(&doc.find_shape(Owner::Page(page), dropped).unwrap()).unwrap().master.unwrap();
        assert_eq!(doc.master(master).unwrap().name.as_deref(), Some(name), "a drawing's {word} is DiaCraft's {name}");
    }
}

#[test]
fn the_two_titles_that_repeat_across_the_folders_carry_their_folder_where_a_list_shows_none() {
    let mut s = blank("metric");
    let listed = run(&mut s, "stencil.list", json!({}));
    // The More Shapes menu shows the folders: the titles stay as they are.
    for id in ["ui-common-icons", "wireframe-common-icons"] {
        let entry = listed["available"].as_array().unwrap().iter().find(|e| e["id"] == id).unwrap();
        assert_eq!(entry["name"], "Common Icons", "{id}");
    }
    for (id, title) in [
        ("ui-common-icons", "Common Icons (Software)"),
        ("wireframe-common-icons", "Common Icons (Wireframe)"),
        ("ui-web-media-icons", "Web and Media Icons (Software)"),
        ("wireframe-web-media-icons", "Web and Media Icons (Wireframe)"),
        ("ui-cursors", "Cursors"),
        ("wireframe-cursors-gestures", "Cursors and Gestures"),
    ] {
        assert_eq!(opened(&mut s, id)["name"], title, "an open stencil is listed with no folder");
    }
    let found = run(&mut s, "stencil.search", json!({ "text": "Zoom in" }));
    let names: Vec<&str> = found["results"].as_array().unwrap().iter().filter_map(|g| g["name"].as_str()).collect();
    assert!(names.contains(&"Common Icons (Software)") && names.contains(&"Common Icons (Wireframe)"), "{names:?}");
}

// ---- SV2: the units --------------------------------------------------------------------------------------------------------------------

#[test]
fn sv2_with_no_us_size_known_each_master_drops_at_its_metric_size_in_a_us_drawing_too() {
    let mut bad = Vec::new();
    for units in ["us", "metric"] {
        let mut s = blank(units);
        for (n, (vector, master, w_mm, h_mm, w_in, h_in)) in SIZES.iter().enumerate() {
            let shape = drop_at(&mut s, master, n);
            let f = shape_frame(s.document().unwrap(), page(&s), shape).unwrap();
            let mm_ok = (f.width * MM - w_mm).abs() < 0.006 && (f.height * MM - h_mm).abs() < 0.006;
            let in_ok = (f.width - w_in).abs() < 0.0006 && (f.height - h_in).abs() < 0.0006;
            if !(mm_ok && in_ok) {
                bad.push(format!("{units} {vector} {master}: {:.4} × {:.4} in", f.width, f.height));
            }
        }
    }
    assert!(bad.is_empty(), "{} vectors fail:\n{}", bad.len(), bad.join("\n"));
}

// ---- the M20 vectors --------------------------------------------------------------------------------------------------------------------

#[test]
fn m20_each_master_has_the_points_its_spec_counts_where_it_puts_them() {
    let mut s = blank("metric");
    let mut bad = Vec::new();
    for (n, (vector, master, want)) in POINTS.iter().enumerate() {
        let id = drop_at(&mut s, master, n);
        let (doc, p) = (s.document().unwrap(), page(&s));
        let f = shape_frame(doc, p, id).unwrap();
        let share = |x: f64, y: f64| ((x - (f.pin_x - f.width / 2.0)) / f.width, (y - (f.pin_y - f.height / 2.0)) / f.height);
        let got: Vec<(f64, f64)> = connection_points(doc, p, id).iter().map(|pt| share(pt.x, pt.y)).collect();
        let near = |a: &(f64, f64), b: &(f64, f64)| (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6;
        if got.len() != want.len() || !got.iter().zip(want.iter()).all(|(a, b)| near(a, b)) {
            bad.push(format!("{vector} {master}: points at {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} vectors fail:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn m20_a_drop_of_a_wireframe_master_puts_it_on_its_stencils_layer() {
    let mut s = blank("metric");
    for (n, (vector, master, layer)) in LAYERS.iter().enumerate() {
        let id = drop_at(&mut s, master, n);
        assert_eq!(layers_of(&mut s, id), [*layer], "{vector} {master}");
    }
    // The Software folder's masters join no layer.
    for master in ["ui-cursors.select", "ui-common-icons.add", "ui-web-media-icons.home"] {
        let id = drop(&mut s, stencil_of(master), master, 9.0, 9.0);
        assert!(layers_of(&mut s, id).is_empty(), "{master}");
    }
}

#[test]
fn m20_a_right_click_shows_the_masters_own_items_in_order_with_the_kinds_of_pointer_in_a_submenu() {
    let mut s = blank("metric");
    for (vector, master, want) in &MENUS {
        let id = drop(&mut s, stencil_of(master), master, 3.0, 3.0);
        let flyout = flyout_rows(s.document().unwrap(), page(&s), id);
        let own: Vec<String> = menu(&mut s, id).into_iter().filter(|(_, row, ..)| !flyout.contains(row)).map(|(label, ..)| label).collect();
        assert_eq!(own, *want, "{vector} {master}");
    }
    // A cursor's submenu lists the fifteen kinds of pointer, its own ticked, each greyed (what they do is not known).
    for (master, kind) in [("ui-cursors.select", "Normal Select"), ("ui-cursors.busy", "Busy"), ("ui-cursors.link-select", "Link Select")] {
        let id = drop(&mut s, "ui-cursors", master, 4.0, 4.0);
        let flyout = flyout_rows(s.document().unwrap(), page(&s), id);
        let kinds: Vec<(String, bool, bool)> = menu(&mut s, id)
            .into_iter()
            .filter(|(_, row, ..)| flyout.contains(row))
            .map(|(label, _, checked, enabled)| (label, checked, enabled))
            .collect();
        assert_eq!(kinds.len(), 15, "{master}");
        assert_eq!(kinds.iter().filter(|(_, checked, _)| *checked).map(|(l, ..)| l.as_str()).collect::<Vec<_>>(), [kind], "{master}");
        assert!(kinds.iter().all(|(_, _, enabled)| !enabled), "{master}: the kinds are greyed");
    }
}

#[test]
fn reset_cursor_size_sets_a_resized_cursor_back_to_its_size_on_drop_in_one_undo_step_and_a_greyed_kind_changes_nothing() {
    let mut s = blank("metric");
    for master in ["ui-cursors.move", "ui-cursors.tooltip"] {
        let id = drop(&mut s, "ui-cursors", master, 3.0, 3.0);
        let p = page(&s);
        let before = shape_frame(s.document().unwrap(), p, id).unwrap();
        run(&mut s, "shape.size", json!({ "ids": [id], "width": before.width * 3.0, "height": before.height * 3.0 }));
        assert!(shape_frame(s.document().unwrap(), p, id).unwrap().width > before.width * 2.0, "{master}: resized");
        let reset = menu(&mut s, id).into_iter().find(|(l, ..)| l == "Reset Cursor Size").unwrap();
        assert!(reset.3, "{master}: Reset Cursor Size can be chosen");
        let steps = snapshot(&s).undo_steps;
        run(&mut s, "shape.run_action", json!({ "id": id, "row": reset.1 }));
        let after = shape_frame(s.document().unwrap(), p, id).unwrap();
        assert!((after.width - before.width).abs() < 1e-9 && (after.height - before.height).abs() < 1e-9, "{master}: {after:?}");
        assert_eq!(snapshot(&s).undo_steps, steps + 1, "{master}: one undo step");
        run(&mut s, "edit.undo", json!({}));
        assert!(shape_frame(s.document().unwrap(), p, id).unwrap().width > before.width * 2.0, "{master}: undone");
    }
    let id = drop(&mut s, "ui-cursors", "ui-cursors.select", 5.0, 5.0);
    let busy = menu(&mut s, id).into_iter().find(|(l, ..)| l == "Busy").unwrap();
    let before = snapshot(&s);
    let refused = s.execute("shape.run_action", &json!({ "id": id, "row": busy.1 })).unwrap_err().to_string();
    assert!(
        refused.contains("`Busy` cannot be chosen") && refused.contains("what it does is not yet known"),
        "a greyed kind is refused in words: {refused}"
    );
    let after = snapshot(&s);
    assert_eq!((after.undo_steps, after.document == before.document), (before.undo_steps, true));
}

#[test]
fn back_and_emoticon_show_their_two_styles_greyed_with_the_observed_one_ticked() {
    let mut s = blank("metric");
    for (master, items) in [
        ("wireframe-common-icons.back", [("Style 1", false), ("Style 2", true)]),
        ("wireframe-common-icons.emoticon", [("Smile", true), ("Frown", false)]),
    ] {
        let id = drop(&mut s, "wireframe-common-icons", master, 3.0, 3.0);
        let got: Vec<(String, bool, bool)> = menu(&mut s, id).into_iter().map(|(l, _, c, e)| (l, c, e)).collect();
        let want: Vec<(String, bool, bool)> = items.iter().map(|(l, c)| ((*l).to_owned(), *c, false)).collect();
        assert_eq!(got, want, "{master}");
    }
}

// ---- the picture, its line, locks and text ----------------------------------------------------------------------------------------------

#[test]
fn each_master_draws_its_picture_as_editable_relative_rows_inside_its_box_with_its_aspect_locked_and_no_text_on_drop() {
    let mut s = blank("metric");
    for (n, (_, master, ..)) in SIZES.iter().enumerate() {
        let id = drop_at(&mut s, master, n);
        let (doc, p) = (s.document().unwrap(), page(&s));
        let parts = drawn(doc, p, id);
        if grouped(master) {
            assert!(!parts.is_empty() && parts.len() <= 4 && parts != [id], "{master}: a group of its own parts, {parts:?}");
            assert!(geometry(doc, p, id).is_empty(), "{master}: the group draws nothing of its own");
        } else {
            assert_eq!(parts, [id], "{master}: one shape, as the reference's");
        }
        let (w, h) = (direct(doc, p, id, "Width"), direct(doc, p, id, "Height"));
        for part in parts {
            let types = row_types(doc, p, part);
            assert!(!types.is_empty() && types.len() <= 64, "{master}: {} sections", types.len());
            for (k, section) in types.iter().enumerate() {
                assert_eq!(section.first().map(String::as_str), Some("RelMoveTo"), "{master}");
                assert!(section.iter().all(|t| matches!(t.as_str(), "RelMoveTo" | "RelLineTo" | "RelCubBezTo")), "{master}: {section:?}");
                let key = &geometry(doc, p, part)[k];
                let no_fill = cell(doc, p, part, &CellAddr::in_section("Geometry", key.ix, "NoFill"));
                let no_line = cell(doc, p, part, &CellAddr::in_section("Geometry", key.ix, "NoLine"));
                // An outline, or a group's body: filled and drawn with no line.
                assert!(
                    no_fill == Some(1.0) || (grouped(master) && no_fill == Some(0.0) && no_line == Some(1.0)),
                    "{master}: {no_fill:?} {no_line:?}"
                );
            }
            if part != id {
                assert!(
                    (direct(doc, p, part, "Width") - w).abs() < 1e-9 && (direct(doc, p, part, "Height") - h).abs() < 1e-9,
                    "{master}: a part spans the group"
                );
            }
            let weight = direct(doc, p, part, "LineWeight");
            assert!(weight > 0.0 && weight < w.max(h) / 5.0, "{master}: the stroke is {weight} in");
            assert_eq!(direct(doc, p, part, "LineCap"), 0.0, "{master}: round ends");
        }
        assert_eq!(direct(doc, p, id, "LockAspect"), 1.0, "{master}: the aspect is kept");
        let shown = shown_text_view(doc, p, id).map(|v| v.chars).unwrap_or_default();
        assert!(shown.trim().is_empty(), "{master}: no text on drop, not {shown:?}");
    }
}

#[test]
fn a_mapped_and_an_own_master_of_each_stencil_keep_their_size_points_theme_colour_and_aspect() {
    for (mapped, own) in SAMPLES {
        for master in [mapped, own] {
            let mut s = blank("metric");
            let id = drop(&mut s, stencil_of(master), master, 3.0, 3.0);
            let (doc, p) = (s.document().unwrap(), page(&s));
            let (_, _, w_mm, h_mm, ..) = SIZES.iter().find(|(_, m, ..)| *m == master).unwrap();
            let f = shape_frame(doc, p, id).unwrap();
            assert!((f.width * MM - w_mm).abs() < 0.006 && (f.height * MM - h_mm).abs() < 0.006, "{master}");
            let (_, _, want) = POINTS.iter().find(|(_, m, _)| *m == master).unwrap();
            assert_eq!(connection_points(doc, p, id).len(), want.len(), "{master}");
            for colour in line_colours(doc, p, id) {
                assert!(colour.starts_with("THEMEVAL(\"LineColor\""), "{master}: the line follows the theme, {colour}");
                let observed = if stencil_of(master).starts_with("wireframe") { "RGB(96,103,113)" } else { "RGB(89,89,89)" };
                assert!(colour.contains(observed), "{master}: with no theme the observed colour, {colour}");
            }
            assert_eq!(direct(doc, p, id, "LockAspect"), 1.0, "{master}");
        }
    }
}

#[test]
fn a_grouped_master_resizes_moves_and_resets_as_one_and_its_parts_refuse_a_move_of_their_own() {
    let mut s = blank("metric");
    for master in ["ui-cursors.select", "wireframe-cursors-gestures.spread", "wireframe-common-icons.wireless", "wireframe-web-media-icons.album"] {
        let id = drop(&mut s, stencil_of(master), master, 3.0, 3.0);
        let p = page(&s);
        let before = shape_frame(s.document().unwrap(), p, id).unwrap();
        run(&mut s, "shape.size", json!({ "ids": [id], "width": before.width * 2.0, "height": before.height * 2.0 }));
        let doc = s.document().unwrap();
        for part in drawn(doc, p, id) {
            assert!((direct(doc, p, part, "Width") - before.width * 2.0).abs() < 1e-9, "{master}: the parts follow the group");
            assert!((direct(doc, p, part, "Height") - before.height * 2.0).abs() < 1e-9, "{master}: the parts follow the group");
        }
        // A part cannot be moved alone: its frame is guarded (a click takes the group).
        let part = drawn(s.document().unwrap(), p, id)[0];
        let (group_was, part_was) = (shape_frame(s.document().unwrap(), p, id).unwrap(), shape_frame(s.document().unwrap(), p, part).unwrap());
        // A guarded frame refuses the write (inheritance R43): the answer may be a refusal; either way the part stays where the group puts it.
        let refused = s.execute("shape.move", &json!({ "ids": [part], "dx": 1.0, "dy": 0.0 }));
        let doc = s.document().unwrap();
        let (group, alone) = (shape_frame(doc, p, id).unwrap(), shape_frame(doc, p, part).unwrap());
        assert!(
            (alone.pin_x - part_was.pin_x).abs() < 1e-9 && (group.pin_x - group_was.pin_x).abs() < 1e-9,
            "{master}: a part moved alone ({refused:?}): {part_was:?} to {alone:?}"
        );
    }
}

#[test]
fn a_wireframe_master_hangs_its_caption_from_the_reposition_text_handle_below_it_and_an_icon_takes_a_label_at_its_right() {
    let mut s = blank("metric");
    let id = drop(&mut s, "wireframe-common-icons", "wireframe-common-icons.add-user", 3.0, 3.0);
    let p = page(&s);
    let handles = run(&mut s, "shape.controls", json!({ "id": id }));
    let list = handles["handles"].as_array().unwrap();
    assert_eq!(list.len(), 1, "{handles}");
    let h = &list[0];
    assert_eq!(h["tip"], "Reposition Text");
    assert_eq!((h["x_behavior"].as_u64(), h["y_behavior"].as_u64(), h["can_glue"].as_bool()), (Some(7), Some(2), Some(true)), "{h}");
    let doc = s.document().unwrap();
    let (w, hgt) = (direct(doc, p, id, "Width"), direct(doc, p, id, "Height"));
    // M8: the handle at (0.5, -0.424) of the size.
    assert!((h["local_x"].as_f64().unwrap() - 0.5 * w).abs() < 1e-9 && (h["local_y"].as_f64().unwrap() + 0.424 * hgt).abs() < 1e-9, "{h}");
    // The group holds its own words: typing on the group stays on the group, and its block reads the
    // group's own Reposition Text handle and angle.
    let group = doc.shape(&doc.find_shape(Owner::Page(p), id).unwrap()).unwrap().clone();
    assert!(group.sheet.cell("IsTextEditTarget").is_none(), "the group takes typing by default");
    assert_eq!(direct(doc, p, id, "IsTextEditTarget"), 1.0);
    assert!((direct(doc, p, id, "TxtPinX") - 0.5 * w).abs() < 1e-9 && (direct(doc, p, id, "TxtPinY") + 0.424 * hgt).abs() < 1e-9);
    assert!((direct(doc, p, id, "TxtHeight") - 0.2).abs() < 1e-9, "A block 0.2 in tall");
    for part in drawn(doc, p, id) {
        let held = doc.shape(&doc.find_shape(Owner::Page(p), part).unwrap()).unwrap();
        for cell in ["TxtWidth", "TxtHeight", "TxtPinX", "TxtPinY", "TxtLocPinY", "VerticalAlign"] {
            assert!(held.sheet.cell(cell).is_none(), "the last part holds no caption, and not {cell}");
        }
    }
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "Invite" }));
    assert_eq!(shown_text_view(s.document().unwrap(), p, id).unwrap().chars, "Invite");
    // The handle moves the caption: a group made taller carries it down with the handle.
    run(&mut s, "shape.size", json!({ "ids": [id], "width": w * 2.0, "height": hgt * 2.0 }));
    let doc = s.document().unwrap();
    assert!((direct(doc, p, id, "TxtPinY") + 0.424 * hgt * 2.0).abs() < 1e-9, "the caption follows the handle");

    let icon = drop(&mut s, "ui-common-icons", "ui-common-icons.add", 5.0, 5.0);
    let doc = s.document().unwrap();
    let (w, hgt) = (direct(doc, p, icon, "Width"), direct(doc, p, icon, "Height"));
    assert!((direct(doc, p, icon, "TxtPinX") - w).abs() < 1e-9 && (direct(doc, p, icon, "TxtPinY") - 0.5 * hgt).abs() < 1e-9, "The pin");
    assert_eq!(direct(doc, p, icon, "TxtLocPinX"), 0.0, "the label starts at the right side");
    assert_eq!(cell(doc, p, icon, &CellAddr::in_row("Paragraph", None, RowKey::Ix(0), "HorzAlign")), Some(0.0), "left aligned");
    let cursor = drop(&mut s, "ui-cursors", "ui-cursors.select", 7.0, 7.0);
    let doc = s.document().unwrap();
    assert_eq!(direct(doc, p, cursor, "LockTextEdit"), 1.0, "Text editing is locked, on the group");
    let tooltip = drop(&mut s, "ui-cursors", "ui-cursors.tooltip", 8.0, 8.0);
    let doc = s.document().unwrap();
    assert_eq!(cell(doc, p, tooltip, &CellAddr::direct("LockTextEdit")).unwrap_or(0.0), 0.0, "M6: typing opens its text");
}

// ---- the lazy catalogue -------------------------------------------------------------------------------------------------------------------

#[test]
fn listing_and_searching_the_stencils_build_no_geometry_and_a_drop_builds_one_master() {
    let mut s = blank("metric");
    work::reset();
    for (stencil, ..) in &STENCILS {
        run(&mut s, "stencil.open", json!({ "id": stencil }));
    }
    run(&mut s, "stencil.list", json!({}));
    for text in ["cursor", "zoom", "Wi-Fi", "Fast foward", "gesture"] {
        run(&mut s, "stencil.search", json!({ "text": text }));
    }
    let c = work::counts();
    assert_eq!((c.geometry, c.masters), (0, 0), "a listing and a search make no master: {c:?}");
    drop(&mut s, "wireframe-common-icons", "wireframe-common-icons.wireless", 3.0, 3.0);
    assert_eq!(work::counts().masters, 1, "a drop makes its master alone: {:?}", work::counts());
}

// ---- files -----------------------------------------------------------------------------------------------------------------------------

#[test]
#[expect(clippy::cast_precision_loss, reason = "the twelve sample masters are small, exact in f64")]
fn each_sample_reopens_from_diacraft_vsdx_and_odg_with_its_strokes_as_editable_geometry_and_a_group_with_its_parts_and_caption() {
    for ext in ["diacraft", "vsdx", "odg"] {
        let mut s = blank("metric");
        let mut want = Vec::new();
        for (n, master) in SAMPLES.iter().flat_map(|(a, b)| [*a, *b]).enumerate() {
            let steps = snapshot(&s).undo_steps;
            let id = drop(&mut s, stencil_of(master), master, 1.0 + (n % 4) as f64 * 1.5, 1.0 + (n / 4) as f64 * 1.5);
            assert_eq!(snapshot(&s).undo_steps, steps + 1, "{master}: one undo step a drop");
            let (doc, p) = (s.document().unwrap(), page(&s));
            let f = shape_frame(doc, p, id).unwrap();
            let sections: Vec<usize> = drawn(doc, p, id).into_iter().map(|part| geometry(doc, p, part).len()).collect();
            want.push((id, master, f.width, f.height, sections));
        }
        // A caption typed on a grouped master stays on the group.
        let group = want.iter().find(|(_, m, ..)| *m == "wireframe-cursors-gestures.swipe-left").unwrap().0;
        run(&mut s, "shape.set_text", json!({ "id": group, "text": "Back" }));
        let dir = Dir::new();
        let path = dir.path(&format!("software-icons.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({ "path": path }));
        let (doc, p) = (back.document().unwrap(), page(&back));
        for (id, master, w, h, sections) in want {
            let f = shape_frame(doc, p, id).unwrap_or_else(|| panic!("{ext} {master}: the shape is back"));
            assert!((f.width - w).abs() < 1e-3 && (f.height - h).abs() < 1e-3, "{ext} {master}: {} × {}", f.width, f.height);
            let parts = drawn(doc, p, id);
            assert_eq!(parts.len(), sections.len(), "{ext} {master}: the same parts");
            assert_eq!(parts != [id], grouped(master), "{ext} {master}: a group stays a group, an icon one shape");
            for (part, kept) in parts.iter().zip(&sections) {
                let types = row_types(doc, p, *part);
                assert!(!types.is_empty(), "{ext} {master}: geometry");
                let rows: usize = types.iter().map(Vec::len).sum();
                assert!(rows > 1, "{ext} {master}: {rows} rows, each a cell a person can edit");
                if ext != "odg" {
                    assert_eq!(types.len(), *kept, "{ext} {master}: the same sections");
                }
                assert!(types.iter().all(|t| t.first().is_some_and(|r| r.ends_with("MoveTo"))), "{ext} {master}: {types:?}");
            }
        }
        assert_eq!(shown_text_view(doc, p, group).map(|v| v.chars).as_deref(), Some("Back"), "{ext}: the caption is on the group");
    }
}

/// **Typing on a dropped Wireframe picture or cursor puts the words on the group**, and no part holds a
/// text block of its own.
#[test]
fn typing_on_a_dropped_wireframe_picture_puts_the_words_on_the_group() {
    let mut s = blank("metric");
    for master in ["wireframe-common-icons.add-user", "ui-cursors.select"] {
        let id = drop(&mut s, stencil_of(master), master, 3.0, 3.0);
        let p = page(&s);
        let doc = s.document().unwrap();
        assert_eq!(direct(doc, p, id, "IsTextEditTarget"), 1.0, "{master}: the group takes the words");
        for part in drawn(doc, p, id) {
            let held = doc.shape(&doc.find_shape(Owner::Page(p), part).unwrap()).unwrap();
            assert!(held.sheet.cell("TxtWidth").is_none(), "{master}: the part holds no text block");
        }
        run(&mut s, "shape.set_text", json!({ "id": id, "text": "Words" }));
        assert_eq!(shown_text_view(s.document().unwrap(), p, id).unwrap().chars, "Words", "{master}");
    }
}

/// **A Wireframe caption on the group rides through an `.odg` on both writer paths**.
#[test]
fn a_wireframe_caption_on_the_group_rides_through_an_odg_on_both_writer_paths() {
    let dir = Dir::new();
    let mut s = blank("metric");
    let id = drop(&mut s, "wireframe-common-icons", "wireframe-common-icons.add-user", 3.0, 3.0);
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "Invite" }));
    let path = dir.path("wireframe-model.odg");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": path }));
    let p = page(&back);
    assert_eq!(
        shown_text_view(back.document().unwrap(), p, id).map(|v| v.chars).as_deref(),
        Some("Invite"),
        "the model writer keeps the group's caption"
    );
    run(&mut back, "shape.set_text", json!({ "id": id, "text": "Typed" }));
    let saved = run(&mut back, "file.save", json!({}));
    assert_eq!(saved["edited"], true, "{saved}");
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({ "path": path }));
    let p = page(&again);
    assert_eq!(
        shown_text_view(again.document().unwrap(), p, id).map(|v| v.chars).as_deref(),
        Some("Typed"),
        "the file writer keeps the group's caption"
    );
}

/// **A Wireframe caption on the group rides through `.vsdx` and `.diacraft`**.
#[test]
fn a_wireframe_caption_on_the_group_rides_through_vsdx_and_diacraft() {
    for ext in ["diacraft", "vsdx"] {
        let dir = Dir::new();
        let mut s = blank("metric");
        let id = drop(&mut s, "wireframe-cursors-gestures", "wireframe-cursors-gestures.swipe-left", 3.0, 3.0);
        run(&mut s, "shape.set_text", json!({ "id": id, "text": "Back" }));
        let path = dir.path(&format!("wireframe.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({ "path": path }));
        let p = page(&back);
        assert_eq!(shown_text_view(back.document().unwrap(), p, id).map(|v| v.chars).as_deref(), Some("Back"), "{ext}: the caption is on the group");
    }
}
