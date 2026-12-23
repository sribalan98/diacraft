//! An edit that is refused after its closure leaves no scene of the copy it threw away.

use diacraft_doc::Document;
use diacraft_route::Work;
use serde_json::json;

use crate::Session;
use crate::draw::route_scene::with_scene;
use crate::error::{Result, failed};

fn session() -> Session {
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    s
}

/// The edit that adds a page and lets a routing read it, so that the session keeps a scene of a page that only the edit's copy has.
fn route_on_a_new_page(doc: &mut Document) -> Result<((), bool)> {
    let page = doc.add_page(None).map_err(|e| failed("test", e.to_string()))?;
    with_scene(page, |scene| scene.put_right(doc, page, &mut Work::new(1_000_000)));
    Ok(((), true))
}

/// A session after one such edit that was made, so that it keeps the one scene.
fn session_with_a_scene() -> Session {
    let mut s = session();
    s.edit_named("add a routed page", route_on_a_new_page, |_, _| None).unwrap();
    assert_eq!(s.kept_scenes(), 1, "the control: an edit that is made keeps the scene of its page");
    s
}

#[test]
fn an_edit_refused_for_the_name_it_chose_leaves_no_scene_of_its_copy() {
    let mut s = session_with_a_scene();
    let refused = s.edit_named("add a routed page", route_on_a_new_page, |_, _| Some("a\u{1}name"));
    assert!(refused.is_err());
    assert_eq!(s.kept_scenes(), 1, "the scene of the thrown-away copy's page is not counted");
}

#[test]
fn an_edit_refused_by_the_figure_leaves_no_scene_of_its_copy() {
    let mut s = session_with_a_scene();
    s.model_most = 0;
    let refused = s.edit_named("add a routed page", route_on_a_new_page, |_, _| None);
    assert!(refused.is_err());
    assert_eq!(s.kept_scenes(), 1, "the scene of the thrown-away copy's page is not counted");
}
