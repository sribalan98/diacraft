use std::sync::Arc;

use diacraft_doc::{Owner, ShapeList};

use super::*;
use crate::stencil::{ensure_master, find_master};

/// The cells of the shape of a built-in master that call `THEMEVAL`.
fn reading(master: &str) -> Vec<String> {
    let mut doc = Document::new_blank();
    let id = ensure_master(&mut doc, find_master(master).unwrap()).unwrap();
    let shape = doc.master(id).unwrap().shapes.get(0).unwrap().clone();
    cells_that_read_the_theme(&shape.sheet).iter().map(|addr| format!("{addr:?}")).collect()
}

#[test]
fn a_master_whose_fill_and_text_are_theme_formulas_names_those_cells_and_a_plain_master_names_none() {
    let person = reading("c4.person");
    assert!(person.iter().any(|a| a.contains("FillForegnd")), "the fill: {person:?}");
    assert!(person.iter().any(|a| a.contains("Character") && a.contains("Color")), "the text colour of a row of the Character section: {person:?}");
    assert!(reading("rectangle").is_empty(), "a master with no theme formula costs nothing");
    assert!(reading("c4.infrastructure-node").iter().all(|a| !a.contains("FillForegnd")), "the infrastructure node keeps the style's fill");
}

#[test]
fn a_shape_with_very_many_cells_that_read_the_theme_names_at_most_the_cap() {
    let mut sheet = Sheet::default();
    for k in 0..(3 * MAX_CELLS) {
        sheet.cells.insert(diacraft_doc::CellName::new(&format!("User{k}")), Cell::with_formula("THEMEVAL(\"AccentColor\")", None));
    }
    assert_eq!(cells_that_read_the_theme(&sheet).len(), MAX_CELLS);
}

#[test]
#[expect(clippy::cast_possible_truncation, reason = "MAX_SHAPES is 256, so the member count fits u32")]
fn the_places_of_a_shape_are_it_first_and_its_members_up_to_the_cap() {
    let at = ShapeRef::top(Owner::Page(1), 0);
    let mut shape = Shape::new(1);
    let members: Vec<Arc<Shape>> = (2..2 + 3 * MAX_SHAPES as u32).map(|id| Arc::new(Shape::new(id))).collect();
    shape.children = ShapeList::from_vec(members);
    let found = places(&at, &shape);
    assert_eq!(found.len(), MAX_SHAPES, "the cap holds");
    assert_eq!(found[0], at, "the shape is first");
    assert_eq!(found[1], at.child(0), "then its members in order");
    assert_eq!(places(&at, &Shape::new(1)), vec![at.clone()], "a shape with no member is its own place");
}
