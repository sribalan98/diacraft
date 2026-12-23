//! A column whose field takes another name because a shape holds one of that name from another data set: what the column says still reaches the
//! shapes linked before, through `Session::execute` as the control channel, the CLI and MCP call it.

use diacraft_doc::data_sets::ColumnType;
use diacraft_doc::{Owner, RowKey, SectionKey};
use diacraft_engine::Session;
use serde_json::json;

use super::{costs, import, link_row, no_graphics, rect, value};
use crate::draw::data::shapedata::{cell, define};
use crate::draw::shapes::edit::doc;
use crate::{blank_session, run};

/// The formula of the `Value` cell of the row `row` of shape `id`'s `User` section.
fn user_formula(s: &Session, id: u32, row: &str) -> Option<String> {
    let drawing = doc(s);
    let at = drawing.find_shape(Owner::Page(1), id)?;
    let found = drawing.shape(&at)?.sheet.section(&SectionKey::new("User", None))?.row(&RowKey::name(row))?;
    found.cells.get("Value")?.formula.text().map(str::to_owned)
}

/// The value of the field linking made for the column `Cost` on shape `id`, under the column's first field name or under the one it takes at a clash.
fn cost_field(s: &Session, id: u32) -> Option<String> {
    value(s, id, "_VisDM_Cost").or_else(|| value(s, id, "_VisDM_Cost_2"))
}

#[test]
fn hiding_a_column_takes_its_field_off_a_shape_linked_before_the_field_took_another_name() {
    let mut s = blank_session();
    no_graphics(&mut s);
    let (before, both) = (rect(&mut s, 2.0), rect(&mut s, 5.0));
    let set = costs(&mut s);
    let other = import(&mut s, "prices", &[("Cost", ColumnType::Number)], &[&["50"]]);
    link_row(&mut s, set, 1, &[before]);
    link_row(&mut s, other, 1, &[both]);
    link_row(&mut s, set, 2, &[both]);
    assert_eq!(cost_field(&s, before).as_deref(), Some("12"));

    run(&mut s, "data.columns", json!({"set": set, "column": "Cost", "visible": false}));

    assert_eq!(value(&s, both, "_VisDM_Cost").as_deref(), Some("50"), "the field of the other data set stays");
    assert_eq!(cost_field(&s, before), None, "the field of the hidden column is gone");
}

#[test]
fn a_formula_naming_the_field_follows_the_new_name_on_a_shape_linked_before() {
    let mut s = blank_session();
    no_graphics(&mut s);
    let (before, both, elsewhere) = (rect(&mut s, 2.0), rect(&mut s, 5.0), rect(&mut s, 8.0));
    let set = costs(&mut s);
    let other = import(&mut s, "prices", &[("Cost", ColumnType::Number)], &[&["50"]]);
    link_row(&mut s, set, 1, &[before]);
    let read = format!("Sheet.{before}!Prop._VisDM_Cost");
    run(&mut s, "sheet.add_section", json!({"id": elsewhere, "section": "User"}));
    run(&mut s, "sheet.add_row", json!({"id": elsewhere, "section": "User", "name": "Read"}));
    run(&mut s, "sheet.set_cell", json!({"id": elsewhere, "cell": "User.Read", "formula": read}));
    link_row(&mut s, other, 1, &[both]);
    link_row(&mut s, set, 2, &[both]);

    assert_eq!(user_formula(&s, elsewhere, "Read"), Some(format!("Sheet.{before}!Prop._VisDM_Cost_2")));
    assert_eq!(value(&s, before, "_VisDM_Cost_2").as_deref(), Some("12"), "the field takes the column's new name");
    assert_eq!(cell(&s, before, "_VisDM_Cost", "Value"), None, "and the old one is gone");
}

#[test]
fn the_new_name_is_free_on_every_shape_linked_to_the_set() {
    let mut s = blank_session();
    no_graphics(&mut s);
    let (before, both) = (rect(&mut s, 2.0), rect(&mut s, 5.0));
    let set = costs(&mut s);
    let other = import(&mut s, "prices", &[("Cost", ColumnType::Number)], &[&["50"]]);
    link_row(&mut s, set, 1, &[before]);
    let fields = json!([{"row": "_VisDM_ID"}, {"row": "_VisDM_Name"}, {"row": "_VisDM_Cost"}, {"name": "_VisDM_Cost_2", "label": "Mine"}]);
    define(&mut s, before, fields);
    link_row(&mut s, other, 1, &[both]);
    link_row(&mut s, set, 2, &[both]);

    assert_eq!(value(&s, both, "_VisDM_Cost_3").as_deref(), Some("20"));
    assert_eq!(value(&s, before, "_VisDM_Cost_3").as_deref(), Some("12"));
}
