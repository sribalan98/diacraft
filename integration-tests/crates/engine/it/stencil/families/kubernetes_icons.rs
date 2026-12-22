//! Icons for Kubernetes reached through the commands a person and a program use:
//! `stencil.list`, `stencil.open`, `stencil.quick`, `stencil.search`, `shape.drop`, `shape.actions`, `shape.run_action`, `edit.undo` and the saves. The
//! inventory, the units and every master's M20 vectors are held to the numbers the spec gives (`kubernetes_icons/vectors.rs`),
//! never to DiaCraft's own tables.
#![deny(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss)]

mod vectors;

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::{connection_points, shape_frame, shown_text_view};
use diacraft_engine::stencil::work;
use serde_json::{Value, json};

use crate::snapshot;
use crate::stencil::store::stencil_open::Dir;
use vectors::{MENUS, ORDER, POINTS, SIZES, WORDS};

const STENCIL: &str = "kubernetes";
const MM: f64 = 25.4;

// ---- files -----------------------------------------------------------------------------------------------------------------------------

/// What a reopened icon shows: its size, its members, the label's words and the sections Drawing shows.
type Seen = ((f64, f64), Vec<String>, String, Vec<u32>, Option<f64>);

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

/// Drops the master `master` of the stencil at `(x, y)` and gives its id.
fn drop(s: &mut Session, master: &str, x: f64, y: f64) -> u32 {
    let page = page(s);
    id_of(&run(s, "shape.drop", json!({ "stencil": STENCIL, "master": master, "x": x, "y": y, "page": page })))
}

fn ids(list: &Value) -> Vec<String> {
    list.as_array().unwrap().iter().filter_map(|e| e["id"].as_str().map(str::to_owned)).collect()
}

/// A cell of the shape `id` (a member too) on `page`, worked out (in inches for a length).
fn cell(doc: &Document, page: u32, id: u32, addr: &CellAddr) -> Option<f64> {
    let at = doc.find_shape(Owner::Page(page), id)?;
    Resolver::new(doc).resolve(&SheetRef::Shape(at), addr)?.value.cell?.value.as_ref()?.number()
}

fn direct(doc: &Document, page: u32, id: u32, name: &str) -> f64 {
    cell(doc, page, id, &CellAddr::direct(name)).unwrap_or_else(|| panic!("{id}: no {name}"))
}

/// The members of the group `id`: `(id, name)`, in order. An instance's member holds no name of its own: its name is the master's member's it
/// stands for.
fn members(doc: &Document, page: u32, id: u32) -> Vec<(u32, String)> {
    let at = doc.find_shape(Owner::Page(page), id).unwrap();
    let shape = doc.shape(&at).unwrap();
    let top = shape.master.and_then(|m| doc.master(m)).and_then(|m| m.shapes.get(0).cloned());
    let named = |of: Option<u32>| {
        top.as_ref().and_then(|t| t.children.iter().find(|c| Some(c.id) == of).and_then(|c| c.name.as_deref().map(str::to_owned))).unwrap_or_default()
    };
    shape.children.iter().map(|m| (m.id, m.name.as_deref().map_or_else(|| named(m.master_shape), str::to_owned))).collect()
}

/// The member of the group `id` named `name`.
fn member(doc: &Document, page: u32, id: u32, name: &str) -> u32 {
    members(doc, page, id).into_iter().find(|(_, n)| n == name).unwrap_or_else(|| panic!("{id}: no member {name}")).0
}

/// The `Geometry` sections of the shape that are shown: their indexes.
fn shown_sections(doc: &Document, page: u32, id: u32) -> Vec<u32> {
    let at = SheetRef::Shape(doc.find_shape(Owner::Page(page), id).unwrap());
    let keys = Resolver::new(doc).effective_sections(&at, "Geometry").unwrap_or_default();
    keys.iter()
        .filter(|k| cell(doc, page, id, &CellAddr::in_section("Geometry", k.ix, "NoShow")).unwrap_or(0.0) == 0.0)
        .filter_map(|k| k.ix)
        .collect()
}

/// A `User` row's value.
fn user(doc: &Document, page: u32, id: u32, row: &str) -> Option<f64> {
    cell(doc, page, id, &CellAddr::in_row("User", None, RowKey::name(row), "Value"))
}

