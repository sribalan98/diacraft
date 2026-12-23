use diacraft_doc::Master;

/// Masters of every group of series and the identity each has: Basic Shapes and the Basic Flowchart, every other library of the first batches, the two-digit series of the second batch,
/// the Embellishments at series 40 and the hidden line end. A master that was renewed or rebuilt holds the one it writes now, which still spells its series.
const IDENTITIES: [(&str, &str); 17] = [
    ("rectangle", "{D1AC0001-0000-4000-8000-000000000039}"),
    ("trapezoid", "{D1AC0001-0000-4000-8000-000000000047}"),
    ("process", "{D1AC0002-0000-4000-8000-000000000001}"),
    ("decorative.star-5", "{D1AC0004-0000-4000-8000-000000000020}"),
    ("arrows.right", "{D1AC0005-0000-4000-8000-000000000025}"),
    ("gane-sarson.data-flow", "{D1AC0006-0000-4000-8000-000000000009}"),
    ("xfunc.separator", "{D1AC0007-0000-4000-8000-000000000009}"),
    ("orgchart.vacancy", "{D1AC0008-0000-4000-8000-000000000018}"),
    ("uml-usecase.actor", "{D1AC000A-0000-4000-8000-000000000019}"),
    ("uml-sequence.lifeline", "{D1AC000B-0000-4000-8000-000000000014}"),
    ("bpmn.task", "{D1AC000F-0000-4000-8000-00000000002E}"),
    ("network.router", "{D1AC0011-0000-4000-8000-000000000001}"),
    ("computers.storage", "{D1AC0012-0000-4000-8000-000000000029}"),
    ("chen.entity", "{D1AC0015-0000-4000-8000-00000000000C}"),
    ("embellishments.tide-spandrel", "{D1AC0028-0000-4000-8000-000000000001}"),
    ("embellishments.silt-chain", "{D1AC0028-0000-4000-8000-000000000012}"),
    ("line-end.filled-diamond", "{D1AC0016-0000-4000-8000-000000000001}"),
];

#[test]
fn a_master_is_copied_in_once_and_found_again() {
    use super::super::{Units, ensure_master, find_master};
    use diacraft_doc::Document;
    let mut doc = Document::new_blank();
    let rect = find_master("rectangle").unwrap();
    let ellipse = find_master("ellipse").unwrap();
    let a = ensure_master(&mut doc, rect).unwrap();
    let b = ensure_master(&mut doc, ellipse).unwrap();
    assert_ne!(a, b);
    assert_eq!(ensure_master(&mut doc, rect).unwrap(), a, "the rectangle is already there");
    assert_eq!(doc.masters.len(), 2);
    let master = doc.master(a).unwrap();
    assert_eq!(master.name.as_deref(), Some("Rectangle"));
    // The `BaseID` is the master's fixed identity and the `UniqueID` is one of its own.
    assert!(
        master.unique_id.is_some()
            && master.raw.get("BaseID") == Some(rect.guid_for(Units::Us).as_str())
            && master.unique_id.as_deref() != master.raw.get("BaseID")
    );
    // Ids follow the highest one in use.
    let mut other = Document::new_blank();
    other.add_master(diacraft_doc::Master { id: 41, ..diacraft_doc::Master::default() }).unwrap();
    assert_eq!(ensure_master(&mut other, rect).unwrap(), 42);
}

#[test]
fn the_identities_of_a_sample_of_masters_are_the_text_they_are() {
    use super::super::*;
    for (id, want) in IDENTITIES {
        let master = find_any(id).unwrap_or_else(|| panic!("no master {id}"));
        assert_eq!(master.guid(), want, "{id}");
    }
    let decision = find_master("decision").unwrap();
    assert_eq!(decision.guid(), "{D1AC0002-0000-4000-8000-000000000002}", "the identity its two sizes are made from");
    assert_eq!(decision.guid_for(Units::Us), "{D1AC0002-0001-4000-8000-000000000002}");
    assert_eq!(decision.guid_for(Units::Metric), "{D1AC0002-0002-4000-8000-000000000002}");
    // A rebuilt master writes its new identity (UML Class's three classifiers, lists).
    let class = find_master("uml-class.class").unwrap();
    assert_eq!(class.guid(), "{D1AC0009-0000-4000-8000-00000000002A}");
    // Gave Process a size for each unit system, each with an identity made from the master's.
    let process = find_master("process").unwrap();
    assert_eq!(process.guid(), "{D1AC0002-0000-4000-8000-000000000001}");
    assert_eq!(process.guid_for(Units::Us), "{D1AC0002-0001-4000-8000-000000000001}");
    assert_eq!(process.guid_for(Units::Metric), "{D1AC0002-0002-4000-8000-000000000001}");
}

