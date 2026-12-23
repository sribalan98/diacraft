//! The contract the garden and panel tasks build on: the bundled stencils opened by id, the two follow hooks of `Session::edit_if` and
//! their words, the marker binding of a plant's menu row, the drop of a group a rule builds (the Planting Key) and the two commands that are registered with a
//! body that refuses. The rules themselves are tested by the tasks that write them.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use diacraft_engine::{EngineError, Session};
use serde_json::{Value, json};

use crate::{blank_session, run, snapshot};

const BUNDLED: [(&str, &str, &[&str], u64); 6] = [
    ("crops-flowers", "Flowers", &["maps-floor-plans"], 13),
    ("crops-field-fibre", "Field and Fibre Crops", &["maps-floor-plans"], 16),
    ("crops-kitchen-garden", "Kitchen Garden", &["maps-floor-plans"], 92),
    ("crops-vegetables", "Vegetables", &["maps-floor-plans"], 103),
    ("crops-fruit", "Fruit", &["maps-floor-plans"], 26),
    ("residential-electrical-clipart", "Residential Electrical Clipart", &["engineering", "electrical-engineering"], 11),
];

/// The lighter of the bundled stencils (11 masters), where any bundled one will do.
const LIGHT: &str = "residential-electrical-clipart";

/// A scratch folder under `TMPDIR`, removed on drop.
struct Dir(PathBuf);

impl Dir {
    fn new() -> Dir {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("diacraft-engine-gphooks-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir_all(&dir).unwrap();
        Dir(dir)
    }

    fn path(&self, name: &str) -> String {
        self.0.join(name).to_str().unwrap().to_owned()
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn entry<'a>(list: &'a Value, key: &str, id: &str) -> Option<&'a Value> {
    list[key].as_array().unwrap().iter().find(|e| e["id"] == id)
}

fn ids_of_path(entry: &Value) -> Vec<&str> {
    entry["category_path"].as_array().unwrap().iter().map(|f| f["id"].as_str().unwrap()).collect()
}

#[test]
fn stencil_open_opens_a_bundled_stencil_by_id_once() {
    let mut s = blank_session();
    let listed = run(&mut s, "stencil.list", json!({}));
    for (id, title, path, masters) in BUNDLED {
        let held = entry(&listed, "available", id).unwrap_or_else(|| panic!("{id} is offered"));
        assert_eq!(held["name"], title, "{id}");
        assert_eq!(held["builtin"], true, "{id}");
        assert_eq!(held["bundled"], true, "{id}");
        assert_eq!(held["masters_total"], masters, "{id}: the row says how many masters the file holds");
        assert_eq!(ids_of_path(held), path, "{id}");
        assert!(entry(&listed, "stencils", id).is_none(), "{id} is not open in a new session");
    }

    for (id, title, ..) in BUNDLED {
        let first = run(&mut s, "stencil.open", json!({ "id": id }));
        assert_eq!((first["id"].as_str(), first["name"].as_str()), (Some(id), Some(title)));
        assert_eq!((&first["builtin"], &first["already_open"]), (&json!(true), &json!(false)), "{id}");
        assert!(first["masters_total"].as_u64().is_some_and(|n| n > 0), "{id}: {first}");
        let again = run(&mut s, "stencil.open", json!({ "id": id.to_uppercase() }));
        assert_eq!(again["already_open"], true, "{id}: a second opening reads nothing");
        assert_eq!(again["id"], id);
    }

    let listed = run(&mut s, "stencil.list", json!({}));
    for (id, title, path, _) in BUNDLED {
        let held = entry(&listed, "stencils", id).unwrap_or_else(|| panic!("{id} is open"));
        assert_eq!((held["name"].as_str(), &held["builtin"], &held["bundled"]), (Some(title), &json!(true), &json!(true)), "{id}");
        assert_eq!(ids_of_path(held), path, "{id}");
        assert!(held["masters"].as_array().is_some_and(|m| !m.is_empty()), "{id}: its own masters are listed");
        assert_eq!(listed["stencils"].as_array().unwrap().iter().filter(|e| e["id"] == id).count(), 1, "{id}: once");
        assert!(entry(&listed, "available", id).is_none(), "{id}: an open stencil is not offered");
    }

    // Its masters drop as those of any opened file do.
    let master = entry(&listed, "stencils", LIGHT).unwrap()["masters"][0].clone();
    let dropped = run(&mut s, "shape.drop", json!({"stencil": LIGHT, "master": master["id"], "page": 1, "x": 4, "y": 4}));
    assert!(dropped["id"].as_u64().is_some(), "{dropped}");
    let found = run(&mut s, "stencil.search", json!({ "text": master["name"] }));
    assert!(entry(&found, "results", LIGHT).is_some(), "{found}");

    // Close takes it out of the list, and the stencil is offered again.
    let closed = run(&mut s, "stencil.close", json!({"id": LIGHT}));
    assert_eq!(closed["closed"], true);
    let listed = run(&mut s, "stencil.list", json!({}));
    assert!(entry(&listed, "stencils", LIGHT).is_none());
    assert!(entry(&listed, "available", LIGHT).is_some());
    assert_eq!(run(&mut s, "stencil.open", json!({"id": LIGHT}))["already_open"], false);
}

/// The stencils `stencil.list` says are open, by id, in order.
fn open_ids(s: &mut Session) -> Vec<String> {
    let listed = run(s, "stencil.list", json!({}));
    listed["stencils"].as_array().unwrap().iter().map(|e| e["id"].as_str().unwrap().to_owned()).collect()
}

#[test]
fn a_drawing_names_a_bundled_stencil_and_opens_it() {
    let dir = Dir::new();
    for name in ["named.diacraft", "named.vsdx", "named.odg"] {
        let mut s = blank_session();
        run(&mut s, "stencil.open", json!({"id": LIGHT}));
        run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4, "y": 4}));
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({ "path": path }));

        let mut again = Session::isolated();
        let opened = run(&mut again, "file.open", json!({ "path": path }));
        assert!(open_ids(&mut again).contains(&LIGHT.to_owned()), "{name}: {opened}");
        assert!(opened["stencils"]["open"].as_array().is_some_and(|open| open.contains(&json!(LIGHT))), "{name}: {opened}");

        // A drawing keeps its list: a save of what was opened is the same list, and a new drawing closes the bundled stencil.
        run(&mut again, "file.new", json!({}));
        assert!(!open_ids(&mut again).contains(&LIGHT.to_owned()), "{name}: a blank drawing has the stencils of a new one");
    }
}

