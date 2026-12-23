//! The shapes an item sets cells of are asked for their layers together, in one walk of their page.

use diacraft_calc::EvalOptions;
use diacraft_doc::{Document, RowKey};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use serde_json::json;

use super::run;
use crate::draw::behavior::actions::contract_tests::blank;

/// The shapes of the page.
const SHAPES: u32 = 1_000;
/// The shapes the item sets a cell of: the last ones of the page.
const TARGETS: u32 = 32;

/// A page of [`SHAPES`] shapes whose shape 1 sets `User.n` of the last [`TARGETS`] of them, with the last one on a locked layer.
fn drawing() -> Document {
    let calls: Vec<String> = (SHAPES - TARGETS + 1..=SHAPES).map(|id| format!("SETF(GETREF(Sheet.{id}!User.n),8)")).collect();
    let first = ShapeBuilder::new(1).row_cell("User", None, RowKey::name("n"), "Value", "3").row_formula(
        "Actions",
        None,
        RowKey::name("All"),
        "Action",
        &calls.join("+"),
        "0",
    );
    let page = (2..=SHAPES)
        .fold(PageBuilder::new().shape(first), |page, id| page.shape(ShapeBuilder::new(id).row_cell("User", None, RowKey::name("n"), "Value", "3")));
    let mut s = blank();
    s.edit("build", |d| {
        *d = DocBuilder::new().page(1, page).build();
        Ok(())
    })
    .unwrap();
    for (command, params) in [
        ("layer.add", json!({"page": 1, "name": "Held"})),
        ("layer.assign", json!({"page": 1, "ids": [SHAPES], "layers": ["Held"]})),
        ("layer.set", json!({"page": 1, "layer": "Held", "lock": true})),
    ] {
        s.execute(command, &params).unwrap();
    }
    s.document().unwrap().clone()
}

#[test]
fn the_targets_of_an_item_are_asked_for_their_layers_in_one_walk_of_the_page() {
    let mut doc = drawing();
    crate::tally::draw::reset();
    let ran = run(&mut doc, (1, 1), "All", &EvalOptions::default()).unwrap();
    let walked = crate::tally::draw::nodes_walked();
    assert_eq!(ran.notes, ["1 call of the item left out: the shape it sets a cell of is on a locked layer"]);
    assert!(walked <= 4 * usize::try_from(SHAPES).unwrap(), "{walked} shapes walked for {TARGETS} targets on a page of {SHAPES}");
}
