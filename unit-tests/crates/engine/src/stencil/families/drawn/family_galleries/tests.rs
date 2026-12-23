//! The tests of the legend parts: SV1 and SV2 as a hidden stencil has them, the six masters' M20 vectors, the structure cells, the
//! nesting rule of S-R7 and the round trips of a drop. Every test drives the public commands.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SheetRef};
use serde_json::{Value, json};

use super::{PARTS, STENCIL};
use crate::Session;

const MM_PER_INCH: f64 = 25.4;

/// The locks each part holds (M9), in DiaCraft's order.
const LOCKS: [&[&str]; 6] = [
    &["LockWidth", "LockHeight", "LockRotate", "LockGroup"],
    &["LockRotate", "LockGroup"],
    &["LockRotate", "LockFormat", "LockTextEdit"],
    &["LockGroup"],
    &["LockGroup"],
    &["LockGroup"],
];

fn run(s: &mut Session, id: &str, params: Value) -> Value {
    s.execute(id, &params).unwrap_or_else(|e| panic!("{id} {params}: {e}"))
}

fn drawing(units: &str) -> Session {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({ "units": units }));
    s
}

fn page(s: &Session) -> u32 {
    s.document().unwrap().first_foreground_page().unwrap().id
}

/// Drops `master` with its middle at (`x`, `y`) inches → its id and the answer.
fn drop_at(s: &mut Session, master: &str, x: f64, y: f64) -> (u32, Value) {
    let page = page(s);
    let said = run(s, "shape.drop", json!({"master": master, "page": page, "x": x, "y": y}));
    (u32::try_from(said["id"].as_u64().unwrap()).unwrap(), said)
}

fn resolved(d: &Document, page: u32, id: u32, addr: &CellAddr) -> Option<diacraft_doc::Cell> {
    let at = d.find_shape(Owner::Page(page), id)?;
    Resolver::new(d).resolve(&SheetRef::Shape(at), addr).and_then(|r| r.value.cell.cloned())
}

fn number(s: &Session, id: u32, cell: &str) -> Option<f64> {
    resolved(s.document().unwrap(), page(s), id, &CellAddr::direct(cell)).and_then(|c| c.value.and_then(|v| v.number()))
}

fn user_text(s: &Session, id: u32, row: &str) -> String {
    let addr = CellAddr::in_row("User", None, RowKey::Name(row.into()), "Value");
    resolved(s.document().unwrap(), page(s), id, &addr).and_then(|c| c.value.map(|v| v.text().to_owned())).unwrap_or_default()
}

/// The formula of a shape's `Relationships` cell, empty when it has none.
fn ties(s: &Session, id: u32) -> String {
    let d = s.document().unwrap();
    let Some(at) = d.find_shape(Owner::Page(page(s)), id) else { return String::new() };
    Resolver::new(d)
        .resolve(&SheetRef::Shape(at), &CellAddr::direct("Relationships"))
        .and_then(|r| r.formula.cell.and_then(|c| c.formula.text().map(str::to_owned)))
        .unwrap_or_default()
}

/// SV1 as a hidden stencil has it: no listing offers the stencil, its six parts stand in DiaCraft's order with the ids S-R6 gives, each drops by its id, and a drawing's master of the
/// reference's name is the part (an alias). The Legend Shapes of Business keep their own stencil.
#[test]
fn sv1_the_hidden_stencil_holds_the_six_parts_in_order_and_each_drops_by_id_and_by_the_references_name() {
    assert_eq!(STENCIL, "data-legend");
    let ids: Vec<&str> = crate::stencil::named_stencil(STENCIL).unwrap().masters().iter().map(|m| m.id).collect();
    assert_eq!(
        ids,
        [
            "data-legend.outer-list",
            "data-legend.field-container",
            "data-legend.inner-list",
            "data-legend.color-by-value-item",
            "data-legend.icon-item",
            "data-legend.text-item"
        ]
    );
    assert!(crate::stencil::named_stencil("legend").is_some_and(|other| other.masters().iter().all(|m| !m.id.starts_with("data-legend."))));
    let mut s = drawing("metric");
    let listed = run(&mut s, "stencil.list", json!({}));
    let named = |key: &str| listed[key].as_array().unwrap().iter().any(|st| st["id"] == STENCIL);
    assert!(!named("stencils") && !named("available"), "the stencil is offered nowhere");
    for (id, name, reference, ..) in PARTS {
        let (_, said) = drop_at(&mut s, id, 3.0, 3.0);
        // A shape is named after its master, with its number after a second one of the name.
        assert!(said["name"].as_str().is_some_and(|shown| shown.split('.').next() == Some(name)), "{id}: {said}");
        let (_, by_reference) = drop_at(&mut s, reference, 3.0, 3.0);
        assert_eq!(by_reference["master"], said["master"], "{reference} is {id}");
    }
}

