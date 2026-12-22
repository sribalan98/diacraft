//! The four Infographics stencils (`/`: Pictogram, Statistical Infographic, Step Infographic Shapes, To-Do
//! List) reached through the commands a person and a program use: `stencil.list`, `stencil.open`, `stencil.search`, `shape.drop`, `shapedata.set`,
//! `shape.move_control`, `shape.actions`, `shape.run_action`, `container.add_member`, `edit.undo` and the saves. Each spec's inventory (SV1), units (SV2)
//! and every master's M20 vector are checked against the numbers the specs give (`infographics/vectors.rs`), never against DiaCraft's own tables.

mod vectors;

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SheetRef, TextPart};
use diacraft_engine::Session;
use diacraft_engine::draw::{shape_frame, shown_parts_with};
use serde_json::{Value, json};

use crate::snapshot;
use crate::stencil::store::stencil_open::Dir;
use vectors::{KEYS, VECTORS};

const MM: f64 = 25.4;

const STENCILS: [(&str, &str, usize); 4] = [
    ("pictogram", "Pictogram", 24),
    ("statistical-infographic", "Statistical Infographic", 18),
    ("step-infographic", "Step Infographic Shapes", 24),
    ("todo-list", "To-Do List", 8),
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

/// Drops master `master` of its stencil at `(x, y)` and gives its id.
fn drop(s: &mut Session, master: &str, x: f64, y: f64) -> u32 {
    let page = page(s);
    id_of(&run(s, "shape.drop", json!({ "stencil": stencil_of(master), "master": master, "x": x, "y": y, "page": page })))
}

fn ids(list: &Value) -> Vec<String> {
    list.as_array().unwrap().iter().filter_map(|e| e["id"].as_str().map(str::to_owned)).collect()
}

/// A cell of the shape `id` on `page`, worked out (in inches for a length).
fn cell(doc: &Document, page: u32, id: u32, addr: &CellAddr) -> Option<f64> {
    let at = doc.find_shape(Owner::Page(page), id)?;
    Resolver::new(doc).resolve(&SheetRef::Shape(at), addr)?.value.cell?.value.as_ref()?.number()
}

fn user(s: &Session, id: u32, row: &str) -> f64 {
    cell(s.document().unwrap(), page(s), id, &CellAddr::in_row("User", None, RowKey::name(row), "Value"))
        .unwrap_or_else(|| panic!("{id}: no User.{row}"))
}

fn data(s: &Session, id: u32, row: &str) -> f64 {
    cell(s.document().unwrap(), page(s), id, &CellAddr::in_row("Property", None, RowKey::name(row), "Value"))
        .unwrap_or_else(|| panic!("{id}: no Prop.{row}"))
}

/// A formula worked out on the shape `id`.
fn evaluate(s: &mut Session, id: u32, formula: &str) -> Value {
    let page = page(s);
    run(s, "sheet.evaluate", json!({ "id": id, "page": page, "formula": formula }))
}

/// The words a member of the group `id` shows, its fields as their text holds them.
fn member_words(s: &Session, id: u32, place: usize) -> String {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(page(s)), id).unwrap().child(u32::try_from(place).unwrap());
    shown_parts_with(&Resolver::new(doc), &at)
        .iter()
        .map(|part| match part {
            TextPart::Chars(text) => text.to_string(),
            TextPart::Fld { text, .. } => text.to_string(),
            _ => String::new(),
        })
        .collect()
}

/// The place among the members of the group `id` of the member named `name` (an instance's member takes its master member's name).
fn member_named(s: &Session, id: u32, name: &str) -> usize {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(page(s)), id).unwrap();
    let shape = doc.shape(&at).unwrap();
    let master = doc.master(shape.master.unwrap()).unwrap();
    let names: Vec<String> = master.shapes.get(0).unwrap().children.iter().map(|m| m.name.as_deref().unwrap_or("").to_owned()).collect();
    names.iter().position(|n| n == name).unwrap_or_else(|| panic!("{id}: no member {name} in {names:?}"))
}

/// A cell of member `place` of the group `id`, worked out.
fn member_cell(s: &Session, id: u32, place: usize, addr: &CellAddr) -> Option<f64> {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(page(s)), id)?.child(u32::try_from(place).unwrap());
    Resolver::new(doc).resolve(&SheetRef::Shape(at), addr)?.value.cell?.value.as_ref()?.number()
}

