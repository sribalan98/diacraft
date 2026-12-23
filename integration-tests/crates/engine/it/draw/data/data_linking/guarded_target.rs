//! A linked field whose value is a `SETATREF` of a guarded cell: the guarded cell is left (`docs/commands/data.md`, `data.link`), and the rest of the row is written, through
//! `Session::execute` as the control channel, the CLI and MCP call it.

use serde_json::json;

use super::{costs, no_graphics, rect, value};
use crate::draw::data::shapedata::{define, value_of};
use crate::{blank_session, run};

#[test]
fn a_guarded_cell_a_setatref_names_is_left_and_the_other_fields_of_the_row_are_linked() {
    let mut s = blank_session();
    no_graphics(&mut s);
    let (id, other) = (rect(&mut s, 2.0), rect(&mut s, 5.0));
    define(&mut s, id, json!([{"label": "Cost", "name": "Cost", "type": "number", "value": "1"}]));
    for (cell, formula) in [("Prop.Cost", "SETATREF(Height)"), ("Height", "GUARD(1 in)")] {
        run(&mut s, "sheet.set_cell", json!({"id": id, "cell": cell, "formula": formula, "force": true}));
    }
    let set = costs(&mut s);
    let answer = s.execute("data.link", &json!({"set": set, "row": 1, "shapes": [id, other]}));
    assert!(answer.is_ok(), "the guarded cell alone is left: {answer:?}");
    assert_eq!(value(&s, id, "_VisDM_Name").as_deref(), Some("Ann"));
    assert_eq!(value(&s, other, "_VisDM_Cost").as_deref(), Some("12"));
    assert_eq!(run(&mut s, "sheet.cell", json!({"id": id, "cell": "Height"}))["formula"], json!("GUARD(1 in)"));
}

#[test]
fn a_link_says_how_many_guarded_values_it_left() {
    let mut s = blank_session();
    no_graphics(&mut s);
    let id = rect(&mut s, 2.0);
    define(&mut s, id, json!([{"label": "Cost", "name": "Cost", "type": "number", "value": "1"}]));
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "Prop.Cost", "formula": "GUARD(5)", "force": true}));
    let set = costs(&mut s);
    let answer = run(&mut s, "data.link", json!({"set": set, "row": 1, "shapes": [id]}));
    assert_eq!(answer["notes"], json!(["1 guarded value is left"]));
    assert_eq!(run(&mut s, "sheet.cell", json!({"id": id, "cell": "Prop.Cost"}))["formula"], json!("GUARD(5)"));
}

#[test]
fn a_new_heading_leaves_a_guarded_label_and_renames_the_others() {
    let mut s = blank_session();
    no_graphics(&mut s);
    let (id, other) = (rect(&mut s, 2.0), rect(&mut s, 5.0));
    let set = costs(&mut s);
    run(&mut s, "data.link", json!({"set": set, "row": 1, "shapes": [id, other]}));
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "Prop._VisDM_Cost.Label", "formula": "=GUARD(\"Mine\")", "force": true}));
    let answer = s.execute("data.columns", &json!({"set": set, "column": "Cost", "display_name": "Price"}));
    assert_eq!(answer.map(|a| a["notes"].clone()).ok(), Some(json!(["1 guarded value is left"])));
    assert_eq!(value_of(&s, id, "_VisDM_Cost", "Label").as_deref(), Some("Mine"));
    assert_eq!(value_of(&s, other, "_VisDM_Cost", "Label").as_deref(), Some("Price"));
}
