use super::*;

#[test]
fn a_palette_keeps_every_colour_when_there_are_few_and_the_most_used_ones_when_there_are_many() {
    assert_eq!(palette(&[[3, 3, 3], [1, 1, 1], [3, 3, 3]], 4), [[1, 1, 1], [3, 3, 3]]);
    let mut many: Vec<[u8; 3]> = (0..=255_u8).map(|n| [n, n, n]).collect();
    many.extend(std::iter::repeat_n([200, 10, 10], 5000));
    let cut = palette(&many, 8);
    assert!(cut.len() <= 8 && cut.contains(&[200, 10, 10]), "{cut:?}");
}