// ---- SV1: the inventory --------------------------------------------------------------------------------------------------------------------

#[test]
fn sv1_the_infographics_category_holds_the_four_stencils_closed_with_the_specs_masters_in_order() {
    let mut s = blank("metric");
    let listed = run(&mut s, "stencil.list", json!({}));
    for (stencil, title, count) in STENCILS {
        let entry = listed["available"].as_array().unwrap().iter().find(|e| e["id"] == stencil).unwrap_or_else(|| panic!("{stencil}: {listed}"));
        assert_eq!(entry["name"], title, "{stencil}");
        assert_eq!(entry["category"], "Infographics", "{stencil}");
        assert!(!ids(&listed["stencils"]).iter().any(|id| id == stencil), "{stencil}: closed in a new session");
        run(&mut s, "stencil.open", json!({ "id": stencil }));
        let now = run(&mut s, "stencil.list", json!({}));
        let open = now["stencils"].as_array().unwrap().iter().find(|e| e["id"] == stencil).unwrap().clone();
        let want: Vec<&str> = VECTORS.iter().filter(|v| stencil_of(v.id) == stencil).map(|v| v.id).collect();
        assert_eq!(want.len(), count, "{stencil}: the spec's count");
        assert_eq!(ids(&open["masters"]), want, "{stencil}: DiaCraft's order (S-R6)");
        for m in open["masters"].as_array().unwrap() {
            let (_, name, _) = KEYS.iter().find(|(id, ..)| m["id"] == *id).unwrap();
            assert_eq!(m["name"], *name, "{m}");
            assert_ne!(m["hidden"], true, "{m}: none hidden");
        }
    }
}

#[test]
fn sv1_search_finds_each_master_by_its_name_and_by_a_reference_name_that_is_words() {
    let mut s = blank("metric");
    for (id, name, key) in &KEYS {
        let texts: Vec<&str> = if key.chars().all(|c| c.is_ascii_digit()) { vec![*name] } else { vec![*name, *key] };
        for text in texts {
            let found = run(&mut s, "stencil.search", json!({ "text": text }));
            let group = found["results"].as_array().unwrap().iter().find(|g| g["id"] == stencil_of(id)).unwrap_or_else(|| panic!("{text}: {found}"));
            assert!(ids(&group["masters"]).iter().any(|m| m == id), "{text} finds {id}: {group}");
        }
    }
}

#[test]
fn sv1_a_drawing_that_names_the_reference_master_drops_diacrafts() {
    let mut s = blank("metric");
    for (n, (id, name, key)) in KEYS.iter().enumerate() {
        #[expect(clippy::cast_precision_loss, reason = "74 masters")]
        let (x, y) = (1.0 + (n % 8) as f64 * 1.2, 1.0 + (n / 8) as f64 * 0.8);
        let p = page(&s);
        let shape = id_of(&run(&mut s, "shape.drop", json!({ "stencil": stencil_of(id), "master": key, "x": x, "y": y, "page": p })));
        let doc = s.document().unwrap();
        let at = doc.find_shape(Owner::Page(page(&s)), shape).unwrap();
        let master = doc.shape(&at).unwrap().master.unwrap();
        assert_eq!(doc.master(master).unwrap().name.as_deref(), Some(*name), "{key} is {id}");
    }
}

#[test]
fn lego_is_no_name_a_listing_or_a_search_shows_and_the_old_word_finds_the_brick_masters() {
    let mut s = blank("metric");
    run(&mut s, "stencil.open", json!({ "id": "step-infographic" }));
    let listed = run(&mut s, "stencil.list", json!({}));
    assert!(!listed.to_string().to_lowercase().contains("lego"), "no listing names the trademark");
    let found = run(&mut s, "stencil.search", json!({ "text": "Lego" }));
    for group in found["results"].as_array().unwrap() {
        for m in group["masters"].as_array().unwrap() {
            assert!(!m["name"].as_str().unwrap_or("").contains("Lego"), "a search answer shows DiaCraft's names: {m}");
        }
    }
    let group = found["results"].as_array().unwrap().iter().find(|g| g["id"] == "step-infographic").unwrap_or_else(|| panic!("{found}"));
    let bricks = ids(&group["masters"]);
    for id in KEYS.iter().filter(|(_, _, key)| key.contains("Lego")).map(|(id, ..)| *id) {
        assert!(bricks.iter().any(|m| m == id), "Lego finds {id}: {bricks:?}");
    }
    assert_eq!(KEYS.iter().filter(|(_, name, key)| key.contains("Lego") && name.contains("Brick")).count(), 7, "seven Brick masters");
}

