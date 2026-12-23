use super::*;

#[test]
fn a_block_fills_down_each_column_in_turn_and_shape_transform_is_three_four_and_three() {
    assert_eq!(column_breaks("Shape Transform", 10, 3), [3, 4, 3], "The way the images lay Shape Transform out");
    assert_eq!(column_breaks("Shape Transform", 10, 2), [5, 5]);
    assert_eq!(column_breaks("Shape Transform", 10, 1), [10]);
    assert_eq!(column_breaks("Protection", 11, 3), [4, 4, 3]);
    assert_eq!(column_breaks("Protection", 5, 3), [2, 2, 1]);
    assert_eq!(column_breaks("Geometry", 5, 3), [2, 2, 1]);
    assert_eq!(column_breaks("X", 2, 3), [1, 1], "no column is empty");
    assert_eq!(column_breaks("X", 1, 3), [1]);
    assert_eq!(column_breaks("X", 0, 3), Vec::<usize>::new());
    assert_eq!(column_breaks("X", 4, 0), Vec::<usize>::new());
    for cells in 0..40 {
        for columns in 0..5 {
            let breaks = column_breaks("Group", cells, columns);
            let (sum, empty) = (breaks.iter().sum::<usize>(), breaks.contains(&0));
            assert_eq!(
                (sum == if columns == 0 { 0 } else { cells }, empty, breaks.len() <= columns.max(1)),
                (true, false, true),
                "{cells} in {columns}: {breaks:?}"
            );
        }
    }
}
