use super::*;

#[test]
fn a_blocks_cells_are_found_by_their_line_and_column_and_back() {
    let sec = VSec { first: 0, lines: 5, breaks: vec![3, 4, 3], block: 10, rows: 4 };
    assert_eq!(sec.cell_at(0, 0), Some(0));
    assert_eq!(sec.cell_at(2, 0), Some(2));
    assert_eq!(sec.cell_at(3, 0), None, "the first column holds three");
    assert_eq!(sec.cell_at(0, 1), Some(3));
    assert_eq!(sec.cell_at(3, 1), Some(6));
    assert_eq!(sec.cell_at(0, 2), Some(7));
    assert_eq!(sec.cell_at(0, 3), None);
    for index in 0..10 {
        let (r, c) = sec.place_of(index).unwrap();
        assert_eq!(sec.cell_at(r, c), Some(index));
    }
    assert_eq!(sec.place_of(10), None);
}
