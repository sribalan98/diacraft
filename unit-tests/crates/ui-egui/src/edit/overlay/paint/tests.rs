use serde_json::json;

use super::*;

/// What a drag of a group draws is what its members paint: a BPMN gateway is its diamond and the box its name is typed in, and the markers it hides at its default Shape Data are not drawn
/// (nor their boxes).
#[test]
fn the_preview_of_a_group_draws_what_its_members_paint_and_nothing_of_the_markers_they_hide() {
    let mut session = diacraft_engine::Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let page = session.document().unwrap().pages.get(0).unwrap().id;
    let dropped = session.execute("shape.drop", &json!({"master": "bpmn.gateway", "page": page, "x": 4.0, "y": 3.0})).unwrap();
    let id = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();
    let scene = Scene::build_all(session.document().unwrap(), page, session.revision()).unwrap();
    let items = preview_items(&scene, &[id]);
    assert!(items.iter().any(|item| item.hidden), "the gateway has hidden markers");
    for item in items.iter().filter(|item| item.hidden) {
        assert!(preview_paths(item).is_empty(), "a marker nobody can see has no part in a preview");
    }
    let paths: Vec<Vec<P>> = items.iter().copied().flat_map(preview_paths).collect();
    assert_eq!(paths.len(), 2, "the diamond, and the box of the name: {paths:?}");
    let mut lengths: Vec<usize> = paths.iter().map(Vec::len).collect();
    lengths.sort_unstable();
    assert_eq!(lengths, [4, 5], "a box has four corners and the diamond's outline comes back to its first: {paths:?}");
}

/// 2,500 shapes stretched as one paint no more previews than a drag draws, 2,000 in all: the shapes share the one allowance.
#[test]
fn two_thousand_five_hundred_shapes_stretched_as_one_paint_two_thousand_previews_in_all() {
    let mut session = diacraft_engine::Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let page = session.document().unwrap().pages.get(0).unwrap().id;
    let drops: Vec<serde_json::Value> = (0..2_500_usize)
        .map(|i| {
            let (x, y) = (0.4 + (i % 50) as f64 * 0.25, 0.4 + (i / 50) as f64 * 0.25);
            json!({"command": "shape.drop", "params": {"master": "rectangle", "page": page, "x": x, "y": y}})
        })
        .collect();
    for batch in drops.chunks(250) {
        session.execute("command.batch", &json!({"commands": batch, "label": "Shapes"})).unwrap();
    }
    let doc = session.document().unwrap();
    let ids: Vec<u32> = doc.pages.get(0).unwrap().shapes.iter().map(|shape| shape.id).collect();
    assert_eq!(ids.len(), 2_500, "every shape is in the set");
    let scene = Scene::build_all(doc, page, session.revision()).unwrap();
    let stretch = Stretch { lo: (0.0, 0.0), nlo: (0.0, 0.0), s: (1.0, 1.0) };
    let painted: usize = stretched_items(&scene, &ids, &stretch).iter().flat_map(|(item, _)| preview_paths(item)).count();
    assert_eq!(painted, 2_000, "the shapes of a stretch share the drag's allowance of previews");
}
