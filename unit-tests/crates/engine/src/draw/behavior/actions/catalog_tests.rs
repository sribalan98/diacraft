//! Through the catalogue: what a stencil family declares in its metadata (`ActionRow::does`, `Catalog::on_drop`) is what runs, with no declaration of a test's.

use serde_json::{Value, json};

use super::contract_tests::{blank, drop, run};
use super::effect_tests::{set, value};
use super::{Dialog, drop_dialog};
use crate::Session;
use crate::stencil::synthetic::registry::{self, OBSERVED, VARIANTS};

fn item(s: &mut Session, id: u32, row: &str) -> Value {
    run(s, "shape.actions", json!({"id": id}))["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["row"] == row)
        .cloned()
        .unwrap_or_else(|| panic!("{row} is not on the menu"))
}

#[test]
fn a_catalogue_row_that_declares_an_effect_runs_it() {
    let _catalogue = registry::install();
    let mut s = blank();
    let id = drop(&mut s, OBSERVED, 3.0, 3.0);
    // The family writes the row hidden, and a hidden row is not chosen.
    let error = s.execute("shape.run_action", &json!({"id": id, "row": "Ticked"})).unwrap_err().to_string();
    assert!(error.contains("not on the shape's menu"), "{error}");
    set(&mut s, id, "Actions.Ticked.Invisible", "0");
    set(&mut s, id, "User.Note.Value", "0");
    let shown = item(&mut s, id, "Ticked");
    assert_eq!(shown["enabled"], true, "{shown}");
    assert_eq!(shown["effect"], "toggle", "{shown}");
    let answer = run(&mut s, "shape.run_action", json!({"id": id, "row": "Ticked"}));
    assert_eq!(answer["changed"], true, "{answer}");
    assert!((value(&s, id, "User.Note.Value") - 1.0).abs() < 1e-9);
    run(&mut s, "shape.run_action", json!({"id": id, "row": "Ticked"}));
    assert!(value(&s, id, "User.Note.Value").abs() < 1e-9);
    assert_eq!(item(&mut s, id, "Ticked")["checked"], false);
    // A row of the same menu that declares nothing is as it was.
    assert_eq!(item(&mut s, id, "Properties")["effect"], "shape_data");
    assert_eq!(item(&mut s, id, "Greyed")["enabled"], false);
}

#[test]
fn the_catalogue_names_the_dialog_of_a_drop_and_a_programs_drop_opens_none() {
    let _catalogue = registry::install();
    let mut s = blank();
    // `drop` holds that the command answers no `opens`.
    let asks = drop(&mut s, OBSERVED, 3.0, 3.0);
    let silent = drop(&mut s, VARIANTS, 6.0, 3.0);
    let doc = s.document().unwrap();
    assert_eq!(drop_dialog(doc, 1, asks), Some(Dialog::LineEnds));
    assert_eq!(drop_dialog(doc, 1, silent), None);
}
