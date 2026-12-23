//! A connector whose two ends are glued to the whole of two shapes one after the other, as a template picture's recipe makes it and as a person does who drops a connector master and
//! drags its begin and then its end onto two shapes: the pair of places gives, the same as `connector.add` makes in one step and as a move of either shape leaves.
//!
//! The shapes are the Chen template's: an entity and a relationship, neither with a connection point, side by side as the template's picture draws them. The dropped master is a line at
//! 45 degrees, so the far end that stands when the begin is glued is not where the other shape is.

use diacraft_doc::Document;
use diacraft_engine::Session;
use diacraft_engine::draw::shape_corners;
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, id_of, num};
use crate::run;

/// How near two places are the same one, in inches.
const SAME: f64 = 1.0e-6;

type P = (f64, f64);

/// A new drawing of the Chen template in metric units with an entity and a relationship dropped at the places the template's picture gives them: their `ID`s.
fn chen(relationship: P) -> (Session, u32, u32) {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"template": "chen_notation", "units": "metric"}));
    let entity = drop_chen(&mut s, "chen.entity", (1.6, 4.4));
    let diamond = drop_chen(&mut s, "chen.relationship", relationship);
    (s, entity, diamond)
}

fn drop_chen(s: &mut Session, master: &str, at: P) -> u32 {
    id_of(&run(s, "shape.drop", json!({"master": master, "stencil": "chen", "page": 1, "x": at.0, "y": at.1})))
}

/// The Chen link dropped between the two shapes, as the picture's recipe drops it: at the middle of their places, a line at 45 degrees.
fn drop_link(s: &mut Session, between: (P, P)) -> u32 {
    drop_chen(s, "chen.link", ((between.0.0 + between.1.0) / 2.0, (between.0.1 + between.1.1) / 2.0))
}

fn reconnect(s: &mut Session, link: u32, end: &str, target: Value) {
    run(s, "connector.reconnect", json!({"id": link, "end": end, "target": target, "page": 1}));
}

/// Where the begin and the end of connector `id` are.
fn ends(d: &Document, id: u32) -> (P, P) {
    ((num(d, id, "BeginX"), num(d, id, "BeginY")), (num(d, id, "EndX"), num(d, id, "EndY")))
}

fn assert_same(got: P, want: P, what: &str) {
    assert!((got.0 - want.0).abs() < SAME && (got.1 - want.1).abs() < SAME, "{what}: {got:?}, want {want:?}");
}

fn assert_same_ends(got: (P, P), want: (P, P), what: &str) {
    assert_same(got.0, want.0, &format!("{what}, begin"));
    assert_same(got.1, want.1, &format!("{what}, end"));
}

/// The box of shape `id` on page 1: lower left and upper right.
fn box_of(d: &Document, id: u32) -> (P, P) {
    let c = shape_corners(d, 1, id).unwrap();
    (c[0], c[2])
}

/// The ends of the connector `connector.add` makes between the two shapes in one step, in a drawing of its own: the pair of places.
fn made_at_once(relationship: P) -> (P, P) {
    let (mut s, entity, diamond) = chen(relationship);
    let link = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"id": entity}, "to": {"id": diamond}})));
    ends(doc(&s), link)
}

#[test]
fn the_chen_link_glued_begin_then_end_runs_level_from_the_middle_of_the_entity_to_the_corner_of_the_relationship() {
    let (mut s, entity, diamond) = chen((4.0, 4.4));
    let link = drop_link(&mut s, ((1.6, 4.4), (4.0, 4.4)));
    reconnect(&mut s, link, "begin", json!({"id": entity}));
    reconnect(&mut s, link, "end", json!({"id": diamond}));
    let d = doc(&s);
    let (entity_box, diamond_box) = (box_of(d, entity), box_of(d, diamond));
    let middle = (entity_box.0.1 + entity_box.1.1) / 2.0;
    // The begin is the middle of the entity's right side, where the diamond is, and the end the diamond's left corner: one level line.
    assert_same_ends(ends(d, link), ((entity_box.1.0, middle), (diamond_box.0.0, (diamond_box.0.1 + diamond_box.1.1) / 2.0)), "begin then end");
    assert_same(ends(d, link).0, (ends(d, link).0.0, ends(d, link).1.1), "level");
}

#[test]
fn two_ends_glued_in_turn_are_where_a_connector_made_in_one_step_has_them_whichever_end_comes_first() {
    // The relationship level with the entity, below and to the right of it, and above and to the left of the picture's places.
    for place in [(4.0, 4.4), (4.0, 2.4), (3.0, 6.4)] {
        let want = made_at_once(place);
        let (mut s, entity, diamond) = chen(place);
        let link = drop_link(&mut s, ((1.6, 4.4), place));
        reconnect(&mut s, link, "begin", json!({"id": entity}));
        reconnect(&mut s, link, "end", json!({"id": diamond}));
        assert_same_ends(ends(doc(&s), link), want, &format!("begin then end, relationship at {place:?}"));

        let (mut s, entity, diamond) = chen(place);
        let link = drop_link(&mut s, ((1.6, 4.4), place));
        reconnect(&mut s, link, "end", json!({"id": diamond}));
        reconnect(&mut s, link, "begin", json!({"id": entity}));
        assert_same_ends(ends(doc(&s), link), want, &format!("end then begin, relationship at {place:?}"));
    }
}

