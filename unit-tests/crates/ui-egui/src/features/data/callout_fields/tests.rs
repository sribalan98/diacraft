use super::*;

/// A dialog on `count` rows, every one ticked and in `chosen`, last first.
fn crowded(count: usize) -> CalloutFieldsDialog {
    let name = |n: usize| format!("row{n:06}");
    CalloutFieldsDialog {
        page: 1,
        id: 2,
        rows: (0..count).map(|n| FieldRow { row: name(n), words: name(n), on: true }).collect(),
        chosen: (0..count).rev().map(name).collect(),
        labels: true,
        separator: ":".to_owned(),
    }
}

/// OK matches the rows by a map: the counted work is at most four looks for each row.
#[test]
fn the_rows_of_ok_are_matched_by_name_without_a_look_at_every_row_for_each() {
    let dialog = crowded(100_000);
    crate::work::reset();
    let params = dialog.params();
    let rows = params["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 100_000);
    assert_eq!(rows[0], "row099999", "the rows the callout showed keep their order");
    let work = crate::work::work();
    assert!(work.callout_rows_seen >= 100_000, "each row is looked at: {}", work.callout_rows_seen);
    assert!(work.callout_rows_seen <= 4 * 100_000, "at most four looks for each row: {}", work.callout_rows_seen);
}
