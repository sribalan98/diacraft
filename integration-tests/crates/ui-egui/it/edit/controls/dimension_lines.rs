//! A dimension line of the Dimensioning stencils in the window: its ends are dragged to the shapes it measures and stay glued to them, its label is the
//! distance between them, and its right-click menu opens its precision and units.

use diacraft_engine::doc::{Owner, Resolver, TextPart};
use diacraft_engine::draw::shown_parts_with;
use egui::{Modifiers, Pos2};
use serde_json::{Value, json};

use crate::edit::guides::guides::page_id;
use crate::edit::text::editing::{at, drag_with, edit_window};
use crate::support::{Rest, Window, click, move_to, run_command};

const HORIZONTAL: &str = "dimensioning-engineering.horizontal";

fn dropped(w: &mut Window, master: &str, x: f64, y: f64) -> u32 {
    let page = page_id(w);
    let made = w.state_mut().execute("shape.drop", &json!({"master": master, "page": page, "x": x, "y": y})).unwrap();
    w.rest();
    u32::try_from(made["id"].as_u64().unwrap()).unwrap()
}

/// What shape `id` shows, its field among it.
fn words(w: &Window, id: u32) -> String {
    let doc = w.state().session().document().unwrap();
    let shape = doc.find_shape(Owner::Page(page_id(w)), id).unwrap();
    let parts = shown_parts_with(&Resolver::new(doc), &shape).into_owned();
    parts
        .iter()
        .filter_map(|part| match part {
            TextPart::Chars(text) | TextPart::Fld { text, .. } => Some(text.to_string()),
            _ => None,
        })
        .collect::<String>()
        .trim()
        .to_owned()
}

fn placement(w: &mut Window, id: u32) -> Value {
    let page = page_id(w);
    w.state_mut().execute("shape.placement", &json!({"ids": [id], "page": page})).unwrap()["shapes"][0].clone()
}

/// Where the end of line `id` stands, in inches of the page.
fn end_at(w: &mut Window, id: u32, end: &str) -> (f64, f64) {
    let placed = placement(w, id);
    (placed[end]["x"].as_f64().unwrap(), placed[end]["y"].as_f64().unwrap())
}

fn right_click(w: &mut Window, pos: Pos2) {
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(egui::Event::PointerButton { pos, button: egui::PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        w.step();
    }
    w.rest();
}

/// The length the label says, a number in the page's unit.
fn length(w: &Window, id: u32) -> f64 {
    let shown = words(w, id);
    shown.parse().unwrap_or_else(|_| panic!("{shown:?} is no number"))
}

#[test]
fn the_ends_of_a_dimension_line_dragged_to_two_shapes_stay_glued_and_its_label_is_their_distance() {
    let mut w = edit_window([1280.0, 900.0]);
    let (a, b) = (dropped(&mut w, "rectangle", 2.5, 4.0), dropped(&mut w, "rectangle", 6.5, 4.0));
    let line = dropped(&mut w, HORIZONTAL, 4.5, 6.5);
    run_command(&mut w, "edit.select", json!({"ids": [line]}));
    let top = |w: &mut Window, id: u32| {
        let placed = placement(w, id);
        let of = |name: &str| placed[name].as_f64().unwrap();
        (of("x"), of("y") + of("height") / 2.0)
    };
    for (end, shape) in [("begin", a), ("end", b)] {
        let (from, to) = (end_at(&mut w, line, end), top(&mut w, shape));
        drag_with(&mut w, from, to, Modifiers::NONE);
        w.rest();
        assert_eq!(placement(&mut w, line)[end]["glued"]["id"], json!(shape), "the {end} of the line is glued to the shape it was let go on");
    }
    let four = length(&w, line);
    run_command(&mut w, "shape.move", json!({"ids": [b], "dx": 1.0, "dy": 0.0}));
    assert!((length(&w, line) / four - 5.0 / 4.0).abs() < 2.0e-3, "4 inches apart, then 5: {four} and {}", length(&w, line));
    assert_eq!(placement(&mut w, line)["end"]["glued"]["id"], json!(b), "still glued");
}

#[test]
fn the_menu_of_a_dimension_line_opens_its_precision_and_units_and_the_label_follows_them() {
    let mut w = edit_window([1280.0, 900.0]);
    let line = dropped(&mut w, HORIZONTAL, 4.0, 5.0);
    let before = words(&w, line);
    run_command(&mut w, "edit.select", json!({"ids": [line]}));
    let (x0, y0) = end_at(&mut w, line, "begin");
    let (x1, y1) = end_at(&mut w, line, "end");
    let placed = placement(&mut w, line);
    let height = placed["height"].as_f64().unwrap();
    // The ends stand at the middle of the box's height, and the dimension line runs along its top.
    let on_line = at(&w, (x0 + x1) / 2.0, (y0 + y1) / 2.0 + height / 2.0);
    right_click(&mut w, on_line);
    let row = w.state().element("menu.ShapeAction.PrecisionUnits").expect("Precision & Units... is on the line's menu").clone();
    assert!(row.enabled);
    click(&mut w, row.rect.center());
    w.rest();
    let card = w.state().window_state()["shapeData"]["ask"].clone();
    assert_eq!(card["id"], json!(line), "its card is open: {card}");
    let rows: Vec<&str> = card["fields"].as_array().unwrap().iter().filter_map(|field| field["row"].as_str()).collect();
    assert_eq!(rows, ["Precision", "Units", "UnitsDisplay"]);
    run_command(&mut w, "shapedata.set", json!({"id": line, "row": "Precision", "value": "0.0000"}));
    run_command(&mut w, "shapedata.set", json!({"id": line, "row": "UnitsDisplay", "value": "Show Units"}));
    // On a page in inches the unit is the inch mark, as `0.9843"`.
    let after = words(&w, line);
    let number: String = after.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
    assert_eq!(number.split_once('.').map(|(_, decimals)| decimals.len()), Some(4), "four decimals: {before} and {after}");
    assert!(after.len() > number.len(), "a unit follows the number: {before} and {after}");
}