/// SV2: each part drops at the metric size on a metric page and at the US size on a US one; it has no connection point and no handle, and holds the locks M9 gives.
#[test]
fn sv2_and_v1_to_v6_each_part_drops_at_its_units_size_with_no_point_or_handle_and_its_locks() {
    for units in ["metric", "us"] {
        let mut s = drawing(units);
        for (place, (id, _, _, _, metric, us)) in PARTS.into_iter().enumerate() {
            let (shape, said) = drop_at(&mut s, id, 4.0, 4.0);
            let want = if units == "metric" { (metric.0 / MM_PER_INCH, metric.1 / MM_PER_INCH) } else { us };
            let got = (said["width"].as_f64().unwrap(), said["height"].as_f64().unwrap());
            assert!((got.0 - want.0).abs() < 1.0e-6 && (got.1 - want.1).abs() < 1.0e-6, "{units} {id}: {got:?}, wanted {want:?}");
            let handles = run(&mut s, "shape.controls", json!({"id": shape}));
            assert_eq!(handles["handles"].as_array().map_or(0, Vec::len), 0, "{units} {id}");
            let d = s.document().unwrap();
            let top = d.find_shape(Owner::Page(page(&s)), shape).and_then(|at| d.shape(&at).cloned()).unwrap();
            let points = |sh: &diacraft_doc::Shape| sh.sheet.sections.iter().filter(|sec| sec.name.as_str() == "Connection").count();
            assert_eq!(points(&top) + top.children.iter().map(|m| points(m)).sum::<usize>(), 0, "{units} {id}: no connection point");
            for lock in LOCKS[place] {
                assert_eq!(number(&s, shape, lock), Some(1.0), "{units} {id}: {lock}");
            }
            for lock in ["LockWidth", "LockHeight", "LockRotate"].iter().filter(|l| !LOCKS[place].contains(l)) {
                assert_ne!(number(&s, shape, lock), Some(1.0), "{units} {id}: no {lock}");
            }
        }
    }
}

/// S-R4 and M12: the structures carry the structure cells and the categories, and every part names its role.
#[test]
#[expect(clippy::cast_precision_loss, reason = "PARTS holds six parts, exact in f64")]
fn the_parts_carry_their_structure_cells_categories_and_roles() {
    let mut s = drawing("metric");
    let roles = ["OuterList", "Container", "InnerList", "CBVItem", "IconItem", "TextItem"];
    let mut ids = Vec::new();
    for (n, (id, ..)) in PARTS.into_iter().enumerate() {
        let (shape, _) = drop_at(&mut s, id, 2.0 + n as f64, 4.0);
        assert_eq!(user_text(&s, shape, "msvDGLegendShapeType"), roles[n], "{id}");
        ids.push(shape);
    }
    let (outer, field, inner) = (ids[0], ids[1], ids[2]);
    assert_eq!(user_text(&s, outer, "msvStructureType"), "List");
    assert_eq!(user_text(&s, outer, "msvSDListRequiredCategories"), "LegendContainer");
    assert_eq!(user_text(&s, outer, "msvSDContainerRequiredCategories"), "LegendContainer");
    assert_eq!(user_text(&s, field, "msvStructureType"), "Container");
    assert_eq!(user_text(&s, field, "msvShapeCategories"), "LegendContainer;NonCFF");
    assert_eq!(user_text(&s, inner, "msvStructureType"), "List");
    assert_eq!(user_text(&s, inner, "msvSDListExcludedCategories"), "LegendContainer");
    assert_eq!(number(&s, outer, "ObjType"), Some(4.0));
    for id in &ids[3..] {
        assert_eq!(user_text(&s, *id, "msvShapeCategories"), "NonCFF");
    }
}