#[test]
fn a_drawing_that_never_opened_a_bundled_stencil_names_none() {
    let dir = Dir::new();
    let mut s = blank_session();
    let path = dir.path("plain.diacraft");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({ "path": path }));
    assert!(BUNDLED.iter().all(|(id, ..)| !open_ids(&mut again).contains(&(*id).to_owned())));
}

/// The words a follow rule said, as the answer of the command carries them.
fn follow_notes(answer: &Value) -> Vec<&str> {
    answer["follow_notes"].as_array().map_or_else(Vec::new, |a| a.iter().map(|v| v.as_str().unwrap()).collect())
}

#[test]
fn the_follow_notes_are_in_the_answer_of_the_edit_that_made_them() {
    let mut s = blank_session();
    s.set_follow_double(Some(|_after, _before| Ok(vec!["the first note".to_owned(), "the second note".to_owned()])));
    let dropped = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4, "y": 4}));
    assert_eq!(follow_notes(&dropped), ["the first note", "the second note"], "{dropped}");

    // A query makes no edit, so it says nothing.
    let listed = run(&mut s, "stencil.list", json!({}));
    assert!(listed.get("follow_notes").is_none());

    // A batch says the notes of all its edits.
    let batch = run(
        &mut s,
        "command.batch",
        json!({"commands": [
            {"command": "shape.move", "params": {"ids": [1], "dx": 1, "dy": 0}},
            {"command": "shape.move", "params": {"ids": [1], "dx": 1, "dy": 0}},
        ]}),
    );
    assert_eq!(follow_notes(&batch), ["the first note", "the second note", "the first note", "the second note"], "{batch}");

    // An edit that leaves the drawing as it was is not followed, and says nothing.
    let still = run(&mut s, "shape.move", json!({"ids": [1], "dx": 0, "dy": 0}));
    assert!(still.get("follow_notes").is_none(), "{still}");

    // With no rule that has something to say, the answer has no key at all, and one undo takes the edit back.
    s.set_follow_double(None);
    let quiet = run(&mut s, "shape.move", json!({"ids": [1], "dx": 1, "dy": 0}));
    assert!(quiet.get("follow_notes").is_none(), "{quiet}");
}

#[test]
fn a_follow_that_puts_the_drawing_back_makes_no_undo_step_and_still_says_why() {
    let mut s = blank_session();
    run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4, "y": 4}));
    let before = snapshot(&s);
    s.set_follow_double(Some(|after, before| {
        *after = before.clone();
        Ok(vec!["it went back".to_owned()])
    }));
    let moved = run(&mut s, "shape.move", json!({"ids": [1], "dx": 1, "dy": 0}));
    assert_eq!(follow_notes(&moved), ["it went back"], "{moved}");
    let after = snapshot(&s);
    assert_eq!((after.document, after.undo_steps, after.revision), (before.document, before.undo_steps, before.revision));
}

