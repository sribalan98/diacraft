//! `shape.members`: the shapes directly inside a group, back to front, each saying whether it is a group itself, so that a program can walk a drawing it did not make. It only reads.

use std::sync::Arc;

use diacraft_doc::{Shape, ShapeList, ShapeType};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit::{drop_shape, id_of};
use crate::{bad_params_msg, blank_session, run, snapshot};

fn group(s: &mut Session, ids: &[u32]) -> u32 {
    id_of(&run(s, "shape.group", json!({"ids": ids})))
}

/// Runs the query, which changes nothing: not the drawing, the undo history or the journal.
fn members(s: &mut Session, params: Json) -> Json {
    let before = snapshot(s);
    let answer = run(s, "shape.members", params);
    assert_eq!(snapshot(s), before, "a query changes nothing");
    answer
}

/// The query is refused, in words, and changes nothing.
fn refused(s: &mut Session, params: Json) -> String {
    let before = snapshot(s);
    let error = s.execute("shape.members", &params).expect_err("the call is refused");
    assert_eq!(snapshot(s), before, "a refusal changes nothing");
    bad_params_msg(&error).to_owned()
}

/// Rectangle 1, ellipse 2 and rectangle 3, with 1 brought to the front: back to front 2, 3, 1.
fn three_reordered() -> Session {
    let mut s = blank_session();
    assert_eq!(drop_shape(&mut s, "rectangle", 2.0, 2.0), 1);
    assert_eq!(drop_shape(&mut s, "ellipse", 6.0, 4.0), 2);
    assert_eq!(drop_shape(&mut s, "rectangle", 9.0, 6.0), 3);
    run(&mut s, "shape.order", json!({"ids": [1], "to": "front"}));
    s
}

#[test]
fn the_members_of_a_group_are_listed_back_to_front_and_say_which_are_groups() {
    let mut s = three_reordered();
    let inner = group(&mut s, &[1, 2]);
    assert_eq!(inner, 4);
    assert_eq!(
        members(&mut s, json!({"id": inner})),
        json!({"page": 1, "id": 4, "count": 2, "members": [{"id": 2, "group": false}, {"id": 1, "group": false}]})
    );
    // A group inside a group: the outer group lists the inner one, and only the call for the inner one lists what that holds.
    let outer = group(&mut s, &[inner, 3]);
    assert_eq!(
        members(&mut s, json!({"id": outer, "page": 1})),
        json!({"page": 1, "id": 5, "count": 2, "members": [{"id": 3, "group": false}, {"id": 4, "group": true}]})
    );
    assert_eq!(members(&mut s, json!({"id": inner}))["members"], json!([{"id": 2, "group": false}, {"id": 1, "group": false}]));
}

#[test]
fn a_group_with_no_members_is_a_group_that_lists_none() {
    let mut s = blank_session();
    assert_eq!(drop_shape(&mut s, "rectangle", 2.0, 2.0), 1);
    assert_eq!(drop_shape(&mut s, "rectangle", 6.0, 2.0), 2);
    run(&mut s, "shape.convert_to_group", json!({"ids": [1], "break_master": true}));
    assert_eq!(members(&mut s, json!({"id": 1})), json!({"page": 1, "id": 1, "count": 0, "members": []}));
    let outer = group(&mut s, &[1, 2]);
    assert_eq!(members(&mut s, json!({"id": outer}))["members"], json!([{"id": 1, "group": true}, {"id": 2, "group": false}]));
}

#[test]
fn a_shape_that_is_no_group_and_a_shape_that_is_not_there_are_refused_in_words() {
    let mut s = blank_session();
    assert_eq!(drop_shape(&mut s, "rectangle", 2.0, 2.0), 1);
    assert_eq!(refused(&mut s, json!({"id": 1})), "shape 1 is not a group");
    assert_eq!(refused(&mut s, json!({"id": 99})), "page 1 has no shape 99");
    assert_eq!(refused(&mut s, json!({"id": 1, "page": 9})), "there is no page 9");
    assert_eq!(refused(&mut s, json!({})), "missing `id`");
    assert_eq!(refused(&mut s, json!({"id": "1"})), "`id` must be a whole number from 0 to 4294967295");
}

#[test]
fn the_page_is_the_one_named_else_the_first_page_that_holds_the_group() {
    let mut s = blank_session();
    let second = id_of(&run(&mut s, "page.add", json!({})));
    let a = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": second, "x": 2.0, "y": 2.0})));
    let b = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": second, "x": 5.0, "y": 2.0})));
    let g = group(&mut s, &[a, b]);
    let answer = members(&mut s, json!({"id": g}));
    assert_eq!(answer["page"], json!(second));
    assert_eq!(answer["members"], json!([{"id": a, "group": false}, {"id": b, "group": false}]));
    assert_eq!(refused(&mut s, json!({"id": g, "page": 1})), format!("page 1 has no shape {g}"));
}

/// One call reads at most as many members as a selection by type reads top-level shapes, 50,000, and says how many it left.
#[test]
fn a_group_with_more_members_than_one_call_reads_says_how_many_are_left() {
    let mut s = blank_session();
    let mut group = Shape::new(1);
    group.kind = ShapeType::Group;
    group.children = ShapeList::from_vec((2..=50_003).map(|id| Arc::new(Shape::new(id))).collect());
    s.edit("test group", |d| {
        Arc::make_mut(d.pages.get_mut(0).unwrap()).shapes = ShapeList::from_vec(vec![Arc::new(group)]);
        Ok(())
    })
    .unwrap();
    let answer = members(&mut s, json!({"id": 1}));
    assert_eq!((&answer["count"], &answer["unread"]), (&json!(50_000), &json!(2)));
    let listed = answer["members"].as_array().unwrap();
    assert_eq!(listed.len(), 50_000);
    assert_eq!((&listed[0]["id"], &listed[49_999]["id"]), (&json!(2), &json!(50_001)));
}
