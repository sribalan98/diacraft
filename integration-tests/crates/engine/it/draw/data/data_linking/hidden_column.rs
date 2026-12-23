//! A column hidden and shown again on a shape whose master holds the linked fields, through `Session::execute` as the control channel, the CLI and
//! MCP call it.

use serde_json::json;

use super::{costs, link_row, no_graphics, rect, value};
use crate::draw::shapes::edit::id_of;
use crate::{blank_session, run};

#[test]
fn a_column_shown_again_gives_its_field_back_to_an_instance_of_a_master_that_holds_it() {
    let mut s = blank_session();
    no_graphics(&mut s);
    let first = rect(&mut s, 2.0);
    let set = costs(&mut s);
    link_row(&mut s, set, 1, &[first]);
    run(&mut s, "master.from_shapes", json!({"stencil": "document", "page": 1, "shapes": [first], "name": "Linked"}));
    let instance = id_of(&run(&mut s, "shape.drop", json!({"master": "Linked", "stencil": "document", "page": 1, "x": 6.0, "y": 6.0})));
    link_row(&mut s, set, 2, &[instance]);
    run(&mut s, "data.columns", json!({"set": set, "column": "Cost", "visible": false}));

    let answer = s.execute("data.columns", &json!({"set": set, "column": "Cost", "visible": true}));
    assert!(answer.is_ok(), "the column is shown again: {answer:?}");
    assert_eq!(value(&s, first, "_VisDM_Cost").as_deref(), Some("12"));
    assert_eq!(value(&s, instance, "_VisDM_Cost").as_deref(), Some("20"));
}