#[test]
fn a_family_adds_nothing_to_the_cost_of_a_list_and_a_lookup_reads_one_table() {
    use super::super::registry_tests::{run, session};
    use super::super::synthetic::registry::{self, OBSERVED};
    use super::super::{find_master, work};
    use serde_json::json;
    let _installed = registry::install();
    let mut s = session();
    find_master(OBSERVED).unwrap();
    work::reset();
    run(&mut s, "stencil.list", json!({}));
    find_master("Former Observed").unwrap();
    let c = work::counts();
    assert_eq!((c.masters, c.geometry), (0, 0), "{c:?}");
    assert_eq!(c.indexed, 0, "the index is made once: {c:?}");
}

#[test]
fn a_group_the_finisher_makes_drops_as_a_group_at_the_size_of_the_pages_units() {
    use super::super::Units;
    use super::super::registry_tests::{drop, id_of, inches, metric, near, number, page, session, spec};
    use super::super::synthetic::registry::{self, GROUP};
    use serde_json::json;
    let _installed = registry::install();
    let mut s = session();
    let p = page(&s);
    metric(&mut s, p);
    let answer = drop(&mut s, json!({"master": GROUP, "page": p, "x": 4.0, "y": 4.0}));
    let id = id_of(&answer);
    let doc = s.document().unwrap();
    let at = doc.find_shape(diacraft_doc::Owner::Page(p), id).unwrap();
    let shape = doc.shape(&at).unwrap();
    assert_eq!(shape.children.len(), 2, "the members are listed");
    let master = doc.master(shape.master.unwrap()).unwrap();
    assert_eq!(master.raw.get("BaseID"), Some(spec(GROUP).guid_for(Units::Metric).as_str()), "the master of the page's units");
    assert!(near(inches(&mut s, id, "Width"), 60.0 / 25.4) && near(inches(&mut s, id, "Height"), 30.0 / 25.4));
    assert!(near(number(&answer["width"]), 60.0 / 25.4), "{answer}");
}