/// The words a shape shows (none when its text is hidden).
fn shown(doc: &Document, page: u32, id: u32) -> String {
    if cell(doc, page, id, &CellAddr::direct("HideText")).unwrap_or(0.0) != 0.0 {
        return String::new();
    }
    shown_text_view(doc, page, id).map(|v| v.chars).unwrap_or_default()
}

/// The menu items of the shape: `(label, row, checked)`.
fn menu(s: &mut Session, id: u32) -> Vec<(String, String, bool)> {
    let answer = run(s, "shape.actions", json!({ "id": id }));
    answer["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| (i["label"].as_str().unwrap().to_owned(), i["row"].as_str().unwrap().to_owned(), i["checked"] == true))
        .collect()
}

/// The id of the master whose name is `name`.
fn id_named(name: &str) -> &'static str {
    ORDER.iter().find(|(_, _, n, _)| *n == name).unwrap_or_else(|| panic!("{name}")).1
}

// ----: the inventory -----------------------------------------------------------------------------------------------------------

#[test]
fn ku_v1_the_network_category_holds_icons_for_kubernetes_closed_with_the_40_masters_in_diacrafts_order() {
    let mut s = blank("metric");
    let listed = run(&mut s, "stencil.list", json!({}));
    let entry = listed["available"].as_array().unwrap().iter().find(|e| e["id"] == STENCIL).unwrap_or_else(|| panic!("{listed}"));
    assert_eq!(entry["name"], "Icons for Kubernetes");
    assert_eq!(entry["category"], "Network");
    assert!(!ids(&listed["stencils"]).iter().any(|id| id == STENCIL), "closed in a new session");
    run(&mut s, "stencil.open", json!({ "id": STENCIL }));
    let listed = run(&mut s, "stencil.list", json!({}));
    let opened = listed["stencils"].as_array().unwrap().iter().find(|e| e["id"] == STENCIL).unwrap().clone();
    let want: Vec<&str> = ORDER.iter().map(|(_, id, _, _)| *id).collect();
    assert_eq!(ids(&opened["masters"]), want, "DiaCraft's order");
    for (m, (place, id, name, _)) in opened["masters"].as_array().unwrap().iter().zip(ORDER) {
        assert_eq!((m["id"].as_str(), m["name"].as_str()), (Some(id), Some(name)), "place {place}");
        assert_ne!(m["hidden"], true, "{id}: every master is shown");
    }
}

#[test]
fn ku_r1_the_quick_shapes_are_api_c_c_m_c_m_and_c_role() {
    let mut s = blank("metric");
    let quick = run(&mut s, "stencil.quick", json!({ "stencil": STENCIL }));
    let want: Vec<&str> = ["api", "c-c-m", "c-m", "c-role"].into_iter().map(id_named).collect();
    assert_eq!(ids(&quick["stencils"][0]["masters"]), want, "{quick}");
}

#[test]
fn search_finds_each_master_by_its_name_its_import_key_and_a_word_of_its_own_while_the_stencil_is_closed() {
    let mut s = blank("metric");
    for ((_, id, name, reference), (_, words)) in ORDER.iter().zip(WORDS) {
        let word = words.split_whitespace().nth(2).unwrap_or(name);
        for text in [*name, *reference, word, "k8s"] {
            let found = run(&mut s, "stencil.search", json!({ "text": text }));
            let group = found["results"].as_array().unwrap().iter().find(|g| g["id"] == STENCIL).unwrap_or_else(|| panic!("{text}: {found}"));
            assert!(ids(&group["masters"]).iter().any(|m| m == id), "{text} finds {id}: {group}");
        }
    }
}

#[test]
#[expect(clippy::cast_precision_loss, reason = "the stencil's masters are a small count, exact in f64")]
fn ku_v2_a_drawing_that_names_the_reference_master_drops_diacrafts() {
    let mut s = blank("metric");
    for (n, (_, id, name, reference)) in ORDER.iter().enumerate() {
        let shape = drop(&mut s, reference, 1.0 + (n % 10) as f64, 1.0 + (n / 10) as f64);
        let doc = s.document().unwrap();
        let at = doc.find_shape(Owner::Page(page(&s)), shape).unwrap();
        let master = doc.shape(&at).unwrap().master.unwrap();
        assert_eq!(doc.master(master).unwrap().name.as_deref(), Some(*name), "{reference} is {id}");
    }
}

// ----: the units ------------------------------------------------------------------------------------------------------------------