/// S-R7: a shape dropped on the outer list does not join it, and the call that adds it is refused in words and changes nothing; the field container and the inner list
/// take the call, and the outer list takes a field container.
#[test]
fn the_outer_list_takes_only_legend_parts_and_the_field_container_and_inner_list_take_the_call() {
    let mut s = drawing("metric");
    let (outer, _) = drop_at(&mut s, "data-legend.outer-list", 2.0, 8.0);
    let (field, _) = drop_at(&mut s, "data-legend.field-container", 5.0, 8.0);
    let (inner, _) = drop_at(&mut s, "data-legend.inner-list", 5.0, 4.0);
    let (on_outer, _) = drop_at(&mut s, "rectangle", 2.0, 8.0);
    assert!(!ties(&s, on_outer).contains(&format!("Sheet.{outer}!")), "a dropped shape does not join the outer list: {}", ties(&s, on_outer));
    let before = s.document().cloned();
    let steps = s.history().map_or(0, |h| h.undo_len());
    let error = s.execute("container.add_member", &json!({"ids": [on_outer], "container": outer})).unwrap_err();
    assert!(error.to_string().contains("LegendContainer"), "{error}");
    assert_eq!(s.document().cloned(), before, "a refused call changes nothing");
    assert_eq!(s.history().map_or(0, |h| h.undo_len()), steps);
    let (in_field, _) = drop_at(&mut s, "rectangle", 9.0, 2.0);
    run(&mut s, "container.add_member", json!({"ids": [in_field], "container": field}));
    assert!(ties(&s, in_field).contains(&format!("Sheet.{field}!")), "the field container takes it: {}", ties(&s, in_field));
    let (in_inner, _) = drop_at(&mut s, "rectangle", 9.0, 4.0);
    let steps = s.history().map_or(0, |h| h.undo_len());
    run(&mut s, "container.add_member", json!({"ids": [in_inner], "container": inner}));
    assert_eq!(s.history().map_or(0, |h| h.undo_len()), steps + 1, "one undo step");
    assert!(ties(&s, in_inner).contains(&format!("Sheet.{inner}!")), "the inner list takes it: {}", ties(&s, in_inner));
    run(&mut s, "container.add_member", json!({"ids": [field], "container": outer}));
    assert!(ties(&s, field).contains(&format!("Sheet.{outer}!")), "the outer list takes a field container: {}", ties(&s, field));
    // The inner list excludes a field container.
    let error = s.execute("container.add_member", &json!({"ids": [field], "container": inner})).unwrap_err();
    assert!(error.to_string().contains("excludes"), "{error}");
}

/// The parts come back from a `.diacraft` and a `.vsdx` drawing with their cells, and an `.odg` save writes them or says in words what it does not.
#[test]
#[expect(clippy::cast_precision_loss, reason = "PARTS holds six parts, exact in f64")]
fn the_parts_come_back_from_a_saved_drawing() {
    let dir = std::env::temp_dir().join(format!("diacraft-legend-parts-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for name in ["parts.diacraft", "parts.vsdx", "parts.odg"] {
        let path = dir.join(name);
        let mut s = drawing("metric");
        let mut ids = Vec::new();
        for (n, (id, ..)) in PARTS.into_iter().enumerate() {
            ids.push(drop_at(&mut s, id, 1.5 + 1.2 * n as f64, 4.0).0);
        }
        let saved = s.execute("file.save_as", &json!({"path": path.to_str().unwrap()}));
        if name.ends_with(".odg")
            && let Err(error) = &saved
        {
            assert!(!error.to_string().is_empty(), "{name}: refused in words");
            continue;
        }
        saved.unwrap_or_else(|e| panic!("{name}: {e}"));
        let mut again = Session::new();
        run(&mut again, "file.open", json!({"path": path.to_str().unwrap()}));
        for (n, id) in ids.iter().enumerate() {
            let (_, _, _, _, metric, _) = PARTS[n];
            let width = number(&again, *id, "Width").unwrap_or_else(|| panic!("{name}: shape {id} is gone"));
            assert!((width - metric.0 / MM_PER_INCH).abs() < 1.0e-6, "{name} {}: {width}", PARTS[n].0);
            if !name.ends_with(".odg") {
                assert!(!user_text(&again, *id, "msvDGLegendShapeType").is_empty(), "{name} {}", PARTS[n].0);
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}
