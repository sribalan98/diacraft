use super::super::{ParaKey, paragraph_row};
use super::*;

#[test]
fn the_rows_of_a_kind_are_numbered_in_the_order_they_come_and_stop_at_what_a_reader_takes() {
    let mut rows = Rows::new(10u8);
    assert_eq!((rows.row(10), rows.row(20), rows.row(10), rows.row(30), rows.row(20)), (Some(0), Some(1), Some(0), Some(2), Some(1)));
    let mut full = Rows::new(0u32);
    for k in 1..MAX_ROWS {
        assert_eq!(full.row(u32::try_from(k).unwrap()), Some(u32::try_from(k).unwrap()));
    }
    assert_eq!(full.row(MAX_ROWS as u32), None, "no room for the 65,537th");
    assert_eq!(full.row(5), Some(5), "a format that is there is found");
}

#[test]
fn a_paragraph_row_holds_its_alignment_and_its_direction_and_row_0_only_a_right_to_left_one() {
    let cells = |ix: usize, key: ParaKey| {
        let row = paragraph_row(ix, &key);
        let number = |name: &str| row.cells.get(name).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number);
        (row.ix, number("HorzAlign"), number("Flags"))
    };
    assert_eq!(cells(0, ParaKey { align: 1, flags: 0 }), (Some(0), Some(1.0), None), "row 0 leaves a left-to-right direction to the root");
    assert_eq!(cells(3, ParaKey { align: 1, flags: 0 }), (Some(3), Some(1.0), Some(0.0)), "a later row states it, as every cell the root states");
    assert_eq!(cells(3, ParaKey { align: 2, flags: 1 }), (Some(3), Some(2.0), Some(1.0)), "right to left is `Flags` 1 beside the alignment");
    // The same alignment in the two directions is two rows: a label's paragraphs are keyed by both.
    let mut rows = Rows::new(ParaKey { align: 0, flags: 0 });
    assert_eq!(
        (rows.row(ParaKey { align: 0, flags: 1 }), rows.row(ParaKey { align: 0, flags: 0 }), rows.row(ParaKey { align: 0, flags: 1 })),
        (Some(1), Some(0), Some(1))
    );
}
