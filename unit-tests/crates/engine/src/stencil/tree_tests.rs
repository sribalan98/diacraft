//! The More Shapes tree: which folder each built-in stencil stands in, as `stencil.list` says it (`category` as before, and `category_path`, the folders from the category down
//! to the stencil's own, by stable ids), and which stencils the menu may name at all.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

use super::dress::More;
use super::kit::SIDES;
use super::{MasterSpec, Outline, StencilSpec, stencils, synthetic, tree, work};
use crate::Session;

/// Every entry of `stencil.list` for a built-in stencil: the open ones and the available ones.
fn builtin_entries(answer: &Value) -> Vec<&Value> {
    let open = answer["stencils"].as_array().unwrap().iter().filter(|s| s["builtin"] == true);
    open.chain(answer["available"].as_array().unwrap()).collect()
}

fn path_ids(entry: &Value) -> Vec<&str> {
    entry["category_path"].as_array().unwrap_or_else(|| panic!("no category_path: {entry}")).iter().map(|f| f["id"].as_str().unwrap()).collect()
}

fn keys(entry: &Value) -> Vec<&str> {
    let mut keys: Vec<&str> = entry.as_object().unwrap().keys().map(String::as_str).collect();
    keys.sort_unstable();
    keys
}

#[test]
fn every_built_in_stencil_names_its_folders_by_stable_ids_beside_its_category() {
    let answer = Session::new().execute("stencil.list", &json!({})).unwrap();
    let placed: BTreeMap<&str, (Vec<&str>, &str)> =
        builtin_entries(&answer).iter().map(|s| (s["id"].as_str().unwrap(), (path_ids(s), s["category"].as_str().unwrap()))).collect();
    // Stable identifiers, written out: an id that changes breaks this, a change of a name does not.
    let expected: [(&str, &[&str], &str); 18] = [
        ("arrows", &["flowchart"], "Flowchart"),
        ("basic", &["general"], "General"),
        ("bpmn", &["flowchart"], "Flowchart"),
        ("c4", &["software-database"], "Software and Database"),
        ("callouts", &["drawing-aids"], "Drawing Aids"),
        // The UML, database and notation stencils stand in Software and Database's folders Software and Database.
        ("chen", &["software-database", "database"], "Software and Database"),
        ("computers", &["network"], "Network"),
        ("connectors", &["drawing-aids"], "Drawing Aids"),
        ("cross-functional", &["flowchart"], "Flowchart"),
        ("crows-foot", &["software-database", "database"], "Software and Database"),
        ("decorative", &["general"], "General"),
        ("embellishments", &["general"], "General"),
        ("flowchart", &["flowchart"], "Flowchart"),
        ("gane-sarson", &["software-database", "software"], "Software and Database"),
        ("network", &["network"], "Network"),
        ("uml-class", &["software-database", "software"], "Software and Database"),
        ("uml-sequence", &["software-database", "software"], "Software and Database"),
        ("uml-usecase", &["software-database", "software"], "Software and Database"),
    ];
    // Each canonical stencil is listed once; the stencils of the families come after these and are held by the checks below.
    assert_eq!(builtin_entries(&answer).len(), placed.len(), "a stencil listed twice: {placed:?}");
    for (id, folder, category) in expected {
        let (path, word) = placed.get(id).unwrap_or_else(|| panic!("{id} is not listed"));
        assert_eq!((path.as_slice(), *word), (folder, category), "{id}");
    }
    // The Organization Chart stencils stand in Business > Organization Chart.
    let (path, word) = placed.get("orgchart").unwrap_or_else(|| panic!("orgchart is not listed"));
    assert_eq!((path.as_slice(), *word), (["business", "org-chart"].as_slice(), "Business"), "orgchart");
    // The first folder of a path is the category, by name too, and a folder is the same everywhere it is named.
    let mut named: BTreeMap<&str, &str> = BTreeMap::new();
    for entry in builtin_entries(&answer) {
        let path = entry["category_path"].as_array().unwrap();
        assert!(!path.is_empty(), "no folder: {entry}");
        assert_eq!(path[0]["name"], entry["category"], "{entry}");
        for folder in path {
            let (id, name) = (folder["id"].as_str().unwrap(), folder["name"].as_str().unwrap());
            assert_eq!(*named.entry(id).or_insert(name), name, "{id} has one name");
        }
    }
}