#[test]
fn a_master_with_known_rows_and_one_observed_size_keeps_one_identity_and_one_size_on_every_page() {
    use super::super::registry_tests::{drop, id_of, inches, master_entry, metric, near, number, open, page, run, session, spec};
    use super::super::synthetic::registry::{self, OBSERVED, ONE};
    use serde_json::json;
    let _installed = registry::install();
    let mut s = session();
    let before = spec(OBSERVED).guid();
    assert_eq!(spec(OBSERVED).identities(), std::slice::from_ref(&before), "metadata alone makes no identity");
    assert!(!spec(OBSERVED).has_unit_sizes());
    let listed = master_entry(&open(&mut s, ONE), OBSERVED);
    assert!(listed.get("variants").is_none() && listed.get("units").is_none(), "no variant is claimed: {listed}");
    let observed = &listed["observed"];
    assert!(observed.get("us").is_none(), "{observed}");
    assert!(near(number(&observed["metric"]["width"]), 25.0 / 25.4) && near(number(&observed["metric"]["height"]), 10.0 / 25.4), "{observed}");
    let p = page(&s);
    let first = drop(&mut s, json!({"master": OBSERVED, "page": p, "x": 3.0, "y": 3.0}));
    metric(&mut s, p);
    let second = drop(&mut s, json!({"master": OBSERVED, "page": p, "x": 5.0, "y": 3.0}));
    assert_eq!(first["master"], second["master"], "one master in the drawing");
    assert_eq!(s.document().unwrap().masters.len(), 1);
    let master = s.document().unwrap().master(u32::try_from(first["master"].as_u64().unwrap()).unwrap()).unwrap().clone();
    assert_eq!(master.raw.get("BaseID"), Some(before.as_str()), "one identity (the `BaseID`; the `UniqueID` is a GUID of its own)");
    for answer in [&first, &second] {
        let id = id_of(answer);
        assert!(near(inches(&mut s, id, "Width"), 25.0 / 25.4) && near(inches(&mut s, id, "Height"), 10.0 / 25.4));
    }
    // The rows: Shape Data, the menu (a hidden row left out, a greyed one shown), the `User` rows at the built size and a formula worked out.
    let id = id_of(&first);
    let fields = run(&mut s, "shapedata.list", json!({"id": id, "page": p}));
    assert_eq!(fields["fields"].as_array().unwrap().iter().map(|f| f["row"].as_str().unwrap()).collect::<Vec<_>>(), ["Cost", "Owner"]);
    let menu = run(&mut s, "shape.actions", json!({"id": id, "page": p}));
    let shown: Vec<(&str, bool)> =
        menu["items"].as_array().unwrap().iter().map(|i| (i["row"].as_str().unwrap(), i["enabled"].as_bool().unwrap())).collect();
    assert_eq!(shown, [("Greyed", false), ("Properties", true)], "hidden rows are not on the menu, a greyed one is: {menu}");
    assert!(near(inches(&mut s, id, "User.DefaultWidth"), 25.0 / 25.4) && near(inches(&mut s, id, "User.DefaultHeight"), 10.0 / 25.4));
    assert!(near(inches(&mut s, id, "User.Twice"), 50.0 / 25.4), "settled");
    // A resize shows the row that is hidden while the width is the default.
    run(&mut s, "shape.resize", json!({"id": id, "page": p, "x": 1.0, "y": 1.0, "width": 2.0, "height": 1.0}));
    let menu = run(&mut s, "shape.actions", json!({"id": id, "page": p}));
    assert!(menu["items"].as_array().unwrap().iter().any(|i| i["row"] == "Restore"), "{menu}");
    // A row that declares an effect of DiaCraft's own holds the cells it says and no other: no `Disabled`, no `Action` formula, a tick; and the dialog of a drop is the catalogue's.
    let master = s.document().unwrap().masters.iter().next().unwrap().clone();
    let menu_rows = &master.shapes.get(0).unwrap().sheet.sections.iter().find(|s| s.name.as_str() == "Actions").unwrap().rows;
    let ticked = menu_rows.iter().find(|r| r.name.as_deref() == Some("Ticked")).unwrap();
    let held: Vec<&str> = ticked.cells.keys().map(diacraft_doc::CellName::as_str).collect();
    assert_eq!(held, ["Checked", "Invisible", "Menu"]);
    assert!(matches!(spec(OBSERVED).catalog().unwrap().on_drop, Some(crate::draw::actions::Dialog::LineEnds)));
    assert!(spec(OBSERVED).catalog().unwrap().actions.iter().any(|a| a.does.is_some()));
    // The layers are data for the drop's owner, and the unknown fields are said.
    assert_eq!(spec(OBSERVED).layers_in(None), ["Flowchart"]);
    assert_eq!(spec(OBSERVED).unknown(), ["the US size"]);
}

#[test]
fn a_drop_of_a_late_master_makes_only_that_master_and_a_second_drop_makes_none() {
    use super::super::lazy_tests::{page_of, session};
    use super::super::synthetic::{self, NEEDLE_ID, NEEDLE_NAME};
    use super::super::{find_master, work};
    use serde_json::json;
    let _installed = synthetic::install();
    let mut s = session();
    let page = page_of(&s);
    // The master is looked up once before: the index is made once, whatever asks first.
    assert!(find_master(NEEDLE_ID).is_some());
    work::reset();
    let first = s.execute("shape.drop", &json!({"master": NEEDLE_ID, "page": page, "x": 4.0, "y": 4.0})).unwrap();
    let c = work::counts();
    assert!(first["name"].as_str().unwrap().starts_with(NEEDLE_NAME), "{first}");
    assert_eq!((c.masters, c.geometry), (1, 1), "one master, and its geometry once: {c:?}");
    assert!(c.examined <= 4 * c.lookups, "{c:?}");
    work::reset();
    s.execute("shape.drop", &json!({"master": NEEDLE_ID, "page": page, "x": 2.0, "y": 2.0})).unwrap();
    assert_eq!((work::counts().masters, work::counts().geometry), (0, 0), "the drawing holds it: {:?}", work::counts());
}

