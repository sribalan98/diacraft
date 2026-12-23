//! What linking many shapes costs, **counted** (`diacraft_doc::work`) and never timed: the rows and the links of a data set are read once for the
//! command, and not once for each shape linked.

use diacraft_doc::data_sets::ColumnType;
use serde_json::json;

use super::{import, link_row, rect};
use crate::{blank_session, run};

/// The rows and links of the data set that are read to link `shapes` boxes to one row.
fn reads_of_a_link(shapes: u32) -> u64 {
    let mut s = blank_session();
    let ids: Vec<u32> = (0..shapes).map(|_| rect(&mut s, 2.0)).collect();
    let set = import(&mut s, "one", &[("ID", ColumnType::Number)], &[&["1"]]);
    run(&mut s, "data_graphic.after_link", json!({"on": false}));
    diacraft_doc::work::reset();
    let answer = link_row(&mut s, set, 1, &ids);
    assert_eq!(answer["linked"], json!(ids));
    diacraft_doc::work::link_reads()
}

/// The rows and links of the data set that are read to duplicate `shapes` boxes, each linked to a row of its own.
fn reads_of_a_duplicate(shapes: u32) -> u64 {
    let mut s = blank_session();
    let ids: Vec<u32> = (0..shapes).map(|_| rect(&mut s, 2.0)).collect();
    let texts: Vec<String> = (1..=shapes).map(|n| n.to_string()).collect();
    let cells: Vec<[&str; 1]> = texts.iter().map(|text| [text.as_str()]).collect();
    let table: Vec<&[&str]> = cells.iter().map(<[&str; 1]>::as_slice).collect();
    let set = import(&mut s, "each", &[("ID", ColumnType::Number)], &table);
    run(&mut s, "data_graphic.after_link", json!({"on": false}));
    for (row, &id) in (1..).zip(&ids) {
        link_row(&mut s, set, row, &[id]);
    }
    diacraft_doc::work::reset();
    run(&mut s, "shape.duplicate", json!({"ids": ids}));
    diacraft_doc::work::link_reads()
}

/// Twice the shapes are twice the reads; three times leaves room for what does not depend on them. A scan of the links for each shape is four times.
#[test]
fn the_rows_and_links_read_to_link_many_shapes_grow_with_the_shapes() {
    let (some, twice) = (reads_of_a_link(60), reads_of_a_link(120));
    assert!(some > 0 && twice <= some * 3, "60 shapes read {some} rows and links, and 120 shapes {twice}");
}

#[test]
fn the_rows_and_links_read_to_duplicate_linked_shapes_grow_with_the_shapes() {
    let (some, twice) = (reads_of_a_duplicate(60), reads_of_a_duplicate(120));
    assert!(some > 0 && twice <= some * 3, "60 shapes read {some} rows and links, and 120 shapes {twice}");
}