#[test]
fn the_fields_a_caller_read_before_are_as_they_were() {
    let answer = Session::new().execute("stencil.list", &json!({})).unwrap();
    assert_eq!(keys(&answer["stencils"][0]), ["builtin", "category", "category_path", "id", "masters", "name"]);
    assert_eq!(keys(&answer["available"][0]), ["builtin", "category", "category_path", "id", "masters_total", "name"]);
    assert_eq!(answer["stencils"][0]["category"], "General");
    // The legacy entry (Basic Shapes, Rectangle) holds the keys a caller read before, and may add only the documented ones of a master whose sizes a source gives.
    let rectangle = &answer["stencils"][0]["masters"][0];
    assert_eq!(rectangle["id"], "rectangle", "{rectangle}");
    assert!(added_keys(rectangle).iter().all(|k| ["observed", "units", "variants"].contains(k)), "{rectangle}");
}

/// The keys the entry of a master holds besides the five every one holds, which it must hold.
fn added_keys(entry: &Value) -> Vec<&str> {
    const ALWAYS: [&str; 5] = ["connection_points", "height", "id", "name", "width"];
    let all = keys(entry);
    assert!(ALWAYS.iter().all(|k| all.contains(k)), "{entry}");
    all.into_iter().filter(|k| !ALWAYS.contains(k)).collect()
}

/// A master of two variant sizes also says the `units` of the size shown and both `variants`; one whose source gives a size says it as `observed`, with no variant and no units.
#[test]
fn a_master_with_variants_or_an_observed_size_adds_the_keys_that_say_so() {
    let _installed = synthetic::registry::install();
    let mut s = Session::new();
    s.execute("stencil.open", &json!({"id": synthetic::registry::ONE})).unwrap();
    let answer = s.execute("stencil.list", &json!({})).unwrap();
    let stencil = builtin_entries(&answer).into_iter().find(|e| e["id"] == synthetic::registry::ONE).unwrap().clone();
    let entry = |id: &str| stencil["masters"].as_array().unwrap().iter().find(|m| m["id"] == id).unwrap_or_else(|| panic!("{id}: {stencil}")).clone();
    let (variants, observed) = (entry(synthetic::registry::VARIANTS), entry(synthetic::registry::OBSERVED));
    let (two, seen) = (added_keys(&variants), added_keys(&observed));
    assert!(two.contains(&"units") && two.contains(&"variants") && !two.contains(&"observed"), "{variants}");
    assert!(seen.contains(&"observed") && !seen.contains(&"units") && !seen.contains(&"variants"), "{observed}");
    assert!(variants["variants"].get("us").is_some() && variants["variants"].get("metric").is_some(), "{variants}");
}

#[test]
fn only_shipped_stencils_with_a_master_to_see_are_named_and_every_folder_holds_one() {
    let answer = Session::new().execute("stencil.list", &json!({})).unwrap();
    let ids: BTreeSet<&str> = builtin_entries(&answer).iter().map(|s| s["id"].as_str().unwrap()).collect();
    // A registered stencil with no masters is in no list and so makes no folder (UML Activity, State Machine and Component are filled by their
    // family, Cloud General by the cloud family).
    for empty in super::fixtures::registered().iter().filter(|s| s.masters().is_empty()) {
        assert!(!ids.contains(empty.id), "{}", empty.id);
    }
    for stencil in stencils() {
        // The legend's parts are a gallery with no More Shapes entry: every master hidden, in no listing, each dropped by its id.
        if stencil.id == super::family_galleries::STENCIL {
            assert!(!ids.contains(stencil.id) && stencil.masters().iter().all(|m| m.is_hidden()), "{}", stencil.id);
            continue;
        }
        assert!(stencil.masters().iter().any(|m| !m.is_hidden()), "{}", stencil.id);
    }
    let folders: BTreeSet<&str> = builtin_entries(&answer).iter().flat_map(|s| path_ids(s)).collect();
    // Business > Business Process and Business > Drill-down Diagram hold the Business Process stencils, Business > Brainstorming and Charts and
    // Graphs the Business visual stencils; Software and Database's folders Software and Web Diagram hold the system and website
    // stencils, Database and Software the UML, database and notation stencils; Schedule holds the Schedule
    // stencils, Maps and Floor Plans > Building Plan the Building Plan stencils; Engineering's Mechanical and Process
    // Engineering hold the engineering stencils, and Electrical Engineering the electrical ones; Icons holds the seven icon stencils,
    // Software and Database > Wireframe the Wireframe stencils; Building Plan also holds the site stencils and Maps and Floor
    // Plans > Map the map stencils; Wireframe also the Wireframe folder's icon and cursor stencils; Infographics holds the
    // four Infographics stencils; Business > Organization Chart the org chart ones.
    assert_eq!(
        folders.into_iter().collect::<Vec<_>>(),
        [
            "brainstorming",
            "building-plan",
            "business",
            "business-process",
            "charts-graphs",
            "database",
            "drawing-aids",
            "drill-down-diagram",
            "electrical-engineering",
            "engineering",
            "flowchart",
            "general",
            "icons",
            "infographics",
            "map",
            "maps-floor-plans",
            "mechanical-engineering",
            "network",
            "org-chart",
            "process-engineering",
            "schedule",
            "software",
            "software-database",
            "web-diagram",
            "wireframe"
        ]
    );
}

