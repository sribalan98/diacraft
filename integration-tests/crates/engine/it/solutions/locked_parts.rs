//! A command that writes other shapes than the one it names leaves a locked one alone, as it does when the shape is named: a shape on a locked layer, or one with
//! `LockDelete`. Here are the menu of a space, the plants of a garden and the parts of an electrical panel.

use std::sync::Arc;

use diacraft_doc::{Owner, Shape};
use diacraft_engine::Session;
use serde_json::json;

use crate::draw::protect::protect::lock;
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::{blank_session, run};

fn shape_of(s: &Session, id: u32) -> Option<Arc<Shape>> {
    let d = doc(s);
    d.shape(&d.find_shape(Owner::Page(1), id)?).cloned()
}

/// Puts the shape on a layer of its own and locks the layer.
fn hold(s: &mut Session, id: u32) {
    run(s, "layer.add", json!({"name": "Held", "page": 1}));
    run(s, "layer.assign", json!({"ids": [id], "layers": ["Held"], "page": 1}));
    run(s, "layer.set", json!({"layer": "Held", "page": 1, "lock": true}));
}

/// Runs a call that must be refused because the shape `id` is on the locked layer "Held": the words name the shape and the layer.
fn refused_for_the_layer(s: &mut Session, id: u32, command: &str, params: &serde_json::Value) {
    let why = s.execute(command, params).expect_err("a call that would write a shape on a locked layer is refused").to_string();
    assert!(why.contains(&format!("shape {id} is on layer")) && why.contains("\"Held\""), "{command} {params}: {why}");
}

/// Union gives a space the outline of every space that overlaps it and deletes the others: not one that `shape.delete` refuses.
#[test]
fn union_of_a_space_never_deletes_a_space_that_is_locked() {
    for how in ["layer", "LockDelete"] {
        let mut s = blank_session();
        let space = drop_shape(&mut s, "walls-doors-windows.space", 4.0, 4.0);
        let other = drop_shape(&mut s, "walls-doors-windows.space", 4.5, 4.0);
        if how == "layer" {
            hold(&mut s, other);
        } else {
            lock(&mut s, other, "LockDelete", "1");
        }
        let refused = s.execute("shape.delete", &json!({"ids": [other], "page": 1}));
        assert!(refused.is_err(), "{how}: a delete that names the space is refused");
        let union = json!({"id": space, "row": "Union", "page": 1});
        if how == "layer" {
            refused_for_the_layer(&mut s, other, "shape.run_action", &union);
        } else {
            let why = s.execute("shape.run_action", &union).expect_err("Union is refused for a space locked against deletion").to_string();
            assert!(why.contains("locked against deletion"), "{why}");
        }
        assert!(shape_of(&s, other).is_some(), "{how}: the locked space is still there");
    }
}

/// The plants of a variety share their data, and a new spacing lays a block out again: a plant on a locked layer keeps its data and its place.
#[test]
fn a_plant_on_a_locked_layer_keeps_its_data_and_its_place_when_another_of_its_variety_changes() {
    let mut s = blank_session();
    run(&mut s, "stencil.open", json!({"id": "crops-kitchen-garden"}));
    let first = id_of(&run(&mut s, "shape.drop", json!({"stencil": "crops-kitchen-garden", "master": "2", "page": 1, "x": 2.0, "y": 6.0})));
    let spacing = |inches: &str| json!({"id": first, "page": 1, "values": [{"row": "Spacing", "value": inches}]});
    run(&mut s, "shapedata.set", spacing("1 in"));
    let made = run(&mut s, "garden.repeat", json!({"id": first, "rows": 1, "columns": 3, "page": 1}));
    let last = u32::try_from(made["ids"][1].as_u64().unwrap()).unwrap();
    hold(&mut s, last);
    let before = shape_of(&s, last);
    refused_for_the_layer(&mut s, last, "shapedata.set", &spacing("2 in"));
    assert!(shape_of(&s, last) == before, "the plant on the locked layer is written");
}

/// An enclosure moved carries the breakers in its spaces: not one on a locked layer, which a move that names it is refused for.
#[test]
fn a_breaker_on_a_locked_layer_stays_where_it_is_when_its_enclosure_moves() {
    let mut s = blank_session();
    run(&mut s, "stencil.open", json!({"id": "residential-equipment"}));
    let placed = |s: &mut Session, name: &str, x: f64, y: f64| {
        let params = json!({"stencil": "residential-equipment", "master": format!("residential-equipment.{name}"), "page": 1, "x": x, "y": y});
        id_of(&run(s, "shape.drop", params))
    };
    let enclosure = placed(&mut s, "enclosure-12", 2.3, 4.5);
    let breaker = placed(&mut s, "breaker", 1.66, 5.6);
    let seats = run(&mut s, "panel.inspect", json!({"page": 1}));
    assert_eq!(seats["enclosures"][0]["used"][0]["part"], breaker, "the breaker sits in the enclosure: {seats}");
    hold(&mut s, breaker);
    let before = shape_of(&s, breaker);
    refused_for_the_layer(&mut s, breaker, "shape.move", &json!({"ids": [enclosure], "page": 1, "dx": 1.0, "dy": 0.0}));
    assert!(shape_of(&s, breaker) == before, "the breaker on the locked layer is moved");
}

/// An edit that writes nothing to the plant on the locked layer goes through: a plant of another variety takes a new spacing.
#[test]
fn a_plant_of_another_variety_changes_while_a_plant_is_on_a_locked_layer() {
    let mut s = blank_session();
    run(&mut s, "stencil.open", json!({"id": "crops-kitchen-garden"}));
    let placed = |s: &mut Session, master: &str, x: f64| {
        id_of(&run(s, "shape.drop", json!({"stencil": "crops-kitchen-garden", "master": master, "page": 1, "x": x, "y": 6.0})))
    };
    let held = placed(&mut s, "2", 2.0);
    let other = placed(&mut s, "3", 6.0);
    hold(&mut s, held);
    let before = shape_of(&s, held);
    run(&mut s, "shapedata.set", json!({"id": other, "page": 1, "values": [{"row": "Spacing", "value": "2 in"}]}));
    assert!(shape_of(&s, held) == before, "the plant on the locked layer is written");
}

/// A breaker put on the space a breaker on a locked layer holds goes to a free space, and the locked one stays as it was.
#[test]
fn a_breaker_put_on_a_space_a_locked_breaker_holds_goes_to_another_space() {
    let mut s = blank_session();
    run(&mut s, "stencil.open", json!({"id": "residential-equipment"}));
    let placed = |s: &mut Session, name: &str, x: f64, y: f64| {
        let params = json!({"stencil": "residential-equipment", "master": format!("residential-equipment.{name}"), "page": 1, "x": x, "y": y});
        id_of(&run(s, "shape.drop", params))
    };
    let enclosure = placed(&mut s, "enclosure-12", 2.3, 4.5);
    let breaker = placed(&mut s, "breaker", 1.66, 5.6);
    hold(&mut s, breaker);
    let before = shape_of(&s, breaker);
    let second = placed(&mut s, "breaker", 1.66, 5.6);
    let seats = run(&mut s, "panel.inspect", json!({"page": 1}));
    let used = seats["enclosures"][0]["used"].as_array().expect("the spaces of the enclosure");
    assert!(used.iter().any(|at| at["part"] == second), "enclosure {enclosure}: the second breaker has a space: {seats}");
    assert!(shape_of(&s, breaker) == before, "the breaker on the locked layer is written");
}