#[test]
fn a_lookup_by_id_or_name_reads_a_handful_of_descriptors_however_late_the_master_is() {
    use super::super::synthetic::{self, NEEDLE_ID, NEEDLE_NAME};
    use super::super::{find_master, work};
    let _installed = synthetic::install();
    assert_eq!(find_master("rectangle").unwrap().id, "rectangle");
    work::reset();
    for _ in 0..100 {
        assert_eq!(find_master(NEEDLE_ID).unwrap().name, NEEDLE_NAME);
        assert_eq!(find_master("ZEPHYR  NEEDLE").map(|m| m.id), None, "two spaces are two separators");
        assert_eq!(find_master("Zephyr-Needle").map(|m| m.id), Some(NEEDLE_ID));
        assert!(find_master("no such master").is_none());
    }
    let c = work::counts();
    assert_eq!(c.lookups, 400);
    assert!(c.examined <= 4 * c.lookups, "a lookup reads at most four descriptors: {} for {} lookups", c.examined, c.lookups);
}

#[test]
fn two_masters_of_one_name_are_both_found_in_the_order_of_their_stencils_names() {
    use super::super::find_master;
    use super::super::lazy_tests::session;
    use super::super::synthetic::{self, SHARED_IDS, SHARED_NAME};
    use serde_json::json;
    let _installed = synthetic::install();
    let mut s = session();
    let answer = s.execute("stencil.search", &json!({"text": "shared gadget"})).unwrap();
    let ids: Vec<&str> =
        answer["results"].as_array().unwrap().iter().flat_map(|g| g["masters"].as_array().unwrap()).map(|m| m["id"].as_str().unwrap()).collect();
    assert_eq!(ids, SHARED_IDS);
    assert_eq!(find_master(SHARED_NAME).unwrap().id, SHARED_IDS[0], "a name two masters share is the first one's");
}

#[test]
fn the_data_flow_master_is_what_it_was_and_takes_the_end_its_spec_records() {
    use super::super::catalogue_tests::{dropped, effective, has_own_cell, sheet_of};
    use super::super::*;
    use diacraft_doc::Owner;
    let flow = find_master("gane-sarson.data-flow").unwrap();
    let look = flow.look().expect("a connector master has a look");
    // The Data Flow ends in end 13 (M13 and M19).
    assert_eq!(look.numbers(), (0, 13, 1));
    assert!(flow.is_connector() && !flow.is_fixed_1d());
    let (doc, page, id) = dropped(flow, 4.0, 4.0);
    let sheet = sheet_of(&doc, page, id);
    assert_eq!(effective(&doc, &sheet, "EndArrow"), Some(13.0));
    assert_eq!(effective(&doc, &sheet, "BeginArrow"), Some(0.0));
    assert!(!has_own_cell(&doc, page, id, "EndArrow"), "the instance inherits its end: it holds no `EndArrow`");
    assert!(has_own_cell(&doc, page, id, "BeginX") && has_own_cell(&doc, page, id, "EndX"), "its ends are its own");
    // It is a routed connector: DiaCraft's own route marker is on the instance.
    let at = doc.find_shape(Owner::Page(page), id).unwrap();
    let user = doc.shape(&at).unwrap().sheet.sections.iter().find(|s| s.name.as_str() == "User").expect("the route marker");
    assert!(user.rows.iter().any(|r| r.name.as_deref() == Some("DiaCraftRoute")));
}