#[test]
#[expect(clippy::cast_precision_loss, reason = "the stencil's masters are a small count, exact in f64")]
fn ku_r5_with_no_us_file_known_each_master_drops_at_its_metric_size_in_a_us_drawing_too() {
    for units in ["us", "metric"] {
        let mut s = blank(units);
        for (n, (vector, name, w, h, _, _)) in SIZES.iter().enumerate() {
            let shape = drop(&mut s, id_named(name), 0.5 + (n % 10) as f64, 0.5 + (n / 10) as f64);
            let f = shape_frame(s.document().unwrap(), page(&s), shape).unwrap();
            assert!(
                (f.width * MM - w).abs() < 0.006 && (f.height * MM - h).abs() < 0.006,
                "{units} master {vector}: {} × {} mm",
                f.width * MM,
                f.height * MM
            );
        }
    }
}

// ---- the M20 vectors --------------------------------------------------------------------------------------------------------------------

#[test]
fn m20_each_master_drops_at_its_size_with_its_four_points_and_its_one_menu_item_checked() {
    let mut bad = Vec::new();
    for (((vector, name, w, h, w_in, h_in), (points_vector, want_points)), (menu_vector, want_menu)) in SIZES.iter().zip(POINTS).zip(MENUS) {
        let mut s = blank("metric");
        let id = drop(&mut s, id_named(name), 4.0, 4.0);
        let (doc, p) = (s.document().unwrap().clone(), page(&s));
        let f = shape_frame(&doc, p, id).unwrap();
        if (f.width * MM - w).abs() >= 0.006
            || (f.height * MM - h).abs() >= 0.006
            || (f.width - w_in).abs() >= 1e-4
            || (f.height - h_in).abs() >= 1e-4
        {
            bad.push(format!("master {vector} V1 {name}: a box of {:.3} × {:.3} mm", f.width * MM, f.height * MM));
        }
        let share = |x: f64, y: f64| ((x - (f.pin_x - f.width / 2.0)) / f.width, (y - (f.pin_y - f.height / 2.0)) / f.height);
        let got: Vec<(f64, f64)> = connection_points(&doc, p, id).iter().map(|pt| share(pt.x, pt.y)).collect();
        let near = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6;
        if got.len() != 4 || !got.iter().zip(want_points).all(|(a, b)| near(*a, b)) {
            bad.push(format!("master {points_vector} V2 {name}: points at {got:?}"));
        }
        let items = menu(&mut s, id);
        let labels: Vec<&str> = items.iter().map(|(l, ..)| l.as_str()).collect();
        if labels != want_menu || !items.iter().all(|(.., checked)| *checked) {
            bad.push(format!("master {menu_vector} V3 {name}: items {items:?}"));
        }
    }
    assert!(bad.is_empty(), "{} vectors fail:\n{}", bad.len(), bad.join("\n"));
}

// ---- the group: -----------------------------------------------------------------------------------------

#[test]
#[expect(clippy::cast_precision_loss, reason = "the stencil's masters are a small count, exact in f64")]
fn each_master_is_a_group_of_two_members_with_the_locks_the_rows_and_no_typed_words_on_drop() {
    let mut s = blank("metric");
    for (n, (_, id, name, _)) in ORDER.iter().enumerate() {
        let shape = drop(&mut s, id, 0.5 + (n % 10) as f64, 0.5 + (n / 10) as f64);
        let (doc, p) = (s.document().unwrap(), page(&s));
        let names: Vec<String> = members(doc, p, shape).into_iter().map(|(_, n)| n).collect();
        assert_eq!(names, ["Body", "Drawing"], "{id}: a group of two members");
        for lock in ["LockAspect", "LockGroup", "LockFormat"] {
            assert_eq!(direct(doc, p, shape, lock), 1.0, "{id}: {lock}");
        }
        for zero in ["ObjType", "GlueType", "ShapeRouteStyle", "ConFixedCode", "ConLineJumpCode"] {
            assert_eq!(direct(doc, p, shape, zero), 0.0, "{id}: {zero}");
        }
        assert!((direct(doc, p, shape, "LineWeight") * 72.0 - 0.75).abs() < 1e-9, "{id}: line 0.75 pt");
        assert_eq!(user(doc, p, shape, "Unlabelled"), Some(0.0), "{id}: labelled on drop");
        assert_eq!(user(doc, p, shape, "msvDisableCustomConnectionPoints"), Some(1.0), "{id}");
        let drawing = member(doc, p, shape, "Drawing");
        assert!(shown(doc, p, drawing).trim().is_empty() && shown(doc, p, shape).trim().is_empty(), "{id}: no typed words on drop");
        let body = member(doc, p, shape, "Body");
        assert!(!shown(doc, p, body).trim().is_empty(), "{id}: the label of the set's labelled form, {name}");
        assert!(!shown_sections(doc, p, body).is_empty() && !shown_sections(doc, p, drawing).is_empty(), "{id}: both paints draw");
        assert!(
            shown_sections(doc, p, drawing).len() <= 8 && shown_sections(doc, p, body).len() <= 8,
            "{id}: eight sections a member, as a tile reads"
        );
    }
}