/// A stencil whose masters are all hidden is shipped and offered nowhere: a listing's `available` leaves it out, so it makes no folder (a stencil of hidden masters is a gallery's or a carrier's, as
/// HID7 and HID8).
#[test]
fn a_stencil_with_no_master_to_see_is_not_offered() {
    static HIDDEN: [MasterSpec; 1] = [MasterSpec {
        id: "t.hidden",
        name: "Hidden",
        width: 1.0,
        height: 1.0,
        identity: (200, 2),
        outline: Outline::Ellipse,
        points: &SIDES,
        more: &HIDDEN_MORE,
    }];
    static HIDDEN_MORE: More = More { hidden: true, ..More::NONE };
    static SEEN: [MasterSpec; 1] = [MasterSpec {
        id: "t.seen",
        name: "Seen",
        width: 1.0,
        height: 1.0,
        identity: (200, 3),
        outline: Outline::Ellipse,
        points: &SIDES,
        more: &More::NONE,
    }];
    let spec = |id, masters: &'static [MasterSpec]| StencilSpec::closed(id, id, &tree::GENERAL, masters);
    let (hidden, seen, empty) = (spec("hidden", &HIDDEN), spec("seen", &SEEN), spec("empty", &[]));
    assert_eq!((hidden.shipped(), hidden.offered()), (true, false));
    assert_eq!((seen.shipped(), seen.offered()), (true, true));
    assert_eq!((empty.shipped(), empty.offered()), (false, false));
}

/// The synthetic catalogue's folders are read as any other: three families stand in folders inside a category, and a listing of the thousands of masters makes none and looks none up.
#[test]
fn nested_synthetic_folders_are_listed_by_their_ids_without_a_lookup() {
    let _installed = synthetic::install();
    let mut s = Session::new();
    work::reset();
    let answer = s.execute("stencil.list", &json!({})).unwrap();
    let c = work::counts();
    assert_eq!((c.lookups, c.masters, c.geometry), (0, 0, 0), "{c:?}");
    let available = answer["available"].as_array().unwrap();
    let path = |id: &str| path_ids(available.iter().find(|s| s["id"] == id).unwrap_or_else(|| panic!("{id}")));
    assert_eq!(path("syn-07"), ["business", "charts-graphs"]);
    assert_eq!(path("syn-12"), ["business", "charts-graphs", "syn-test-folder"]);
    assert_eq!(path("syn-17"), ["maps-floor-plans", "building-plan"]);
    assert_eq!(available.iter().find(|s| s["id"] == "syn-12").unwrap()["category"], "Business");
}

#[test]
fn a_stencil_file_has_no_folder() {
    let dir = std::env::temp_dir().join(format!("diacraft-tree-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("Parts.vssx");
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    let page = s.document().unwrap().pages.iter().next().unwrap().id;
    s.execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": 2, "y": 2})).unwrap();
    s.execute("file.save_as", &json!({"path": path.to_str().unwrap()})).unwrap();
    s.execute("stencil.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    let answer = s.execute("stencil.list", &json!({})).unwrap();
    let file = answer["stencils"].as_array().unwrap().iter().find(|s| s["builtin"] == false).unwrap();
    assert!(file.get("category").is_none() && file.get("category_path").is_none(), "{file}");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A folder written before its stencils ship is listed nowhere: no built-in entry's path holds one of the new ids.
#[test]
fn no_new_folder_is_listed_while_no_stencil_stands_in_it() {
    let answer = Session::new().execute("stencil.list", &json!({})).unwrap();
    // Engineering > Electrical Engineering holds the electrical stencils.
    let shared = [
        // Infographics holds the four stencils.
        // Schedule holds the four stencils, Maps and Floor Plans the Building Plan and the Map, and Software and
        // Database > Wireframe the Wireframe stencils.
        // Business > Organization Chart holds the org chart stencils.
    ];
    for entry in builtin_entries(&answer) {
        let path = path_ids(entry);
        for id in shared {
            assert!(!path.contains(&id), "{}: {id}", entry["id"]);
        }
    }
}