#[test]
fn a_drop_into_a_drawing_that_holds_the_master_of_0_2_5_adds_the_new_master_beside_it() {
    use super::super::catalogue_tests::renewed::{CAT_R16, base_id, count, written_now};
    use diacraft_doc::Document;
    let mut wrong = Vec::new();
    for (_, id, series, was, given) in CAT_R16 {
        let spec = crate::stencil::find_any(id).unwrap_or_else(|| panic!("no master {id}"));
        let (old, now) = (base_id(series, was), written_now(id, series, given));
        let new = now.as_str();
        let mut doc = Document::new_blank();
        doc.add_master(held_master(&old)).unwrap();
        let added = crate::stencil::ensure_master(&mut doc, spec).unwrap();
        let base = doc.master(added).unwrap().raw.get("BaseID").map(str::to_owned);
        if added == 1 || base.as_deref() != Some(new) || count(&doc, &old) != 1 || count(&doc, new) != 1 {
            wrong.push(format!("{id}: master {added} with {base:?}, wanted a new one with {new} beside {old}"));
        }
    }
    assert!(wrong.is_empty(), "{} of 105 masters:\n{}", wrong.len(), wrong.join("\n"));
}

/// Basic Shapes' Rectangle holds no `ObjType` (item 1) and so writes a new identity (`meta/renewed.rs`): a drop into a drawing that
/// holds the Rectangle that held `ObjType` 1, on a page of either units, adds the new master beside it and leaves the old one the drawing's own.
#[test]
fn a_drop_of_the_rectangle_into_a_drawing_that_holds_the_one_with_objtype_1_adds_the_new_master_beside_it() {
    use super::super::catalogue_tests::renewed::count;
    use super::super::*;
    use crate::Session;
    use diacraft_doc::Document;
    use serde_json::json;
    for (units, variant, page_units) in [("us", 1_u16, Units::Us), ("metric", 2, Units::Metric)] {
        let old = format!("{{D1AC0001-{variant:04X}-4000-8000-000000000001}}");
        let new = format!("{{D1AC0001-{variant:04X}-4000-8000-000000000039}}");
        assert_eq!(crate::stencil::find_master("rectangle").unwrap().guid_for(page_units), new, "{units}: the identity Rectangle writes");
        let mut s = Session::new();
        s.execute("file.new", &json!({"units": units})).unwrap();
        s.edit_view("test", |doc: &mut Document| {
            let mut held = held_master(&old);
            held.id = doc.masters.iter().map(|m| m.id).max().unwrap_or(0) + 1;
            doc.add_master(held).unwrap();
            Ok(((), true))
        })
        .unwrap();
        let page = s.document().unwrap().pages.get(0).unwrap().id;
        let dropped = s.execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": 2.0, "y": 2.0})).unwrap();
        let doc = s.document().unwrap();
        assert_eq!((count(doc, &new), count(doc, &old)), (1, 1), "{units}: the new master beside the old one");
        let shape = doc.pages.get(0).unwrap().shapes.iter().find(|x| Some(u64::from(x.id)) == dropped["id"].as_u64()).unwrap();
        let master = doc.masters.iter().find(|m| Some(m.id) == shape.master).unwrap();
        assert_eq!(master.raw.get("BaseID"), Some(new.as_str()), "{units}: the drop draws from the new master");
        assert!(crate::stencil::builtin_of_master(&held_master(&old)).is_none(), "{units}: the Rectangle that held ObjType 1 is the drawing's own");
    }
}

#[test]
fn every_master_of_cat_r16_writes_its_new_identity_and_keeps_none_of_the_old() {
    use super::super::catalogue_tests::renewed::{CAT_R16, base_id, written_now};
    let mut wrong = Vec::new();
    for (stencil, id, series, was, given) in CAT_R16 {
        let spec = crate::stencil::find_any(id).unwrap_or_else(|| panic!("no master {id}"));
        let (old, now) = (base_id(series, was), written_now(id, series, given));
        let new = now.as_str();
        if spec.guid() != new || spec.identities() != [new.to_owned()] {
            wrong.push(format!("{id}: writes {} with {:?}, wanted {new} alone", spec.guid(), spec.identities()));
            continue;
        }
        assert!(!spec.has_unit_sizes(), "{id}: a renewed master has one size");
        assert_eq!(crate::stencil::stencil_of_guid(new), Some(stencil), "{id}: the stencil of the new identity");
        assert_eq!(crate::stencil::stencil_of_guid(&old), None, "{id}: the identity of 0.2.5 is no built-in master's");
        assert_eq!(crate::stencil::builtin_of_master(&held_master(new)).map(|m| m.id), Some(id), "{id}: a drawing's master of the new identity");
        assert!(crate::stencil::builtin_of_master(&held_master(&old)).is_none(), "{id}: the master of 0.2.5 is the drawing's own");
    }
    assert!(wrong.is_empty(), "{} of 105 masters:\n{}", wrong.len(), wrong.join("\n"));
}

