use super::super::tests::grid;
use super::*;

#[test]
fn arrows_home_end_and_the_page_keys_move_along_rows_and_columns() {
    let g = grid();
    let go = |from: &str, m: Move| g.go(from, m).unwrap();
    assert_eq!((go("a", Move::Next), go("d", Move::Previous), go("c", Move::Next)), ("b".into(), "c".into(), "d".into()));
    assert_eq!((go("a", Move::Previous), go("l", Move::Next)), ("a".into(), "l".into()), "the ends stay");
    assert_eq!((go("b", Move::Down), go("d", Move::Down), go("d", Move::Up)), ("d".into(), "e".into(), "a".into()));
    assert_eq!((go("g", Move::Down), go("j", Move::Down), go("a", Move::Up), go("k", Move::Down)), ("j".into(), "l".into(), "a".into(), "k".into()));
    assert_eq!((go("b", Move::RowEnd), go("c", Move::RowStart), go("d", Move::RowEnd)), ("c".into(), "a".into(), "d".into()));
    assert_eq!((go("b", Move::ColumnEnd), go("l", Move::ColumnStart)), ("l".into(), "b".into()), "the column passes over the short row");
    assert_eq!((go("c", Move::ColumnEnd), go("a", Move::ColumnEnd)), ("j".into(), "k".into()));
    assert_eq!(g.go("zz", Move::Next).as_deref(), Some("a"), "a key that is gone starts at the first");
    assert_eq!(Grid::default().go("a", Move::Next), None);
}