#[test]
fn ku_c6_typed_words_stand_under_the_picture_in_the_specs_block() {
    for (master, width) in [("pod", 1.412), ("kubelet", 1.286)] {
        let mut s = blank("metric");
        let shape = drop(&mut s, id_named(master), 3.0, 3.0);
        let (doc, p) = (s.document().unwrap(), page(&s));
        assert_eq!(direct(doc, p, shape, "IsTextEditTarget"), 0.0, "typing on the group goes to its member");
        let drawing = member(doc, p, shape, "Drawing");
        let (w, h) = (direct(doc, p, shape, "Width"), direct(doc, p, shape, "Height"));
        assert!((direct(doc, p, drawing, "TxtPinX") - 0.5 * w).abs() < 1e-9);
        assert!((direct(doc, p, drawing, "TxtPinY") + 0.109 * h).abs() < 1e-9);
        assert!((direct(doc, p, drawing, "TxtWidth") - width * w).abs() < 1e-9, "{master}");
        assert!((direct(doc, p, drawing, "TxtHeight") - 0.218 * h).abs() < 1e-9);
        assert!(
            (direct(doc, p, drawing, "TxtWidth") - 1.0).abs() < 0.002 && (direct(doc, p, drawing, "TxtHeight") - 0.15).abs() < 0.001,
            "1 × 0.15 in"
        );
        let size = cell(doc, p, drawing, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Size")).unwrap();
        assert!((size * 72.0 - 9.0).abs() < 1e-9, "9 pt");
        for margin in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"] {
            assert_eq!(direct(doc, p, drawing, margin), 0.0);
        }
        run(&mut s, "shape.set_text", json!({ "id": drawing, "text": "web" }));
        assert_eq!(shown(s.document().unwrap(), p, drawing), "web");
    }
}

// ----: Labelled/Unlabelled -------------------------------------------------------------------------------------------------

#[test]
fn labelled_unlabelled_switches_the_form_in_one_undo_step_and_keeps_the_user_rows() {
    for master in ["pod", "api", "control-plane", "ds"] {
        let mut s = blank("metric");
        let shape = drop(&mut s, id_named(master), 3.0, 3.0);
        let p = page(&s);
        let (body, drawing) = {
            let doc = s.document().unwrap();
            (member(doc, p, shape, "Body"), member(doc, p, shape, "Drawing"))
        };
        let doc = s.document().unwrap();
        let (label, labelled) = (shown(doc, p, body), shown_sections(doc, p, drawing));
        assert!(!label.is_empty(), "{master}: labelled on drop");
        let items = menu(&mut s, shape);
        assert_eq!(items.len(), 1);
        let (_, row, checked) = items[0].clone();
        assert!(checked, "{master}: checked while labelled");
        let steps = snapshot(&s).undo_steps;
        run(&mut s, "shape.run_action", json!({ "id": shape, "row": row }));
        let doc = s.document().unwrap();
        assert_eq!(user(doc, p, shape, "Unlabelled"), Some(1.0), "{master}");
        assert_eq!(shown(doc, p, body), "", "{master}: the label is hidden");
        let unlabelled = shown_sections(doc, p, drawing);
        if master == "api" {
            assert_eq!(unlabelled, labelled, "{master}: the set has no unlabelled form, so the picture stays");
        } else {
            assert!(
                !unlabelled.is_empty() && unlabelled.iter().all(|ix| !labelled.contains(ix)),
                "{master}: the other form's sections {labelled:?} -> {unlabelled:?}"
            );
        }
        assert_eq!(snapshot(&s).undo_steps, steps + 1, "{master}: one undo step");
        assert!(!menu(&mut s, shape)[0].2, "{master}: unchecked while unlabelled");
        // Back again, then undo twice.
        run(&mut s, "shape.run_action", json!({ "id": shape, "row": row }));
        let doc = s.document().unwrap();
        assert_eq!(
            (user(doc, p, shape, "Unlabelled"), shown(doc, p, body), shown_sections(doc, p, drawing)),
            (Some(0.0), label.clone(), labelled.clone())
        );
        assert_eq!(snapshot(&s).undo_steps, steps + 2);
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(user(s.document().unwrap(), p, shape, "Unlabelled"), Some(1.0));
        run(&mut s, "edit.undo", json!({}));
        let doc = s.document().unwrap();
        assert_eq!((user(doc, p, shape, "Unlabelled"), shown(doc, p, body)), (Some(0.0), label));
        assert_eq!(user(doc, p, shape, "msvDisableCustomConnectionPoints"), Some(1.0), "{master}: the other row as it was");
        // An item the shape does not have is refused, and nothing changes.
        let before = snapshot(&s);
        assert!(s.execute("shape.run_action", &json!({ "id": shape, "row": "NoSuchRow" })).is_err());
        assert_eq!((snapshot(&s).undo_steps, snapshot(&s).document == before.document), (before.undo_steps, true));
    }
}