#[test]
fn a_follow_that_errors_refuses_the_edit_and_changes_nothing() {
    let mut s = blank_session();
    run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4, "y": 4}));
    let before = snapshot(&s);
    s.set_follow_double(Some(|_after, _before| Err("the rule cannot follow this".to_owned())));
    for (id, params) in
        [("shape.drop", json!({"master": "rectangle", "page": 1, "x": 6, "y": 6})), ("shape.move", json!({"ids": [1], "dx": 1, "dy": 0}))]
    {
        let refused = s.execute(id, &params).unwrap_err();
        assert!(matches!(refused, EngineError::Failed { .. }), "{id}: {refused:?}");
        assert!(refused.to_string().contains("the rule cannot follow this"), "{id}: {refused}");
        assert_eq!(snapshot(&s), before, "{id}: nothing changed");
    }
    s.set_follow_double(None);
    run(&mut s, "shape.move", json!({"ids": [1], "dx": 1, "dy": 0}));
}

/// Gives shape 1 of page 1 the marker of a part and a menu row, as a plant's master holds them.
fn make_plant(s: &mut Session, formula: &str) {
    run(s, "sheet.add_section", json!({"id": 1, "section": "User"}));
    run(s, "sheet.add_row", json!({"id": 1, "section": "User", "name": "DiaCraftPart"}));
    run(s, "sheet.set_cell", json!({"id": 1, "cell": "User.DiaCraftPart", "formula": formula}));
    run(s, "sheet.add_section", json!({"id": 1, "section": "Actions"}));
    run(s, "sheet.add_row", json!({"id": 1, "section": "Actions", "name": "RepeatPlants"}));
    run(s, "sheet.set_cell", json!({"id": 1, "cell": "Actions.RepeatPlants.Menu", "formula": "\"Repeat Plants...\""}));
}

fn repeat_row(s: &mut Session) -> Value {
    let menu = run(s, "shape.actions", json!({"id": 1}));
    menu["items"].as_array().unwrap().iter().find(|i| i["row"] == "RepeatPlants").expect("the row is on the menu").clone()
}

#[test]
fn a_plant_row_of_the_marker_runs_the_declared_behaviour() {
    let mut s = blank_session();
    run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4, "y": 4}));
    make_plant(&mut s, "\"plant\"");
    let item = repeat_row(&mut s);
    assert_eq!((&item["enabled"], &item["effect"], &item["why"]), (&json!(true), &json!("repeat_plants"), &Value::Null), "{item}");
    let before = snapshot(&s);
    let chosen = run(&mut s, "shape.run_action", json!({"id": 1, "row": "RepeatPlants"}));
    assert_eq!((chosen["opens"].as_str(), chosen["effect"].as_str()), (Some("repeat_plants"), Some("repeat_plants")), "{chosen}");
    assert_eq!(snapshot(&s).document, before.document, "a card writes nothing");

    // Only the marker binds the row: another word, and a row with no marker, are items DiaCraft has no command for.
    run(&mut s, "sheet.set_cell", json!({"id": 1, "cell": "User.DiaCraftPart", "formula": "\"bed\""}));
    assert_eq!(repeat_row(&mut s)["enabled"], false);
    run(&mut s, "sheet.set_cell", json!({"id": 1, "cell": "User.DiaCraftPart", "formula": "\"plant\""}));
    assert_eq!(repeat_row(&mut s)["enabled"], true);

    // A row that holds a command of its own is the file's own, and the binding does not run it.
    run(&mut s, "sheet.set_cell", json!({"id": 1, "cell": "Actions.RepeatPlants.Action", "formula": "SETF(\"Width\",1)"}));
    assert_eq!(repeat_row(&mut s)["effect"], "set_cells");
    let chosen = run(&mut s, "shape.run_action", json!({"id": 1, "row": "RepeatPlants"}));
    assert!(chosen["opens"].is_null(), "{chosen}");
}

