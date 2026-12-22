use std::collections::BTreeSet;

use super::*;
use crate::stencil::fixtures::registered;

#[test]
fn every_folder_has_its_own_id_a_name_from_the_table_and_a_short_path() {
    let ids: BTreeSet<&str> = FOLDERS.iter().map(|f| f.id).collect();
    assert_eq!(ids.len(), FOLDERS.len(), "a folder id is used twice");
    for folder in FOLDERS {
        assert!(!folder.id.is_empty() && folder.id.chars().all(|c| c.is_ascii_lowercase() || c == '-'), "{}", folder.id);
        assert!(!folder.name.trim().is_empty() && folder.name == folder.name.trim(), "{}", folder.id);
        assert_eq!(folder.name, names::folder(folder.id), "{}", folder.id);
        let path = folder.path();
        assert!((1..=MAX_FOLDER_DEPTH).contains(&path.len()), "{}", folder.id);
        assert_eq!(path.last().map(|f| f.id), Some(folder.id));
        assert!(folder.category().parent.is_none(), "{}", folder.id);
        // A parent is written here too.
        assert!(folder.parent.is_none_or(|p| FOLDERS.contains(&p)), "{}", folder.id);
    }
}

#[test]
fn every_registered_stencil_stands_in_a_folder_written_here() {
    for stencil in registered() {
        for folder in std::iter::once(stencil.folder).chain(stencil.also_in().iter().copied()) {
            assert!(all().any(|known| known == folder), "{}: {}", stencil.id, folder.id);
        }
        assert_eq!(stencil.category(), stencil.folder.category().name);
    }
}

/// A family's folders keep the rules of the folders here, and no id is used twice among them all.
#[test]
fn every_folder_of_a_family_has_an_id_of_its_own_a_name_and_a_short_path() {
    let ids: BTreeSet<&str> = all().map(|f| f.id).collect();
    assert_eq!(ids.len(), all().count(), "a folder id is used twice");
    for folder in all() {
        assert!(!folder.name.trim().is_empty() && folder.name == folder.name.trim(), "{}", folder.id);
        assert!((1..=MAX_FOLDER_DEPTH).contains(&folder.path().len()), "{}", folder.id);
        assert!(folder.parent.is_none_or(|p| all().any(|known| known == p)), "{}", folder.id);
    }
}

#[test]
fn a_path_runs_from_the_category_down_and_stops_at_the_depth_limit() {
    static TOP: Folder = Folder { id: "a", name: "A", parent: None, last: false };
    static MID: Folder = Folder { id: "b", name: "B", parent: Some(&TOP), last: false };
    static LOW: Folder = Folder { id: "c", name: "C", parent: Some(&MID), last: false };
    static DEEPER: Folder = Folder { id: "d", name: "D", parent: Some(&LOW), last: false };
    static DEEPEST: Folder = Folder { id: "e", name: "E", parent: Some(&DEEPER), last: false };
    let ids = |f: &'static Folder| f.path().iter().map(|f| f.id).collect::<Vec<_>>();
    assert_eq!(ids(&LOW), ["a", "b", "c"]);
    assert_eq!(ids(&DEEPEST), ["a", "b", "c", "d"], "the nearest to the category are kept");
    assert_eq!((LOW.category().id, DEEPEST.category().id), ("a", "a"));
    assert_eq!(path_json(&LOW), json!([{"id": "a", "name": "A"}, {"id": "b", "name": "B"}, {"id": "c", "name": "C"}]));
    assert_eq!(path_json(&DRAWING_AIDS), json!([{"id": "drawing-aids", "name": "Drawing Aids", "last": true}]));
}

/// A loop of parents, which only a mistake writes, ends and does not hang.
#[test]
fn a_loop_of_parents_ends() {
    static ONE: Folder = Folder { id: "one", name: "One", parent: Some(&TWO), last: false };
    static TWO: Folder = Folder { id: "two", name: "Two", parent: Some(&ONE), last: false };
    assert_eq!(ONE.path().len(), MAX_FOLDER_DEPTH);
}

/// The folders the stencil batches share are written once, each with the name and the parent it has.
#[test]
fn the_folders_the_stencil_batches_share_are_written_once_with_their_parents() {
    let shared: [(&str, &str, Option<&str>); 18] = [
        ("brainstorming", "Brainstorming", Some("business")),
        ("building-plan", "Building Plan", Some("maps-floor-plans")),
        ("charts-graphs", "Charts and Graphs", Some("business")),
        ("database", "Database", Some("software-database")),
        ("drill-down-diagram", "Drill-down Diagram", Some("business")),
        ("electrical-engineering", "Electrical Engineering", Some("engineering")),
        ("engineering", "Engineering", None),
        ("icons", "Icons", None),
        ("infographics", "Infographics", None),
        ("map", "Map", Some("maps-floor-plans")),
        ("maps-floor-plans", "Maps and Floor Plans", None),
        ("mechanical-engineering", "Mechanical Engineering", Some("engineering")),
        ("org-chart", "Organization Chart", Some("business")),
        ("process-engineering", "Process Engineering", Some("engineering")),
        ("schedule", "Schedule", None),
        ("software", "Software", Some("software-database")),
        ("web-diagram", "Web Diagram", Some("software-database")),
        ("wireframe", "Wireframe", Some("software-database")),
    ];
    for (id, name, parent) in shared {
        let folder = all().find(|f| f.id == id);
        assert!(folder.is_some(), "{id} is not written");
        let folder = folder.unwrap();
        assert_eq!(folder.name, name, "{id}");
        assert_eq!(folder.parent.map(|p| p.id), parent, "{id}");
    }
}
