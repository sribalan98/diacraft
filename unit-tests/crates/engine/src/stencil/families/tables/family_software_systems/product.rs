//! The system, program and website family through the commands a person and a program use: the site map node and its link form,
//! the COM object and the vtable, the flowchart shape's kinds, the array, the web page, every declared menu row run as one undo step, and saves.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SheetRef};
use serde_json::{Value, json};

use crate::Session;
use crate::stencil::family_software_systems::fixtures::all;
use crate::stencil::find_master;

/// The masters an `.odg` save refuses: none, as the family draws no one-dimensional group.
const ODG_REFUSED: [&str; 0] = [];

fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

fn blank() -> Session {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({ "units": "metric" }));
    s
}

fn page(s: &Session) -> u32 {
    s.document().unwrap().pages.iter().find(|p| !p.background).unwrap().id
}

fn drop(s: &mut Session, master: &str) -> u32 {
    let page = page(s);
    let stencil = master.split('.').next().unwrap();
    let answer = run(s, "shape.drop", json!({ "stencil": stencil, "master": master, "x": 4.0, "y": 4.0, "page": page }));
    assert!(answer.get("opens").is_none(), "{master}: a drop by program opens nothing: {answer}");
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// A cell of shape `id` (or of its member at `member`), worked out.
fn number(doc: &Document, page: u32, id: u32, member: Option<u32>, addr: &CellAddr) -> Option<f64> {
    let mut at = doc.find_shape(Owner::Page(page), id)?;
    if let Some(k) = member {
        at = at.child(k);
    }
    Resolver::new(doc).resolve(&SheetRef::Shape(at), addr)?.value.cell?.value.as_ref()?.number()
}

fn steps_of(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

fn items(s: &mut Session, id: u32) -> Vec<Value> {
    run(s, "shape.actions", json!({ "id": id }))["items"].as_array().unwrap().clone()
}

// ---- the site map node ------------------------------------------------------------------------------------------------------------------

#[test]
fn a_node_is_a_group_of_five_on_its_layer_with_a_hyperlink_and_four_unknown_rows() {
    for master in ["web-site-map.html", "web-site-map.applet", "web-site-map.html-links", "web-site-map.off-page-connector"] {
        let mut s = blank();
        let id = drop(&mut s, master);
        let p = page(&s);
        let doc = s.document().unwrap();
        let shape = doc.find_shape(Owner::Page(p), id).and_then(|at| doc.shape(&at)).unwrap();
        assert_eq!(shape.children.len(), 5, "{master}: five members");
        let fields = run(&mut s, "shapedata.list", json!({ "id": id, "hidden": true }));
        let rows: Vec<(&str, &str)> =
            fields["fields"].as_array().unwrap().iter().map(|f| (f["label"].as_str().unwrap(), f["value"].as_str().unwrap_or(""))).collect();
        assert_eq!(rows, [("Title", "Unknown"), ("Error", "Unknown"), ("File size", "Unknown"), ("Last modification date", "Unknown")], "{master}");
        let links = run(&mut s, "hyperlink.list", json!({ "id": id }));
        assert_eq!(links["links"].as_array().map(Vec::len), Some(1), "{master}: one hyperlink: {links}");
        let doc = s.document().unwrap();
        let layers = crate::draw::layers::lists_of(doc, p, &[id]).unwrap();
        let named = crate::draw::layers::read_layers(doc, p).unwrap();
        let on: Vec<&str> = layers[0].iter().filter_map(|ix| named.iter().find(|l| l.ix == *ix).map(|l| l.name.as_str())).collect();
        assert_eq!(on, ["Web Site Map Shapes"], "{master}");
        let user = |name: &str| number(doc, p, id, None, &CellAddr::in_row("User", None, RowKey::name(name), "Value"));
        let link_form = master.ends_with("-links");
        assert_eq!(user("WebDiagramShape"), Some(if link_form { 2.0 } else { 1.0 }), "{master}");
        assert_eq!(user("Discovered"), Some(0.0), "{master}");
        assert!((user("IconWidth").unwrap() - 6.0 / 25.4).abs() < 1e-9, "{master}");
    }
}

#[test]
fn a_nodes_menu_shows_the_site_map_rows_greyed_and_its_text_and_properties_items_last() {
    let mut s = blank();
    let id = drop(&mut s, "web-site-map.html");
    let menu = items(&mut s, id);
    let shown: Vec<(&str, bool)> = menu.iter().map(|i| (i["label"].as_str().unwrap(), i["enabled"].as_bool().unwrap())).collect();
    // The hyperlink items shown and disabled, Modify Shape Text and Properties enabled, Properties last.
    assert_eq!(
        shown,
        [
            ("Configure Hyperlinks...", false),
            ("Refresh Hyperlink", false),
            ("Refresh Parent of Hyperlink", false),
            ("Jump to Original", false),
            ("Modify Shape Text...", true),
            ("Properties", true)
        ],
        "{menu:?}"
    );
    // The hidden rows stay on the shape, so a save keeps them.
    let doc = s.document().unwrap();
    let p = page(&s);
    let tag = doc.find_shape(Owner::Page(p), id).and_then(|at| doc.shape(&at)).unwrap();
    let master = doc.master(tag.master.unwrap()).unwrap();
    let actions = master.shapes.get(0).unwrap().sheet.sections.iter().find(|s| s.name.as_str() == "Actions").unwrap();
    let names: Vec<String> = actions.rows.iter().filter_map(|r| r.name.as_deref().map(str::to_owned)).collect();
    assert_eq!(names, (1..=15).map(|n| format!("Row_{n}")).collect::<Vec<_>>(), "the fifteen rows are kept");
    let tagged: Vec<String> = actions
        .rows
        .iter()
        .filter(|r| r.cells.contains_key(&diacraft_doc::CellName::new("TagName")))
        .filter_map(|r| r.name.as_deref().map(str::to_owned))
        .collect();
    assert_eq!(tagged, ["Row_3", "Row_6", "Row_8", "Row_10", "Row_12"]);
}

#[test]
fn a_link_form_drops_by_id_and_stands_in_no_listing() {
    let mut s = blank();
    run(&mut s, "stencil.open", json!({ "id": "web-site-map" }));
    let all_listed = run(&mut s, "stencil.list", json!({}));
    let opened = all_listed["stencils"].as_array().unwrap().iter().find(|e| e["id"] == "web-site-map").unwrap().clone();
    let listed: Vec<&str> = opened["masters"].as_array().unwrap().iter().filter_map(|m| m["id"].as_str()).collect();
    for sys in all().filter(|s| s.facts.id.ends_with("-links")) {
        assert!(!listed.contains(&sys.facts.id), "{}", sys.facts.id);
        assert!(find_master(sys.facts.id).unwrap().is_hidden());
        drop(&mut s, sys.facts.id);
    }
    let found = run(&mut s, "stencil.search", json!({ "text": "html links" }));
    assert!(!found.to_string().contains("web-site-map.html-links"), "a search answers no hidden master: {found}");
}

#[test]
fn a_drawing_whose_node_master_bears_the_reference_name_keeps_it_and_a_drop_by_that_name_is_an_applet() {
    let old = concat!("Ja", "va");
    let mut s = blank();
    drop(&mut s, "web-site-map.applet");
    s.edit_view("test", |doc: &mut Document| {
        let master = doc.masters.get_mut(0).unwrap();
        Arc::make_mut(master).name = Some(Arc::from(old));
        Ok(((), true))
    })
    .unwrap();
    let dir = std::env::temp_dir().join(format!("b06-systems-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("site.vsdx");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let mut back = Session::new();
    run(&mut back, "file.open", json!({ "path": path }));
    assert!(back.document().unwrap().masters.iter().any(|m| m.name.as_deref() == Some(old)), "the file keeps its master's name");
    let p = page(&back);
    let answer = run(&mut back, "shape.drop", json!({ "master": old, "x": 5.0, "y": 5.0, "page": p }));
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    let doc = back.document().unwrap();
    let shape = doc.find_shape(Owner::Page(p), id).and_then(|at| doc.shape(&at)).unwrap();
    let guid = doc.master(shape.master.unwrap()).unwrap().raw.get("BaseID").map(str::to_owned);
    assert_eq!(guid.as_deref(), Some(find_master("web-site-map.applet").unwrap().guid().as_str()), "the reference's name drops the Applet node");
    std::fs::remove_dir_all(&dir).unwrap();
}

// ---- COM and OLE ---------------------------------------------------------------------------------------------------------------------

#[test]
fn co_v2_a_com_object_has_31_points_11_interface_handles_and_its_style_row() {
    let mut s = blank();
    let id = drop(&mut s, "com-ole.com-object");
    let p = page(&s);
    assert_eq!(crate::draw::connection_points(s.document().unwrap(), p, id).len(), 31);
    let controls = run(&mut s, "shape.controls", json!({ "id": id }));
    let tips: Vec<&str> = controls["handles"].as_array().unwrap().iter().filter_map(|h| h["tip"].as_str()).collect();
    assert_eq!(tips, ["Reposition Interface"; 11], "{controls}");
    let fields = run(&mut s, "shapedata.list", json!({ "id": id }));
    assert_eq!(fields["fields"][0]["value"], "COM Style 2", "{fields}");
    // An interface dragged out of the box is drawn, and its point follows its handle.
    let moved = run(&mut s, "shape.move_control", json!({ "id": id, "row": "Row_2", "dx": 0.6, "dy": 0.0 }));
    assert_eq!(moved["changed"], true, "{moved}");
    let doc = s.document().unwrap();
    let handle = (moved["x"].as_f64().unwrap(), moved["y"].as_f64().unwrap());
    let point = crate::draw::connection_points(doc, p, id).into_iter().nth(21).unwrap();
    assert!((point.x - handle.0).abs() < 1e-6 && (point.y - handle.1).abs() < 1e-6, "{point:?} {handle:?}");
}

#[test]
fn co_v3_a_vtable_dropped_by_program_opens_no_dialog_and_holds_sixteen_cells() {
    let mut s = blank();
    let id = drop(&mut s, "com-ole.vtable");
    let p = page(&s);
    let cells = number(s.document().unwrap(), p, id, None, &CellAddr::in_row("User", None, RowKey::name("Cells"), "Value"));
    assert_eq!(cells, Some(16.0));
    let fields = run(&mut s, "shapedata.list", json!({ "id": id }));
    assert_eq!(fields["fields"][0]["value"], "16");
    // Set Number of Cells asks for the row a window opens; a program is told so and nothing changes.
    let before = s.document().unwrap().clone();
    let ran = run(&mut s, "shape.run_action", json!({ "id": id, "row": "Row_1" }));
    assert!(ran.to_string().contains("ask_shape_data"), "{ran}");
    assert_eq!(s.document().unwrap(), &before);
    // Four cells: three dividers drawn.
    run(&mut s, "shapedata.set", json!({ "id": id, "row": "step", "value": "4" }));
    let cells = number(s.document().unwrap(), p, id, None, &CellAddr::in_row("User", None, RowKey::name("Cells"), "Value"));
    assert_eq!(cells, Some(4.0));
}

// ---- Language Level Shapes -----------------------------------------------------------------------------------------------------------

#[test]
fn ll_v2_choosing_decision_ticks_it_unticks_process_and_draws_the_diamond() {
    let mut s = blank();
    let id = drop(&mut s, "language-level.flowchart-shapes");
    let p = page(&s);
    let ticked = |s: &mut Session| -> Vec<String> {
        items(s, id).iter().filter(|i| i["checked"] == true).map(|i| i["label"].as_str().unwrap().to_owned()).collect()
    };
    assert_eq!(ticked(&mut s), ["Process"]);
    let undo_before = steps_of(&s);
    let ran = run(&mut s, "shape.run_action", json!({ "id": id, "row": "Row_2" }));
    assert_eq!(ran["changed"], true, "{ran}");
    assert_eq!(steps_of(&s), undo_before + 1, "one undo step");
    assert_eq!(ticked(&mut s), ["Decision"]);
    let doc = s.document().unwrap();
    let shown: Vec<f64> = (0..4).map(|ix| number(doc, p, id, None, &CellAddr::in_section("Geometry", Some(ix), "NoShow")).unwrap()).collect();
    assert_eq!(shown, [1.0, 0.0, 1.0, 1.0], "the diamond alone is drawn");
}

// ---- Memory Objects, Conceptual Web Site --------------------------------------------------------------------------------------------

#[test]
fn mo_v2_an_array_has_26_points_and_an_adjust_cell_width_handle() {
    let mut s = blank();
    let id = drop(&mut s, "memory-objects.array");
    assert_eq!(crate::draw::connection_points(s.document().unwrap(), page(&s), id).len(), 26);
    let controls = run(&mut s, "shape.controls", json!({ "id": id }));
    assert_eq!(controls["handles"][0]["tip"], "Adjust Cell Width", "{controls}");
}

#[test]
fn cw_v2_a_web_page_is_24_by_12_mm_says_page_and_holds_its_least_width() {
    let mut s = blank();
    let id = drop(&mut s, "conceptual-web-site.web-page");
    let p = page(&s);
    let doc = s.document().unwrap();
    let frame = crate::draw::shape_frame(doc, p, id).unwrap();
    assert!((frame.width - 24.0 / 25.4).abs() < 1e-9 && (frame.height - 12.0 / 25.4).abs() < 1e-9, "{frame:?}");
    assert_eq!(crate::draw::text_view(doc, p, id).unwrap().chars, "Page");
    let least = number(doc, p, id, None, &CellAddr::in_row("User", None, RowKey::name("min_width"), "Value")).unwrap();
    assert!((least - 12.3836 / 25.4).abs() < 1e-6, "{least}");
}

// ---- every declared menu row ----------------------------------------------------------------------------------------------------------

#[test]
fn every_menu_row_with_an_effect_runs_as_one_undo_step_and_a_row_with_none_is_refused_and_changes_nothing() {
    for sys in all() {
        let Some(catalog) = find_master(sys.facts.id).and_then(|m| m.catalog()) else { continue };
        for row in catalog.actions.iter().filter(|r| r.invisible == crate::stencil::look::Flag::Off && r.disabled == crate::stencil::look::Flag::Off)
        {
            let mut s = blank();
            let id = drop(&mut s, sys.facts.id);
            let (before, steps) = (s.document().unwrap().clone(), steps_of(&s));
            let what = format!("{} {}", sys.facts.id, row.row);
            match s.execute("shape.run_action", &json!({ "id": id, "row": row.row })) {
                Ok(answer) if answer.get("opens").is_some() => {
                    assert_eq!(s.document().unwrap(), &before, "{what}: a dialog's item writes nothing");
                    assert_eq!(steps_of(&s), steps, "{what}");
                }
                Ok(answer) => {
                    assert!(row.does.is_some(), "{what}: ran with no effect declared: {answer}");
                    let changed = answer["changed"] == true;
                    assert_eq!(steps_of(&s), steps + usize::from(changed), "{what}: one undo step: {answer}");
                }
                Err(e) => {
                    assert!(row.does.is_none() && row.action.is_none(), "{what}: {e}");
                    assert_eq!(s.document().unwrap(), &before, "{what}: a refused item changes nothing");
                    assert_eq!(steps_of(&s), steps, "{what}");
                }
            }
        }
    }
}

// ---- saves ----------------------------------------------------------------------------------------------------------------------------

#[test]
fn every_master_saves_and_reopens_as_diacraft_and_vsdx_with_its_master_and_points() {
    let dir = std::env::temp_dir().join(format!("b06-systems-saves-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for sys in all() {
        for ext in ["diacraft", "vsdx"] {
            let mut s = blank();
            let id = drop(&mut s, sys.facts.id);
            let path = dir.join(format!("x.{ext}"));
            run(&mut s, "file.save_as", json!({ "path": path }));
            let mut back = Session::new();
            run(&mut back, "file.open", json!({ "path": path }));
            let (made, read) = (s.document().unwrap(), back.document().unwrap());
            let (p, q) = (page(&s), page(&back));
            let what = format!("{} as {ext}", sys.facts.id);
            let a = crate::draw::connection_points(made, p, id);
            let b = crate::draw::connection_points(read, q, id);
            assert_eq!(a.len(), b.len(), "{what}: points");
            for (x, y) in a.iter().zip(&b) {
                assert!((x.x - y.x).abs() < 1e-6 && (x.y - y.y).abs() < 1e-6, "{what}: {x:?} {y:?}");
            }
            let master = |doc: &Document, page: u32| {
                let shape = doc.find_shape(Owner::Page(page), id).and_then(|at| doc.shape(&at)).unwrap();
                doc.master(shape.master.unwrap()).unwrap().unique_id.clone()
            };
            assert_eq!(master(made, p), master(read, q), "{what}: the master's GUID");
            let fa = crate::draw::shape_frame(made, p, id).unwrap();
            let fb = crate::draw::shape_frame(read, q, id).unwrap();
            assert!((fa.width - fb.width).abs() < 1e-6 && (fa.height - fb.height).abs() < 1e-6, "{what}: {fa:?} {fb:?}");
        }
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn every_master_saves_as_odg_and_reads_back_with_its_points() {
    let dir = std::env::temp_dir().join(format!("b06-systems-odg-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut refused = Vec::new();
    for sys in all() {
        let mut s = blank();
        let id = drop(&mut s, sys.facts.id);
        let path = dir.join("x.odg");
        let _ = std::fs::remove_file(&path);
        match s.execute("file.save_as", &json!({ "path": path })) {
            Ok(_) => {
                let mut back = Session::new();
                run(&mut back, "file.open", json!({ "path": path }));
                let (made, read) = (s.document().unwrap(), back.document().unwrap());
                let a = crate::draw::connection_points(made, page(&s), id);
                let b = crate::draw::connection_points(read, page(&back), id);
                assert_eq!(a.len(), b.len(), "{} as odg: points", sys.facts.id);
            }
            Err(e) => {
                assert!(!path.exists(), "{}: a refused save writes nothing", sys.facts.id);
                assert!(!e.to_string().is_empty());
                refused.push(sys.facts.id);
            }
        }
    }
    assert_eq!(refused, ODG_REFUSED, "the masters an .odg save refuses");
    std::fs::remove_dir_all(&dir).unwrap();
}