#[test]
fn a_drop_of_the_planting_key_places_the_group_of_the_rule() {
    let mut s = blank_session();
    run(&mut s, "stencil.open", json!({"id": "garden-planning"}));
    let listed = run(&mut s, "stencil.list", json!({}));
    let mut masters = listed["stencils"].as_array().unwrap().iter().flat_map(|st| st["masters"].as_array().unwrap());
    let tile = masters.find(|m| m["id"] == "garden-planning.planting-key").expect("the tile is listed");
    assert_eq!(tile["built"], "planting-key", "the window draws such a master's tile from its figure");

    let before = snapshot(&s);
    let dropped = run(&mut s, "shape.drop", json!({"master": "garden-planning.planting-key", "page": 1, "x": 5, "y": 4}));
    assert_eq!((&dropped["master"], dropped["built"].as_str()), (&Value::Null, Some("planting-key")), "{dropped}");
    let id = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();
    let doc = s.document().unwrap();
    let shape = doc.page(1).unwrap().shapes.iter().find(|sh| sh.id == id).expect("the group is on the page's top level");
    assert!(shape.master.is_none(), "a group the rule builds has no master");
    assert!(!shape.children.is_empty(), "it is a group");
    let marker = run(&mut s, "sheet.cell", json!({"id": id, "cell": "User.DiaCraftPart"}));
    assert!(marker.to_string().contains("planting-key"), "{marker}");
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document, "one undo takes the group away");

    // The next drop takes an ID that was never given.
    let again = run(&mut s, "shape.drop", json!({"master": "garden-planning.planting-key", "page": 1, "x": 5, "y": 4}));
    assert!(again["id"].as_u64().unwrap() > dropped["id"].as_u64().unwrap(), "{again}");

    let refused = s.execute("shape.drop", &json!({"master": "garden-planning.planting-key", "page": 9, "x": 1, "y": 1})).unwrap_err();
    assert!(refused.to_string().contains("page"), "{refused}");
}

#[test]
fn the_garden_and_panel_commands_say_what_they_take_and_refuse_until_they_are_built() {
    let mut s = blank_session();
    run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4, "y": 4}));
    let before = snapshot(&s);
    let keys = |id: &str| diacraft_engine::param_keys(diacraft_engine::find_command(id).unwrap().params).unwrap();
    assert_eq!(keys("garden.repeat"), ["id", "rows", "columns", "page"]);
    assert_eq!(keys("panel.inspect"), ["page"]);
    for params in [
        json!({}),
        json!({"id": 1, "rows": 0, "columns": 2}),
        json!({"id": 1, "rows": 51, "columns": 1}),
        json!({"id": 1, "rows": 21, "columns": 20}),
        json!({"id": 1, "rows": 1.5, "columns": 1}),
        json!({"id": 1, "rows": 1, "columns": 2, "page": 9}),
    ] {
        let refused = s.execute("garden.repeat", &params).unwrap_err();
        assert!(matches!(refused, EngineError::BadParams { .. }), "{params}: {refused:?}");
    }
    // The page holds a rectangle and no plant: Repeat Plants says so, in words.
    let refused = s.execute("garden.repeat", &json!({"id": 1, "rows": 2, "columns": 3})).unwrap_err();
    assert!(matches!(refused, EngineError::Failed { .. }), "{refused:?}");
    assert!(refused.to_string().contains("there is no plant at 1"), "{refused}");
    // The panel query answers with the inspection.
    for params in [json!({}), json!({"page": 1})] {
        let found = run(&mut s, "panel.inspect", params);
        assert!(found["enclosures"].is_array() && found["symbols"].is_array() && found["conflicts"].is_array(), "{found}");
    }
    assert!(matches!(s.execute("panel.inspect", &json!({"page": 9})).unwrap_err(), EngineError::BadParams { .. }));
    assert_eq!(snapshot(&s), before, "nothing changed and nothing was journaled");
    assert!(!diacraft_engine::find_command("panel.inspect").unwrap().journal, "a query");
}

#[test]
fn the_template_rows_name_their_stencils_and_a_bundled_stencil_counts_as_built_in() {
    use diacraft_engine::stencil::Units;
    let rows = diacraft_engine::template::registered();
    for (id, category, stencils, scale_us, scale_metric) in [
        ("raised_bed_garden", "Maps and Floor Plans", &["garden-planning", "crops-vegetables", "crops-flowers"][..], 12.0, 10.0),
        ("residential_electrical_panel", "Engineering", &["residential-equipment"][..], 1.0, 1.0),
    ] {
        let spec = rows.iter().find(|t| t.id == id).unwrap_or_else(|| panic!("{id} is registered"));
        assert_eq!(spec.category, category, "{id}");
        for (units, scale) in [(Units::Us, scale_us), (Units::Metric, scale_metric)] {
            let start = spec.start(units);
            assert_eq!(start.stencils, stencils, "{id} {units:?}");
            let (paper, drawing) = (start.page.scale.0.internal(), start.page.scale.1.internal());
            assert!((drawing / paper - scale).abs() < 1e-9, "{id} {units:?}: {}", drawing / paper);
            let (w, h) = start.page.paper_inches();
            assert!(w > h, "{id} {units:?}: landscape");
        }
    }
}
