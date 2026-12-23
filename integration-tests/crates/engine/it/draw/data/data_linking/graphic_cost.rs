//! What the data graphics of a link cost, **counted** (`diacraft_calc::work`) and never timed: the texts of all the items are put on the page in one edit, and not each in one of its own.

use diacraft_doc::data_sets::ColumnType;
use serde_json::json;

use super::import;
use crate::draw::shapes::edit::drop_shape;
use crate::{blank_session, run};

/// The commits of a link of `shapes` boxes to one row, which puts a data graphic on each.
fn commits_of_a_link(shapes: u32) -> u64 {
    let mut s = blank_session();
    let ids: Vec<u32> = (0..shapes).map(|k| drop_shape(&mut s, "legacy.rectangle", 1.0 + f64::from(k % 8), 1.0 + f64::from(k / 8))).collect();
    let columns = [("Name", ColumnType::String), ("Cost", ColumnType::Number)];
    let set = import(&mut s, "costs", &columns, &[&["Pump", "3"]]);
    diacraft_calc::work::reset();
    let answer = run(&mut s, "data.link", json!({"set": set, "row": 1, "shapes": &ids}));
    let commits = diacraft_calc::work::commits();
    assert_eq!(answer["graphics"], json!(ids), "the link puts a data graphic on each shape");
    commits
}

#[test]
fn the_data_graphics_of_a_link_settle_the_page_for_the_command_and_not_for_each_text() {
    let (few, many) = (commits_of_a_link(4), commits_of_a_link(24));
    assert!(many <= few + 4, "the page was settled {few} times for a link of 4 shapes and {many} times for one of 24");
}