/// A drawing's master that holds the `BaseID` `base`, with a `UniqueID` of its own.
fn held_master(base: &str) -> Master {
    use diacraft_doc::{Master, RawAttrs};
    use std::sync::Arc;
    let mut raw = RawAttrs::new();
    raw.push("BaseID", base);
    Master { id: 1, unique_id: Some(Arc::from("{5A1D0001-1111-4222-8333-000000000001}")), raw, ..Master::default() }
}

#[test]
fn concave_contours_leave_their_notches_unfilled() {
    use super::super::batch_tests::drop_at;
    use super::super::find_master;
    use super::super::flowchart_tests::{blank, px, render};
    for (id, empty) in [
        ("decorative.star-5", (0.08, 0.85)),
        ("decorative.cross", (0.1, 0.1)),
        ("decorative.ribbon", (0.04, 0.5)),
        ("decorative.heart", (0.5, 0.98)),
        ("arrows.right", (0.1, 0.1)),
        ("arrows.four-way", (0.1, 0.1)),
        ("arrows.bent", (0.4, 0.15)),
    ] {
        let mut s = blank();
        let spec = find_master(id).unwrap();
        drop_at(&mut s, id, 5.0, 4.0);
        let drawn = render(&s);
        assert_eq!(px(&drawn, 5.0 + (empty.0 - 0.5) * spec.width, 4.0 + (empty.1 - 0.5) * spec.height)[3], 0, "{id}: notch");
        assert!(drawn.skipped.is_empty());
    }
}

#[test]
fn every_new_node_resizes_rotates_copies_and_undoes_with_its_label() {
    use super::super::batch_tests::{batch, drop_at, near, shape};
    use super::super::flowchart_tests::{blank, instance_geometry, render, run};
    use crate::draw::text_view;
    use serde_json::json;
    let _legacy = super::super::synthetic::legacy::install();
    for spec in batch().filter(|spec| !spec.is_connector()) {
        let mut s = blank();
        let id = drop_at(&mut s, spec.id, 4.0, 4.0);
        let original = instance_geometry(s.document().unwrap(), id);
        run(&mut s, "shape.set_text", json!({"id":id,"text":spec.name}));
        run(&mut s, "shape.resize", json!({"id":id,"x":2.0,"y":2.0,"width":spec.width*2.0,"height":spec.height*0.5}));
        let resized = instance_geometry(s.document().unwrap(), id);
        // A rounded Process and a Bent Arrow keep parts of their figures in proportion to one side, which a resize of both does not scale.
        if !["legacy.gane-sarson.process", "arrows.bent"].contains(&spec.id) {
            for (a, b) in original.iter().zip(&resized) {
                for (old, new) in a.iter().zip(b) {
                    assert_eq!(old.0, new.0);
                    near(new.1, old.1 * 2.0);
                    near(new.2, old.2 * 0.5);
                }
            }
        }
        run(&mut s, "shape.rotate", json!({"ids":[id],"angle":30}));
        run(&mut s, "shape.flip", json!({"ids":[id],"axis":"horizontal"}));
        let before = s.document().unwrap().clone();
        let copy = run(&mut s, "shape.duplicate", json!({"ids":[id]}));
        let copied = u32::try_from(copy["ids"][0].as_u64().unwrap()).unwrap();
        assert_eq!(text_view(s.document().unwrap(), 1, copied).unwrap().chars, spec.name);
        assert_eq!(shape(&s, id).master, shape(&s, copied).master);
        let after = s.document().unwrap().clone();
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(s.document().unwrap(), &before);
        run(&mut s, "edit.redo", json!({}));
        assert_eq!(s.document().unwrap(), &after);
        let drawn = render(&s);
        assert!(drawn.skipped.is_empty(), "{}: {:?}", spec.id, drawn.skipped);
    }
}

