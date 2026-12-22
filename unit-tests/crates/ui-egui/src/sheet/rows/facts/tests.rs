use diacraft_engine::doc::RowKey;

use super::super::tests::section;
use super::*;

#[test]
fn a_group_of_cells_has_no_rows_and_a_row_is_needed_to_delete_one() {
    let group = Facts { section: Some(section("Protection", false)), row: None, cell: true };
    assert!(group.verdict(Op::InsertRow).unwrap_err().contains("group of cells"));
    assert!(group.verdict(Op::DeleteRow).unwrap_err().contains("select a row"));
    let header = Facts { section: Some(section("Scratch", true)), row: None, cell: false };
    assert_eq!(header.verdict(Op::InsertRow), Ok(()), "a header: the row goes at the end");
    assert!(header.verdict(Op::DeleteRow).unwrap_err().contains("select a row first"));
    let row = Facts { section: Some(section("Scratch", true)), row: Some(RowKey::Ix(1)), cell: false };
    assert_eq!((row.verdict(Op::InsertRow), row.verdict(Op::DeleteRow)), (Ok(()), Ok(())));
    assert!(row.verdict(Op::EditFormula).is_err(), "a row is no cell");
}

#[test]
fn a_section_that_cannot_take_rows_or_go_says_why_in_the_engines_words() {
    let mut text = section("Character", true);
    text.can_add_rows = false;
    text.rows_words = "Character rows are made by the text".to_owned();
    text.can_delete = false;
    text.section_words = "Character cannot be inserted or deleted here".to_owned();
    let facts = Facts { section: Some(text), row: Some(RowKey::Ix(0)), cell: true };
    assert_eq!(facts.verdict(Op::InsertRow), Err("Character rows are made by the text".to_owned()));
    assert_eq!(facts.verdict(Op::DeleteRow), Err("Character rows are made by the text".to_owned()));
    assert_eq!(facts.verdict(Op::DeleteSection), Err("Character cannot be inserted or deleted here".to_owned()));
}

#[test]
fn a_geometry_section_that_holds_an_ellipse_alone_takes_no_row_but_can_lose_it() {
    let mut ellipse = section("Geometry2", true);
    ellipse.alone = Some("Ellipse".to_owned());
    let facts = Facts { section: Some(ellipse), row: Some(RowKey::Ix(1)), cell: false };
    let words = facts.verdict(Op::InsertRow).unwrap_err();
    assert!(words.contains("Ellipse") && words.contains("alone"), "{words}");
    assert_eq!(facts.verdict(Op::DeleteRow), Ok(()));
}
