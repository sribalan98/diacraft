//! What making shapes from rows costs, **counted** (`diacraft_doc::work`) and never timed: the page is read for the command, and not for each row.

use diacraft_doc::data_sets::ColumnType;
use serde_json::json;

use super::{ids_of, import, rect};
use crate::{blank_session, run};

/// What making a shape for each of `rows` rows costs on a page of `down` times ten pairs of wired boxes: the elements of the drawing's lists that are read, and the shapes visited to find one by
/// its `ID`.
fn costs_for(down: u32, rows: u32) -> (u64, u64) {
    let mut s = blank_session();
    let (first, second) = (rect(&mut s, 2.0), rect(&mut s, 4.0));
    let wire = run(&mut s, "connector.add", json!({"from": {"id": first}, "to": {"id": second}}))["id"].clone();
    let array = json!({"ids": [first, second, wire], "rows": down, "columns": 10, "row_spacing": 1.5, "column_spacing": 4.0, "between": "centers",
        "match_rotation": false});
    run(&mut s, "shape.array", array);
    let texts: Vec<String> = (1..=rows).map(|n| n.to_string()).collect();
    let cells: Vec<[&str; 1]> = texts.iter().map(|text| [text.as_str()]).collect();
    let table: Vec<&[&str]> = cells.iter().map(<[&str; 1]>::as_slice).collect();
    let set = import(&mut s, "numbers", &[("ID", ColumnType::Number)], &table);
    run(&mut s, "data_graphic.after_link", json!({"on": false}));
    let named: Vec<u32> = (1..=rows).collect();
    diacraft_doc::work::reset();
    let answer = run(&mut s, "data.create_shapes", json!({"set": set, "rows": named, "at": {"x": 2.0, "y": 6.0}}));
    let costs = (diacraft_doc::work::list_reads(), diacraft_doc::work::finds_visited());
    assert_eq!(ids_of(&answer).len(), texts.len());
    costs
}

/// What forty rows read and visit over what one row does, on a page of `down` times ten pairs of wired boxes. The command walks the page a few times however many rows it has, and one row pays
/// that too.
fn further_rows_cost(down: u32) -> (u64, u64) {
    let ((one_reads, one_visits), (reads, visits)) = (costs_for(down, 1), costs_for(down, 40));
    (reads.saturating_sub(one_reads), visits.saturating_sub(one_visits))
}

/// A row reads what making its shape and linking it reads, however large the page is. The page itself is walked for the command, and not for each row: from 400 wired boxes to 4,000, the 39
/// further rows may cost four walks of the 3,600 boxes added more, in all. A walk of the page for each row is 39 walks.
#[test]
fn shapes_made_from_rows_read_the_page_for_the_command_and_not_for_each_row() {
    let ((small_reads, small_visits), (large_reads, large_visits)) = (further_rows_cost(20), further_rows_cost(200));
    let bound = 4 * 3_600;
    assert!(
        large_reads <= small_reads + bound && large_visits <= small_visits + bound,
        "39 further rows read {small_reads} list elements on 400 boxes and {large_reads} on 4,000, and visit {small_visits} shapes and {large_visits}: the larger page may add {bound} of each"
    );
}