#[test]
#[expect(clippy::cast_precision_loss, reason = "the batch's figures are a small count, exact in f64")]
fn mixed_batch_vsdx_roundtrip_retains_masters_geometry_text_and_connector_glue() {
    use super::super::batch_tests::{batch, drop_at, near, shape};
    use super::super::flowchart_tests::{Dir, blank, instance_geometry, num, render, run};
    use crate::Session;
    use crate::draw::text_view;
    use serde_json::json;
    let _legacy = super::super::synthetic::legacy::install();
    let mut s = blank();
    let mut ids = Vec::new();
    for (i, spec) in batch().enumerate() {
        let id = drop_at(&mut s, spec.id, 1.0 + (i % 5) as f64 * 2.0, 7.5 - (i / 5) as f64 * 1.7);
        run(&mut s, "shape.set_text", json!({"id":id,"text":if spec.is_connector(){"Order data"}else{spec.name}}));
        ids.push((id, spec));
    }
    let of = |id: &str| ids.iter().find(|(_, spec)| spec.id == id).unwrap().0;
    let (interface, process, flow) = (of("legacy.gane-sarson.interface"), of("legacy.gane-sarson.process"), of("legacy.gane-sarson.data-flow"));
    let doc = s.document().unwrap();
    near(num(doc, flow, "EndX") - num(doc, flow, "BeginX"), 1.5);
    near(num(doc, flow, "Height"), 0.0);
    near(num(doc, flow, "BeginArrow"), 0.0);
    near(num(doc, flow, "EndArrow"), 4.0);
    assert!(s.execute("shape.resize", &json!({"id":flow,"x":1,"y":1,"width":2,"height":1})).is_err());
    for (end, node) in [("begin", interface), ("end", process)] {
        run(&mut s, "connector.reconnect", json!({"id":flow,"end":end,"target":{"id":node}}));
    }
    let before_move = s.document().unwrap().clone();
    let end_y = num(s.document().unwrap(), flow, "EndY");
    run(&mut s, "shape.move", json!({"ids":[process],"dx":0,"dy":0.4}));
    near(num(s.document().unwrap(), flow, "EndY"), end_y + 0.4);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(s.document().unwrap(), &before_move);
    run(&mut s, "edit.redo", json!({}));
    let before = render(&s);
    assert!(before.skipped.is_empty(), "{:?}", before.skipped);
    let dir = Dir::new();
    let path = dir.path("batch.vsdx");
    run(&mut s, "file.save_as", json!({"path":path}));
    let mut reopened = Session::new();
    run(&mut reopened, "file.open", json!({"path":path}));
    let doc = reopened.document().unwrap();
    // The Organization Chart's masters are catalogued (their family's tests hold them), so the batch has six masters fewer.
    assert_eq!(doc.masters.len(), 13);
    assert_eq!(doc.page(1).unwrap().connects.len(), 2);
    for (id, spec) in &ids {
        assert_eq!(instance_geometry(s.document().unwrap(), *id), instance_geometry(doc, *id), "{}", spec.id);
        let master = doc.master(shape(&reopened, *id).master.unwrap()).unwrap();
        assert_eq!(master.unique_id.as_deref(), Some(spec.unique_id().as_str()), "{}: the master reopened keeps its UniqueID", spec.id);
        assert_eq!(master.raw.get("BaseID"), Some(spec.guid().as_str()), "{}: and its BaseID", spec.id);
        assert_eq!(text_view(doc, 1, *id).unwrap().chars, if spec.is_connector() { "Order data" } else { spec.name });
    }
    let after = render(&reopened);
    assert!(after.skipped.is_empty());
    assert_eq!(before.rgba_premul, after.rgba_premul);
    let end_x = num(reopened.document().unwrap(), flow, "EndX");
    run(&mut reopened, "shape.move", json!({"ids":[process],"dx":0.3,"dy":0}));
    near(num(reopened.document().unwrap(), flow, "EndX"), end_x + 0.3);
    near(num(reopened.document().unwrap(), flow, "EndArrow"), 4.0);
    drop_at(&mut reopened, "legacy.gane-sarson.process", 4.0, 4.0);
    assert_eq!(reopened.document().unwrap().masters.len(), 13, "reuses the rounded master");
    drop_at(&mut reopened, "Process", 7.0, 4.0);
    assert_eq!(reopened.document().unwrap().masters.len(), 14, "legacy process is distinct");
}
