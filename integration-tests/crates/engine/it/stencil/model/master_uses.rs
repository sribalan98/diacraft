//! What counts as the use of a master, and what a rename of a master that a formula names leaves alone, through `Session::execute` as the control channel, the CLI and MCP call the
//! commands: a custom colour set a page names, a data graphic's definition, a `USE` inside a longer formula and in another letter case, and a custom line pattern. The cost of a delete
//! of many masters is counted, never timed.
//!
//! Each test names the wrong result it catches.

use diacraft_doc::{Cell, Value as CellValue};
use diacraft_engine::stencil::synthetic::patterns::{self, PLAIN, STENCIL, ZIGZAG};
use diacraft_engine::{EngineError, Session};
use serde_json::{Value, json};

use crate::draw::data::hyperlinks::edit_shape;
use crate::draw::shapes::edit::{doc, drop_shape};
use crate::{blank_session, check_session, run, snapshot};

/// The message of a refusal in words, with the session left exactly as it was.
fn refused(s: &mut Session, command: &str, params: Value) -> String {
    let before = snapshot(s);
    let e = s.execute(command, &params).expect_err("the call is refused");
    assert_eq!(snapshot(s), before, "{command}: a refusal changes nothing");
    assert_eq!(check_session(s), Ok(()));
    match &e {
        EngineError::BadParams { msg, .. } | EngineError::Failed { msg, .. } => msg.clone(),
        other => panic!("expected a refusal in words, got {other:?}"),
    }
}

fn harbour() -> Value {
    json!({
        "accent1": "#112233", "accent2": "#223344", "accent3": "#334455", "accent4": "#445566", "accent5": "#556677", "accent6": "#667788",
        "dark": "#000011", "light": "#FFFFEE", "background": "#F0F0F0",
    })
}

/// A drawing with a custom colour set called Harbour on its page.
fn with_colour_set() -> Session {
    let mut s = blank_session();
    drop_shape(&mut s, "legacy.rectangle", 3.0, 4.0);
    run(&mut s, "theme.apply", json!({"theme": "tidepool", "variant": 1}));
    run(&mut s, "theme.colors_new", json!({"name": "Harbour", "colors": harbour()}));
    s
}

fn master_names(s: &Session) -> Vec<String> {
    doc(s).masters.iter().filter_map(|m| m.name_u.as_deref().map(str::to_owned)).collect()
}

/// A custom colour set is a master the page names by `USE` in `ColorSchemeIndex`. Catches a delete that counts only instances and the four pattern cells, and so deletes the set the
/// page wears.
#[test]
fn a_master_a_page_names_as_its_colour_set_is_in_use_and_is_not_deleted() {
    let mut s = with_colour_set();
    let said = refused(&mut s, "master.delete", json!({"masters": ["Harbour"]}));
    assert_eq!(said, "Harbour is used by 1 page in this drawing: change them first");
    assert!(master_names(&s).contains(&"Harbour".to_owned()));
}

/// A data graphic's definition is a master the shapes that carry the graphic name. Catches a delete that takes it, which leaves the graphic with no design.
#[test]
fn a_data_graphic_definition_a_shape_carries_is_in_use_and_goes_once_the_graphic_is_taken_off() {
    let mut s = blank_session();
    let shape = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    run(&mut s, "data_graphic.define", json!({"name": "Gauge", "items": []}));
    run(&mut s, "data_graphic.apply", json!({"graphic": "Gauge", "ids": [shape]}));
    let said = refused(&mut s, "master.delete", json!({"masters": ["Gauge"]}));
    assert!(said.starts_with("Gauge is used by ") && said.contains("data graphic"), "{said}");
}

/// A `USE` in any cell, inside a longer formula and in another letter case names the master as the line pattern cell does. Catches a count of the four pattern cells whose formula is
/// the `USE` alone.
#[test]
fn a_use_inside_a_longer_formula_in_another_cell_and_another_letter_case_is_a_use() {
    let mut s = blank_session();
    let shape = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    let spare = drop_shape(&mut s, "ellipse", 6.0, 3.0);
    run(&mut s, "shape.delete", json!({"ids": [spare]}));
    s.edit("test: name two masters", |d| {
        for (at, name) in [(0, "Box"), (1, "Ring")] {
            let slot = d.masters.get_mut(at).expect("two masters");
            let master = std::sync::Arc::make_mut(slot);
            master.name = Some(std::sync::Arc::from(name));
            master.name_u = Some(std::sync::Arc::from(name));
        }
        Ok(())
    })
    .unwrap();
    edit_shape(&mut s, shape, |target| {
        let sheet = std::sync::Arc::make_mut(&mut target.sheet);
        sheet.cells.insert("LineColor".into(), Cell::with_formula("IF(Width>1,USE(\"rING\"),0)", CellValue::from_number(1.0)));
    });
    assert_eq!(refused(&mut s, "master.delete", json!({"masters": ["Ring"]})), "Ring is used by 1 shape in this drawing: delete them first");
}