#[test]
fn an_end_glued_again_to_another_shape_puts_the_other_end_where_the_pair_says() {
    // The second relationship is above the first, so the entity's end moves from its lower right corner to its upper right one.
    let place = (4.0, 6.4);
    let (mut s, entity, diamond) = chen((4.0, 4.4));
    let other = drop_chen(&mut s, "chen.relationship", place);
    let link = drop_link(&mut s, ((1.6, 4.4), (4.0, 4.4)));
    reconnect(&mut s, link, "begin", json!({"id": entity}));
    reconnect(&mut s, link, "end", json!({"id": diamond}));
    reconnect(&mut s, link, "end", json!({"id": other}));
    // The pair of the entity and the second relationship, made in one step in a drawing that has both.
    let (mut t, entity_t, _) = chen((4.0, 4.4));
    let other_t = drop_chen(&mut t, "chen.relationship", place);
    let link_t = id_of(&run(&mut t, "connector.add", json!({"page": 1, "from": {"id": entity_t}, "to": {"id": other_t}})));
    assert_same_ends(ends(doc(&s), link), ends(doc(&t), link_t), "the end moved to the second relationship");
}

#[test]
fn a_whole_glued_begin_follows_when_the_other_end_is_let_go_at_a_free_place() {
    let (mut s, entity, diamond) = chen((4.0, 4.4));
    let link = drop_link(&mut s, ((1.6, 4.4), (4.0, 4.4)));
    reconnect(&mut s, link, "begin", json!({"id": entity}));
    reconnect(&mut s, link, "end", json!({"id": diamond}));
    let free = (4.0, 6.4);
    reconnect(&mut s, link, "end", json!({"x": free.0, "y": free.1}));

    let (mut t, entity_t, _) = chen((4.0, 4.4));
    let made = id_of(&run(&mut t, "connector.add", json!({"page": 1, "from": {"id": entity_t}, "to": {"x": free.0, "y": free.1}})));
    assert_same_ends(ends(doc(&s), link), ends(doc(&t), made), "the end let go at a free place");

    let placed = ends(doc(&s), link);
    run(&mut s, "shape.move", json!({"ids": [entity], "dx": 0.0, "dy": 0.1, "page": 1}));
    run(&mut s, "shape.move", json!({"ids": [entity], "dx": 0.0, "dy": -0.1, "page": 1}));
    assert_same_ends(ends(doc(&s), link), placed, "after a move of the begin's shape there and back");
}

#[test]
fn the_glue_in_turn_is_what_a_move_of_either_shape_leaves() {
    let (mut s, entity, diamond) = chen((4.0, 4.4));
    let link = drop_link(&mut s, ((1.6, 4.4), (4.0, 4.4)));
    reconnect(&mut s, link, "begin", json!({"id": entity}));
    reconnect(&mut s, link, "end", json!({"id": diamond}));
    let made = ends(doc(&s), link);
    for shape in [entity, diamond] {
        run(&mut s, "shape.move", json!({"ids": [shape], "dx": 0.0, "dy": 0.1, "page": 1}));
        run(&mut s, "shape.move", json!({"ids": [shape], "dx": 0.0, "dy": -0.1, "page": 1}));
        assert_same_ends(ends(doc(&s), link), made, "after a move there and back");
    }
}

#[test]
fn an_end_glued_to_a_connection_point_stays_when_the_other_end_is_glued() {
    // The begin goes to the right point (row 1) of a rectangle, which has points, and the end to the relationship, which has none: the begin stays at its point.
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "metric"}));
    let rectangle = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 1.6, "y": 4.4})));
    let diamond = drop_chen(&mut s, "chen.relationship", (4.0, 2.4));
    let link = drop_link(&mut s, ((1.6, 4.4), (4.0, 2.4)));
    reconnect(&mut s, link, "begin", json!({"id": rectangle, "point": 1}));
    let begin = ends(doc(&s), link).0;
    reconnect(&mut s, link, "end", json!({"id": diamond}));
    assert_same(ends(doc(&s), link).0, begin, "the begin at its point");
}

#[test]
fn a_whole_glued_end_follows_when_the_other_end_is_glued_to_a_connection_point() {
    // The begin goes to the whole of the entity while the far end stands at the dropped line's end; the end then goes to a point of a rectangle: the begin is where
    // `connector.add` puts it for that pair, the outline point nearest the point: the entity's upper right corner, where the end stood at its lower right one.
    let place = (4.0, 6.4);
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"template": "chen_notation", "units": "metric"}));
    let entity = drop_chen(&mut s, "chen.entity", (1.6, 4.4));
    let rectangle = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": place.0, "y": place.1})));
    // Dropped level with the entity, its far end stands below and to the right of the entity's right side, so the begin is first put at the entity's lower right corner.
    let link = drop_link(&mut s, ((1.6, 4.4), (4.0, 4.4)));
    reconnect(&mut s, link, "begin", json!({"id": entity}));
    reconnect(&mut s, link, "end", json!({"id": rectangle, "point": 1}));

    let mut t = Session::isolated();
    run(&mut t, "file.new", json!({"template": "chen_notation", "units": "metric"}));
    let entity_t = drop_chen(&mut t, "chen.entity", (1.6, 4.4));
    let rectangle_t = id_of(&run(&mut t, "shape.drop", json!({"master": "rectangle", "page": 1, "x": place.0, "y": place.1})));
    let link_t = id_of(&run(&mut t, "connector.add", json!({"page": 1, "from": {"id": entity_t}, "to": {"id": rectangle_t, "point": 1}})));
    assert_same_ends(ends(doc(&s), link), ends(doc(&t), link_t), "the begin after the end went to a point");
}