// ---- the lazy catalogue -------------------------------------------------------------------------------------------------------------------

#[test]
fn listing_and_searching_the_stencil_build_no_master_and_a_drop_builds_one() {
    let mut s = blank("metric");
    work::reset();
    run(&mut s, "stencil.open", json!({ "id": STENCIL }));
    run(&mut s, "stencil.list", json!({}));
    for text in ["pod", "k8s", "ingress", "cronjob"] {
        run(&mut s, "stencil.search", json!({ "text": text }));
    }
    let c = work::counts();
    assert_eq!((c.geometry, c.masters), (0, 0), "a listing and a search make no master: {c:?}");
    drop(&mut s, "kubernetes.svc", 3.0, 3.0);
    assert_eq!(work::counts().masters, 1, "a drop makes its master alone: {:?}", work::counts());
}

fn seen(doc: &Document, p: u32, id: u32) -> Seen {
    let f = shape_frame(doc, p, id).unwrap();
    let names = members(doc, p, id).into_iter().map(|(_, n)| n).collect();
    let (body, drawing) = (member(doc, p, id, "Body"), member(doc, p, id, "Drawing"));
    (
        ((f.width * 1e6).round() / 1e6, (f.height * 1e6).round() / 1e6),
        names,
        shown(doc, p, body),
        shown_sections(doc, p, drawing),
        user(doc, p, id, "Unlabelled"),
    )
}

#[test]
#[expect(clippy::cast_precision_loss, reason = "the four sample masters are small, exact in f64")]
fn a_dropped_icon_reopens_from_diacraft_vsdx_and_odg_in_both_forms() {
    for ext in ["diacraft", "vsdx", "odg"] {
        let mut s = blank("metric");
        let mut want = Vec::new();
        for (n, master) in ["pod", "api", "sts", "control"].into_iter().enumerate() {
            for unlabelled in [false, true] {
                let x = 1.0 + n as f64 * 1.5;
                let id = drop(&mut s, id_named(master), x, if unlabelled { 3.0 } else { 1.0 });
                if unlabelled {
                    let row = menu(&mut s, id)[0].1.clone();
                    run(&mut s, "shape.run_action", json!({ "id": id, "row": row }));
                }
                want.push((id, master, unlabelled, seen(s.document().unwrap(), page(&s), id)));
            }
        }
        let dir = Dir::new();
        let path = dir.path(&format!("kubernetes.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({ "path": path }));
        let p = page(&back);
        for (id, master, unlabelled, before) in want {
            let after = seen(back.document().unwrap(), p, id);
            assert_eq!(after, before, "{ext} {master} (unlabelled: {unlabelled})");
            // The item still switches the form.
            let row = menu(&mut back, id)[0].1.clone();
            run(&mut back, "shape.run_action", json!({ "id": id, "row": row }));
            let turned = seen(back.document().unwrap(), p, id);
            assert_eq!(turned.4, Some(if unlabelled { 0.0 } else { 1.0 }), "{ext} {master}: the item works after a reopen");
            assert_eq!(turned.2.is_empty(), !unlabelled, "{ext} {master}: the label follows");
        }
    }
}