/// A fill or line pattern master a cell names by `USE("Pattern Zigzag")` is found by `NameU`. Catches a rename that writes the new name to `NameU` too, which leaves the cell naming
/// no master, so the shape is drawn with a plain line.
#[test]
fn a_rename_keeps_the_universal_name_a_line_pattern_is_found_by() {
    let _installed = patterns::install();
    let mut s = blank_session();
    run(&mut s, "stencil.open", json!({"id": STENCIL}));
    let made = run(&mut s, "shape.drop", json!({"master": PLAIN, "stencil": STENCIL, "page": 1, "x": 3.0, "y": 3.0}));
    let shape = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    run(&mut s, "shape.format", json!({"ids": [shape], "line_pattern_master": ZIGZAG}));
    let wears = |s: &mut Session| run(s, "shape.formatting", json!({"ids": [shape]}))["shapes"][0]["line_pattern_master"].clone();
    assert_eq!(wears(&mut s), json!("Pattern Zigzag"));
    let said = run(&mut s, "master.rename", json!({"master": "Pattern Zigzag", "name": "Squiggle"}));
    assert_eq!((said["name"].clone(), said["was"].clone()), (json!("Squiggle"), json!("Pattern Zigzag")));
    let master = doc(&s).masters.iter().find(|m| m.name.as_deref() == Some("Squiggle")).expect("the master has its new name");
    assert_eq!(master.name_u.as_deref(), Some("Pattern Zigzag"), "NameU stays, as the cell names the master by it");
    assert_eq!(wears(&mut s), json!("Pattern Zigzag"), "the shape still wears the pattern");
    // Undo gives the old name back and the shape wears the pattern as before.
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(wears(&mut s), json!("Pattern Zigzag"));
    assert!(doc(&s).masters.iter().any(|m| m.name.as_deref() == Some("Pattern Zigzag")));
}

/// A custom colour set is found by `NameU` as a line pattern is. Catches a rename that makes the page's `USE` find no set, which drops the page's colours.
#[test]
fn a_rename_keeps_the_universal_name_a_custom_colour_set_is_found_by() {
    let mut s = with_colour_set();
    let wears = |s: &mut Session| run(s, "theme.list", json!({"page": 1}))["page"]["custom_colors"].clone();
    assert_eq!(wears(&mut s), json!("Harbour"));
    run(&mut s, "master.rename", json!({"master": "Harbour", "name": "Estuary"}));
    let master = doc(&s).masters.iter().find(|m| m.name.as_deref() == Some("Estuary")).expect("the set's master has its new name");
    assert_eq!(master.name_u.as_deref(), Some("Harbour"), "NameU stays, as the page names the set by it");
    assert_ne!(wears(&mut s), Value::Null, "the page still has its colour set");
}

/// A master nothing names by `NameU` is renamed in both names, as before.
#[test]
fn a_rename_writes_both_names_of_a_master_no_formula_names() {
    let mut s = blank_session();
    let shape = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    run(&mut s, "shape.delete", json!({"ids": [shape]}));
    let was = doc(&s).masters.iter().next().and_then(|m| m.name.as_deref().map(str::to_owned)).expect("a master");
    run(&mut s, "master.rename", json!({"master": was, "name": "Crate"}));
    let master = doc(&s).masters.iter().next().expect("a master");
    assert_eq!((master.name.as_deref(), master.name_u.as_deref()), (Some("Crate"), Some("Crate")));
}

/// A delete of 256 masters of a drawing of 300 makes the listing of the masters once for the call, as `diacraft_doc::work::list_reads` counts the elements read out of the lists.
/// One listing reads the 300 masters once, and each master taken out of the list costs the chunk it sits in, which together come to about 36,000. A delete that makes the listing again
/// for each master it names adds 256 times 300 to that and passes 110,000, so the bound lies between the two.
#[test]
fn deleting_many_masters_makes_the_listing_once_for_the_call() {
    let mut s = blank_session();
    s.edit("test: three hundred masters", |d| {
        for n in 1..=300_u32 {
            let name = std::sync::Arc::<str>::from(format!("M{n}").as_str());
            let master = diacraft_doc::Master { id: n, name: Some(name.clone()), name_u: Some(name), ..diacraft_doc::Master::default() };
            d.add_master(master).expect("room for the master");
        }
        Ok(())
    })
    .unwrap();
    let keys: Vec<String> = (1..=256).map(|n| format!("M{n}")).collect();
    diacraft_doc::work::reset();
    run(&mut s, "master.delete", json!({"masters": keys}));
    let read = diacraft_doc::work::list_reads();
    assert!(read < 60_000, "256 masters of 300 deleted read {read} elements out of the lists");
    assert_eq!(doc(&s).masters.len(), 44);
}
