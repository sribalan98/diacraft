//! A linked field whose value is a `SETATREF`: the value goes to the cell its first argument names, and the formula stays, through
//! `Session::execute` as the control channel, the CLI and MCP call it.

use serde_json::json;

use super::{costs, link_row, no_graphics, rect};
use crate::draw::data::shapedata::{cell, define};
use crate::{blank_session, run};

/// Links row 1 (Cost 12) to a shape whose field Cost holds `formula`, with `{other}` the ID of a second shape. → the formula the field holds then, and the number of the cell `named` of the
/// shape, or of the second one.
fn linked(formula: &str, named: &str, of_the_other: bool) -> (Option<String>, f64) {
    let mut s = blank_session();
    no_graphics(&mut s);
    let (id, other) = (rect(&mut s, 2.0), rect(&mut s, 5.0));
    run(&mut s, "sheet.add_section", json!({"id": id, "section": "User"}));
    run(&mut s, "sheet.add_row", json!({"id": id, "section": "User", "name": "Rate"}));
    define(&mut s, id, json!([{"label": "Cost", "name": "Cost", "type": "number", "value": "1"}]));
    let formula = formula.replace("{other}", &other.to_string());
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "Prop.Cost", "formula": formula, "force": true}));
    let set = costs(&mut s);
    link_row(&mut s, set, 1, &[id]);
    let held = cell(&s, id, "Cost", "Value").and_then(|c| c.0);
    let of = if of_the_other { other } else { id };
    let number = run(&mut s, "sheet.cell", json!({"id": of, "cell": named}))["value"].as_f64().unwrap();
    (held.map(|h| h.replace(&format!("Sheet.{other}!"), "Sheet.{other}!")), number)
}

#[test]
fn a_linked_value_goes_to_the_user_cell_a_setatref_names_and_the_formula_stays() {
    assert_eq!(linked("SETATREF(User.Rate)", "User.Rate", false), (Some("SETATREF(User.Rate)".to_owned()), 12.0));
}

#[test]
fn a_linked_value_goes_to_the_cell_of_another_shape_a_setatref_names_and_the_formula_stays() {
    assert_eq!(linked("SETATREF(Sheet.{other}!Height)", "Height", true), (Some("SETATREF(Sheet.{other}!Height)".to_owned()), 12.0));
}

#[test]
fn a_linked_field_keeps_a_setatref_that_says_what_to_write() {
    let formula = "SETATREF(Height,SETATREFEXPR(1)*2)";
    assert_eq!(linked(formula, "Height", false).0.as_deref(), Some(formula));
}