// ---- SV2: the units --------------------------------------------------------------------------------------------------------------------

#[test]
fn sv2_with_no_us_size_known_each_master_drops_at_its_metric_size_in_a_us_drawing_too() {
    for units in ["us", "metric"] {
        let mut s = blank(units);
        for (n, v) in VECTORS.iter().enumerate() {
            #[expect(clippy::cast_precision_loss, reason = "74 masters")]
            let shape = drop(&mut s, v.id, 1.0 + (n % 6) as f64 * 1.5, 1.0 + (n / 6) as f64 * 0.7);
            let f = shape_frame(s.document().unwrap(), page(&s), shape).unwrap();
            let (w, h) = v.box_mm;
            assert!((f.width * MM - w).abs() < 0.01 && (f.height * MM - h).abs() < 0.01, "{units} {}: {} × {} mm", v.id, f.width * MM, f.height * MM);
        }
    }
}

// ---- the M20 vectors --------------------------------------------------------------------------------------------------------------------

#[test]
fn m20_each_master_drops_with_its_box_points_handles_data_menu_and_locks() {
    let mut bad = Vec::new();
    let mut s = blank("metric");
    for (n, v) in VECTORS.iter().enumerate() {
        #[expect(clippy::cast_precision_loss, reason = "74 masters")]
        let (x, y) = (1.0 + (n % 6) as f64 * 1.5, 1.0 + (n / 6) as f64 * 0.7);
        let id = drop(&mut s, v.id, x, y);
        let p = page(&s);
        let doc = s.document().unwrap();
        let f = shape_frame(doc, p, id).unwrap();
        let length = if v.one_d {
            let at = |c: &str| cell(doc, p, id, &CellAddr::direct(c)).unwrap();
            (at("EndX") - at("BeginX")).hypot(at("EndY") - at("BeginY")) * MM
        } else {
            f.width * MM
        };
        let height = if v.one_d { 0.0 } else { f.height * MM };
        if (length - v.box_mm.0).abs() > 0.01 || (height - v.box_mm.1).abs() > 0.01 {
            bad.push(format!("{} {}: {length} × {height} mm", v.name, v.id));
        }
        let points = diacraft_engine::draw::connection_points(doc, p, id);
        if points.len() != v.points {
            bad.push(format!("{} {}: {} points", v.name, v.id, points.len()));
        }
        if let (Some((fx, fy)), Some(first)) = (v.first_point, points.first()) {
            let (left, bottom) = (f.pin_x - f.width / 2.0, f.pin_y - f.height / 2.0);
            if ((first.x - left) / f.width - fx).abs() > 0.01 || ((first.y - bottom) / f.height - fy).abs() > 0.01 {
                bad.push(format!("{} {}: the first point at {first:?}", v.name, v.id));
            }
        }
        let handles = run(&mut s, "shape.controls", json!({ "id": id, "page": p }));
        if handles["handles"].as_array().unwrap().len() != v.handles {
            bad.push(format!("{} {}: handles {handles}", v.name, v.id));
        }
        let fields = run(&mut s, "shapedata.list", json!({ "id": id, "page": p, "hidden": true }));
        let fields = fields["fields"].as_array().unwrap().clone();
        if fields.len() != v.data || v.first_data.is_some_and(|l| fields[0]["label"] != l) {
            bad.push(format!("{} {}: data {fields:?}", v.name, v.id));
        }
        let menu = run(&mut s, "shape.actions", json!({ "id": id, "page": p }));
        let items = menu["items"].as_array().unwrap();
        if items.len() != v.menu || v.first_menu.is_some_and(|l| items[0]["label"] != l) {
            bad.push(format!("{} {}: menu {menu}", v.name, v.id));
        }
        let doc = s.document().unwrap();
        for lock in v.locks {
            if cell(doc, p, id, &CellAddr::direct(lock)) != Some(1.0) {
                bad.push(format!("{} {}: {lock} is not on", v.name, v.id));
            }
        }
        if v.locks.is_empty() {
            for lock in ["LockWidth", "LockHeight", "LockAspect", "LockRotate"] {
                if cell(doc, p, id, &CellAddr::direct(lock)).unwrap_or(0.0) != 0.0 {
                    bad.push(format!("{} {}: {lock} is on", v.name, v.id));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} vectors disagree:\n{}", bad.len(), bad.join("\n"));
}

// ---- pictograms --------------------------------------------------------------------------------------------------------------------------

/// How many of a pictogram's figures the highlight colours: the figures whose line colour is the highlight's.
fn lit(s: &mut Session, id: u32) -> usize {
    (0..10)
        .filter(|k| {
            let colour = evaluate(s, id, &format!("Sheet.{}!LineColor", child_id(s, id, *k)));
            let accent = evaluate(s, id, "THEMEVAL(\"AccentColor\",RGB(58,127,192))");
            colour["value"] == accent["value"]
        })
        .count()
}

/// The `ID` of member `place` of the group `id`.
fn child_id(s: &Session, id: u32, place: usize) -> u32 {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(page(s)), id).unwrap();
    doc.shape(&at).unwrap().children.get(place).unwrap().id
}

#[test]
fn a_pictogram_lights_data_1_of_its_ten_figures_and_its_handle_sets_the_share_one_undo_step_each() {
    let mut s = blank("metric");
    let id = drop(&mut s, "pictogram.man", 3.0, 3.0);
    let p = page(&s);
    assert_eq!(lit(&mut s, id), 2, "20% on drop: two of ten");
    let before = snapshot(&s).undo_steps;
    run(&mut s, "shapedata.set", json!({ "id": id, "page": p, "row": "Data1", "value": "70%" }));
    assert_eq!(snapshot(&s).undo_steps, before + 1);
    assert!((user(&s, id, "Lit") - 7.0).abs() < 1e-9);
    assert_eq!(lit(&mut s, id), 7, "70%: seven of ten");
    // The handle dragged to 30% of the row: three, and Data 2 the rest.
    let width = cell(s.document().unwrap(), p, id, &CellAddr::direct("Width")).unwrap();
    let hx = cell(s.document().unwrap(), p, id, &CellAddr::in_row("Control", None, RowKey::name("Row_1"), "X")).unwrap();
    let answer = run(&mut s, "shape.move_control", json!({ "id": id, "page": p, "row": 0, "dx": width * 0.3 - hx, "dy": 0.0 }));
    assert_eq!(answer["changed"], true, "{answer}");
    assert_eq!(snapshot(&s).undo_steps, before + 2, "one undo step");
    assert!((data(&s, id, "Data1") - 0.3).abs() < 1e-9 && (data(&s, id, "Data2") - 0.7).abs() < 1e-9);
    assert_eq!(lit(&mut s, id), 3, "30%: three of ten");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(lit(&mut s, id), 7);
}

#[test]
fn a_share_that_is_not_a_whole_ten_lights_part_of_the_next_figure() {
    let mut s = blank("metric");
    let id = drop(&mut s, "pictogram.house", 3.0, 3.0);
    let p = page(&s);
    run(&mut s, "shapedata.set", json!({ "id": id, "page": p, "row": "Data1", "value": "25%" }));
    assert!((user(&s, id, "Part") - 0.5).abs() < 1e-9, "half of the third figure");
    let part = member_named(&s, id, "Part");
    let hidden = member_cell(&s, id, part, &CellAddr::in_section("Geometry", Some(0), "NoShow")).unwrap();
    assert_eq!(hidden, 0.0, "the part shows");
    run(&mut s, "shapedata.set", json!({ "id": id, "page": p, "row": "Data1", "value": "30%" }));
    assert_eq!(member_cell(&s, id, part, &CellAddr::in_section("Geometry", Some(0), "NoShow")).unwrap(), 1.0, "a whole three: no part");
}

// ---- charts ---------------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_pie_redraws_to_the_share_typed_and_its_label_shows_it() {
    let mut s = blank("metric");
    let id = drop(&mut s, "statistical-infographic.pie-chart", 3.0, 3.0);
    let p = page(&s);
    let label = member_named(&s, id, "Label 1");
    assert_eq!(member_words(&s, id, label), "33%");
    run(&mut s, "shapedata.set", json!({ "id": id, "page": p, "row": "Data1", "value": "25%" }));
    assert!((user(&s, id, "B1") - 0.25).abs() < 1e-9, "the share ends a quarter turn from the top");
    // The share's wedge ends at the right of the circle: a quarter of the disc.
    let share = member_named(&s, id, "Share 1");
    let (w, h) = (member_cell(&s, id, share, &CellAddr::direct("Width")).unwrap(), member_cell(&s, id, share, &CellAddr::direct("Height")).unwrap());
    let end = |c: &str| member_cell(&s, id, share, &CellAddr::in_row("Geometry", Some(0), RowKey::Ix(4), c)).unwrap();
    assert!((end("X") - w).abs() < 1e-6 && (end("Y") - h / 2.0).abs() < 1e-6, "the wedge's arc ends at ({}, {})", end("X"), end("Y"));
    assert_eq!(member_words(&s, id, label), "25%");
}

#[test]
fn a_donut_closes_its_hole_when_its_convert_to_pie_handle_reaches_the_middle() {
    let mut s = blank("metric");
    let id = drop(&mut s, "statistical-infographic.donut-and-pie-chart", 3.0, 3.0);
    let p = page(&s);
    assert!(user(&s, id, "Hole") > 0.5, "a ring on drop");
    let width = cell(s.document().unwrap(), p, id, &CellAddr::direct("Width")).unwrap();
    let hx = cell(s.document().unwrap(), p, id, &CellAddr::in_row("Control", None, RowKey::name("Row_1"), "X")).unwrap();
    run(&mut s, "shape.move_control", json!({ "id": id, "page": p, "row": 0, "dx": width / 2.0 - hx, "dy": 0.0 }));
    assert!(user(&s, id, "Hole").abs() < 1e-6, "converted to a pie");
}

#[test]
fn the_label_items_hide_and_show_the_values_one_undo_step_each() {
    let mut s = blank("metric");
    let id = drop(&mut s, "statistical-infographic.semi-pie-chart", 3.0, 3.0);
    let p = page(&s);
    let label = member_named(&s, id, "Label 1");
    let hide = |s: &Session| member_cell(s, id, label, &CellAddr::direct("HideText")).unwrap();
    assert_eq!(hide(&s), 0.0);
    let before = snapshot(&s).undo_steps;
    run(&mut s, "shape.run_action", json!({ "id": id, "page": p, "row": "LabelOff" }));
    assert_eq!((hide(&s), snapshot(&s).undo_steps), (1.0, before + 1));
    run(&mut s, "shape.run_action", json!({ "id": id, "page": p, "row": "LabelOn" }));
    assert_eq!((hide(&s), snapshot(&s).undo_steps), (0.0, before + 2));
}

#[test]
fn a_multi_data_bar_lays_its_third_share_after_the_first_two() {
    for master in [
        "statistical-infographic.multi-data-horizontal-bar",
        "statistical-infographic.multi-data-vertical-bar",
        "statistical-infographic.3d-multi-data-vertical-bar",
    ] {
        let mut s = blank("metric");
        let id = drop(&mut s, master, 3.0, 3.0);
        let p = page(&s);
        for (row, value) in [("Data1", "20%"), ("Data2", "30%"), ("Data3", "10%")] {
            run(&mut s, "shapedata.set", json!({ "id": id, "page": p, "row": row, "value": value }));
        }
        let (third, along) = if master.ends_with("3d-multi-data-vertical-bar") {
            (member_named(&s, id, "Part 3"), "Height")
        } else if master.ends_with("multi-data-vertical-bar") {
            (member_named(&s, id, "Share 3"), "Height")
        } else {
            (member_named(&s, id, "Share 3"), "Width")
        };
        let width = cell(s.document().unwrap(), p, id, &CellAddr::direct("Width")).unwrap();
        let height = cell(s.document().unwrap(), p, id, &CellAddr::direct("Height")).unwrap();
        let size = member_cell(&s, id, third, &CellAddr::direct(along)).unwrap_or_else(|| panic!("{master}: no third part {along}"));
        let bar = if along == "Width" {
            width
        } else if master.ends_with("3d-multi-data-vertical-bar") {
            height - width * 0.25
        } else {
            height
        };
        let share = size / bar;
        assert!((share - 0.10).abs() < 1e-6, "{master}: the third part is {share}, not 10%");
    }
}

#[test]
fn a_chart_share_handle_writes_its_data_and_pie_slice_adds_one_per_cent() {
    let mut s = blank("metric");
    let bar = drop(&mut s, "statistical-infographic.horizontal-bar", 3.0, 3.0);
    let p = page(&s);
    let width = cell(s.document().unwrap(), p, bar, &CellAddr::direct("Width")).unwrap();
    let hx = cell(s.document().unwrap(), p, bar, &CellAddr::in_row("Control", None, RowKey::name("Row_1"), "X")).unwrap();
    run(&mut s, "shape.move_control", json!({ "id": bar, "page": p, "row": 0, "dx": width * 0.45 - hx, "dy": 0.0 }));
    assert!((data(&s, bar, "Data1") - 0.45).abs() < 1e-9 && (data(&s, bar, "Data2") - 0.55).abs() < 1e-9);
    let slice = drop(&mut s, "statistical-infographic.pie-slice", 6.0, 6.0);
    assert!((data(&s, slice, "Data1") - 0.25).abs() < 1e-9);
    let before = snapshot(&s).undo_steps;
    run(&mut s, "shape.run_action", json!({ "id": slice, "page": p, "row": "AddOnePercent" }));
    assert!((data(&s, slice, "Data1") - 0.26).abs() < 1e-9);
    assert_eq!(snapshot(&s).undo_steps, before + 1);
    let fill = cell(s.document().unwrap(), p, slice, &CellAddr::direct("FillPattern")).unwrap();
    assert_eq!(fill, 1.0, "the wedge is filled (M13)");
}

// ---- to-do lists -----------------------------------------------------------------------------------------------------------------------------

#[test]
fn mark_done_and_mark_pending_tick_and_strike_a_task_one_undo_step_each() {
    let mut s = blank("metric");
    let id = drop(&mut s, "todo-list.task", 3.0, 3.0);
    let p = page(&s);
    let text = member_named(&s, id, "Text");
    let tick = member_named(&s, id, "Tick");
    assert_eq!(user(&s, id, "Checked"), 0.0);
    let before = snapshot(&s).undo_steps;
    run(&mut s, "shape.run_action", json!({ "id": id, "page": p, "row": "MarkDone" }));
    assert_eq!((user(&s, id, "Checked"), snapshot(&s).undo_steps), (1.0, before + 1));
    assert_eq!(member_cell(&s, id, tick, &CellAddr::in_section("Geometry", Some(0), "NoShow")), Some(0.0), "the tick shows");
    assert_eq!(member_cell(&s, id, text, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Strikethru")), Some(1.0), "the words are struck");
    let menu = run(&mut s, "shape.actions", json!({ "id": id, "page": p }));
    assert_eq!(menu["items"][0]["label"], "Mark Pending", "{menu}");
    run(&mut s, "shape.run_action", json!({ "id": id, "page": p, "row": "MarkPending" }));
    assert_eq!((user(&s, id, "Checked"), snapshot(&s).undo_steps), (0.0, before + 2));
    assert_eq!(member_cell(&s, id, tick, &CellAddr::in_section("Geometry", Some(0), "NoShow")), Some(1.0));
}

#[test]
fn a_task_list_drops_with_seven_tasks_and_takes_an_eighth_by_the_add_to_container_call() {
    let mut s = blank("metric");
    let shapes = |s: &Session| s.document().unwrap().pages.iter().find(|p| !p.background).unwrap().shapes.len();
    let before = (shapes(&s), snapshot(&s).undo_steps);
    let list = drop(&mut s, "todo-list.task-list", 3.0, 5.0);
    let p = page(&s);
    assert_eq!((shapes(&s), snapshot(&s).undo_steps), (before.0 + 8, before.1 + 1), "the list and seven tasks, in one step");
    let held = |s: &mut Session| {
        run(s, "sheet.cell", json!({ "id": list, "page": p, "cell": "Relationships" }))["formula"].as_str().unwrap_or("").matches("Sheet.").count()
    };
    assert_eq!(held(&mut s), 7, "seven tasks on drop");
    let task = drop(&mut s, "todo-list.task", 6.0, 2.0);
    run(&mut s, "container.add_member", json!({ "ids": [task], "container": list, "page": p }));
    assert_eq!(held(&mut s), 8, "an eighth by the call");
}

#[test]
fn change_bullet_style_turns_the_list_and_its_tasks_round_in_one_step() {
    let mut s = blank("metric");
    let list = drop(&mut s, "todo-list.task-list", 3.0, 5.0);
    let p = page(&s);
    let tasks: Vec<u32> =
        s.document().unwrap().pages.iter().find(|x| x.id == p).unwrap().shapes.iter().map(|x| x.id).filter(|x| *x != list).collect();
    assert_eq!(tasks.len(), 7);
    assert!(tasks.iter().all(|t| user(&s, *t, "BulletType") == 0.0), "the list's square boxes");
    let before = snapshot(&s).undo_steps;
    run(&mut s, "shape.run_action", json!({ "id": list, "page": p, "row": "ChangeBulletStyle" }));
    assert_eq!(snapshot(&s).undo_steps, before + 1);
    assert_eq!(user(&s, list, "BulletType"), 1.0);
    assert!(tasks.iter().all(|t| user(&s, *t, "BulletType") == 1.0), "every task round");
}

// ---- files -----------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_pictogram_a_pie_and_a_task_list_reopen_from_diacraft_vsdx_and_odg_with_their_data_and_figures() {
    for ext in ["diacraft", "vsdx", "odg"] {
        let mut s = blank("metric");
        let picto = drop(&mut s, "pictogram.woman", 3.0, 7.0);
        let pie = drop(&mut s, "statistical-infographic.pie-chart", 3.0, 4.0);
        let list = drop(&mut s, "todo-list.task-list-2", 6.0, 4.0);
        let p = page(&s);
        run(&mut s, "shapedata.set", json!({ "id": picto, "page": p, "row": "Data1", "value": "60%" }));
        run(&mut s, "shapedata.set", json!({ "id": pie, "page": p, "row": "Data1", "value": "40%" }));
        let frames: Vec<_> = [picto, pie, list].iter().map(|id| shape_frame(s.document().unwrap(), p, *id).unwrap()).collect();
        let dir = Dir::new();
        let path = dir.path(&format!("infographics.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({ "path": path }));
        let q = page(&back);
        for (id, was) in [picto, pie, list].iter().zip(&frames) {
            let f = shape_frame(back.document().unwrap(), q, *id).unwrap_or_else(|| panic!("{ext}: shape {id} is back"));
            assert!((f.width - was.width).abs() < 1e-3 && (f.height - was.height).abs() < 1e-3 && (f.pin_x - was.pin_x).abs() < 1e-3, "{ext} {id}");
        }
        assert!((data(&back, picto, "Data1") - 0.6).abs() < 1e-9, "{ext}: the pictogram's share");
        assert!((data(&back, pie, "Data1") - 0.4).abs() < 1e-9, "{ext}: the pie's share");
        let doc = back.document().unwrap();
        let members = |id: u32| doc.shape(&doc.find_shape(Owner::Page(q), id).unwrap()).unwrap().children.len();
        assert!(members(picto) >= 10 && members(pie) >= 3 && members(list) >= 1, "{ext}: the figures' members");
        assert_eq!(doc.pages.iter().find(|x| x.id == q).unwrap().shapes.len(), 3 + 7, "{ext}: the list's tasks");
    }
}

#[test]
fn a_multi_data_donut_and_its_half_are_rings_on_drop() {
    for master in ["statistical-infographic.multi-data-donut-and-pie-chart", "statistical-infographic.multi-data-semi-donut-and-pie-chart"] {
        let mut s = blank("metric");
        let id = drop(&mut s, master, 3.0, 3.0);
        let p = page(&s);
        let hx = cell(s.document().unwrap(), p, id, &CellAddr::in_row("Control", None, RowKey::name("Row_3"), "X"));
        let width = cell(s.document().unwrap(), p, id, &CellAddr::direct("Width"));
        let hole = evaluate(&mut s, id, "User.Hole");
        assert!(user(&s, id, "Hole") > 0.5, "{master}: a ring on drop: hole {hole}, handle {hx:?}, width {width:?}");
    }
}
