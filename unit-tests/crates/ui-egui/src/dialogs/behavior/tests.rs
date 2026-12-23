use super::*;

const GROUP: [&str; 12] = [
    "show_handles",
    "show_control_handles",
    "show_box",
    "in_group",
    "splits",
    "non_printing",
    "joins_groups",
    "select",
    "own_content",
    "edit_group_text",
    "snap_to_members",
    "takes_drops",
];

const BOX: [&str; 7] = ["show_handles", "show_control_handles", "show_box", "in_group", "splits", "non_printing", "joins_groups"];

/// What `shape.behavior` says of a shape with these `fits` and values.
fn shape(id: u32, fits: &[&str], values: Value) -> Value {
    let mut shape = values;
    shape["id"] = json!(id);
    shape["fits"] = json!(fits);
    shape
}

fn dialog(shapes: Vec<Value>) -> BehaviorDialog {
    BehaviorDialog { ids: Vec::new(), page: 1, shapes, draft: BTreeMap::new(), error: None }
}

/// A box is ticked when the shapes it fits agree, clear when none has it, mixed when they differ; a shape the box does not fit is not asked.
#[test]
fn a_box_reads_the_shapes_it_fits_and_a_list_reads_none_when_they_differ() {
    let d = dialog(vec![
        shape(1, &GROUP, json!({"joins_groups": true, "takes_drops": true, "select": "group_first"})),
        shape(2, &BOX, json!({"joins_groups": false})),
        shape(3, &GROUP, json!({"joins_groups": true, "takes_drops": true, "select": "members_first"})),
    ]);
    assert_eq!(d.tick("joins_groups"), Pressed::Part, "the three differ");
    assert_eq!(d.tick("takes_drops"), Pressed::On, "the rectangle is not asked");
    assert!(d.live("takes_drops") && !d.live("can_be_split"));
    assert_eq!(d.chosen("select"), None, "the groups differ");
    let only = dialog(vec![shape(1, &GROUP, json!({"select": "group_only"}))]);
    assert_eq!(only.chosen("select").as_deref(), Some("group_only"));
}

/// OK writes each box that changed to the shapes it fits and that do not hold the value, and groups the boxes by those shapes, in the tab's order.
#[test]
fn ok_sends_each_changed_box_to_the_shapes_it_fits_and_that_differ() {
    let mut d = dialog(vec![
        shape(1, &GROUP, json!({"joins_groups": false, "takes_drops": false, "select": "group_first"})),
        shape(2, &BOX, json!({"joins_groups": false})),
        shape(3, &BOX, json!({"joins_groups": true})),
    ]);
    // Ticking Add shape to groups on drop with the group, the rectangle and a rectangle that has it: the two that differ.
    *d.draft_slot("joins_groups").unwrap() = json!(true);
    *d.draft_slot("takes_drops").unwrap() = json!(true);
    *d.draft_slot("select").unwrap() = json!("members_first");
    let calls = d.changes();
    assert_eq!(calls.len(), 2, "{calls:?}");
    let (ids, keys) = &calls[0];
    assert_eq!((ids.clone(), serde_json::to_string(keys).unwrap()), (vec![1], r#"{"select":"members_first","takes_drops":true}"#.to_owned()));
    let (ids, keys) = &calls[1];
    assert_eq!((ids.clone(), serde_json::to_string(keys).unwrap()), (vec![1, 2], r#"{"joins_groups":true}"#.to_owned()));
}

/// A box put back to what the shapes hold sends nothing.
#[test]
fn a_box_put_back_to_what_it_showed_sends_nothing() {
    let mut d = dialog(vec![shape(1, &GROUP, json!({"takes_drops": false}))]);
    *d.draft_slot("takes_drops").unwrap() = json!(false);
    assert!(d.changes().is_empty());
    assert!(d.draft_slot("not_a_key").is_none());
}

/// Another drawing closes the dialog: its page and shape numbers do not belong to the drawing that replaced it.
#[test]
fn another_drawing_closes_the_behavior_dialog() {
    let mut app = DiacraftApp::new(diacraft_engine::Session::new(), None);
    app.execute("file.new", &json!({})).unwrap();
    let page = app.session().document().unwrap().first_foreground_page().unwrap().id;
    let id = app.execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": 4.0, "y": 4.0})).unwrap()["id"].as_u64().unwrap();
    app.execute("edit.select", &json!({"ids": [id]})).unwrap();
    app.execute("window.behavior", &json!({})).unwrap();
    assert!(!app.behavior_state().is_null(), "the dialog opens on the shape");
    app.execute("file.new", &json!({})).unwrap();
    assert_eq!(app.behavior_state(), Value::Null, "the dialog closes with the drawing it was opened on");
}

/// The Interaction style shows a line when every shape is one that a line box fits, a box when none is, and nothing when they differ.
#[test]
fn the_interaction_style_is_a_line_a_box_or_neither() {
    let connector = |id| shape(id, &["show_handles", "can_be_split", "non_printing", "joins_groups"], json!({}));
    assert_eq!(dialog(vec![connector(1), connector(2)]).is_line(), Some(true));
    assert_eq!(dialog(vec![shape(1, &BOX, json!({}))]).is_line(), Some(false));
    assert_eq!(dialog(vec![connector(1), shape(2, &BOX, json!({}))]).is_line(), None);
}
