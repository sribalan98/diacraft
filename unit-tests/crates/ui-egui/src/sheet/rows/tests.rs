use diacraft_engine::doc::RowKey;

use super::*;

pub(super) fn section(name: &str, rows: bool) -> SectionFact {
    SectionFact {
        name: name.to_owned(),
        label: name.to_owned(),
        rows,
        geometry: name.starts_with("Geometry"),
        can_add_rows: rows,
        can_delete: true,
        rows_words: String::new(),
        section_words: String::new(),
        alone: None,
    }
}

#[test]
fn nothing_selected_greys_every_control_but_insert_section() {
    let none = Facts::default();
    assert_eq!(none.verdict(Op::InsertSection), Ok(()));
    for op in [Op::InsertRow, Op::DeleteRow, Op::DeleteSection, Op::EditFormula, Op::Add(Add::Action)] {
        assert!(none.verdict(op).is_err(), "{op:?}");
    }
    assert_eq!(none.verdict(Op::Add(Add::Data)), Ok(()), "Shape Data and Link need no selection");
    assert_eq!(none.verdict(Op::Add(Add::Link)), Ok(()));
}

#[test]
fn shape_action_needs_the_actions_section_selected() {
    let outside = Facts { section: Some(section("Scratch", true)), row: None, cell: false };
    assert!(outside.verdict(Op::Add(Add::Action)).unwrap_err().contains("Actions"));
    let inside = Facts { section: Some(section("Actions", true)), row: None, cell: false };
    assert_eq!(inside.verdict(Op::Add(Add::Action)), Ok(()));
}

#[test]
fn a_row_is_a_name_or_the_number_a_reference_gives_it_and_the_two_ways_agree() {
    assert_eq!(row_ref(false, &RowKey::Ix(1)), json!(2), "outside Geometry the number is the IX plus one");
    assert_eq!(row_ref(true, &RowKey::Ix(1)), json!(1), "in Geometry it is the IX");
    assert_eq!(row_ref(false, &RowKey::name("Cost")), json!("Cost"));
    assert_eq!(row_ref(false, &RowKey::Ix(u32::MAX)), Value::Null, "a number that does not fit is none");
    for geometry in [false, true] {
        for ix in [0_u32, 1, 7, 4_000_000] {
            let key = RowKey::Ix(ix);
            if let Some(back) = row_key_of(&row_ref(geometry, &key), geometry) {
                assert_eq!(back, key, "{geometry} {ix}");
            }
        }
    }
    assert_eq!(row_key_of(&json!("Row_3"), false), Some(RowKey::name("Row_3")));
    assert_eq!(row_key_of(&json!(-1), false), None);
    assert_eq!(row_key_of(&json!(4_294_967_296_u64), false), None);
    assert_eq!(row_key_of(&Value::Null, false), None);
}

#[test]
fn the_row_an_answer_made_is_selected_by_its_row_or_the_first_row_of_its_section() {
    let row = json!({"section": "Scratch", "row": 3});
    assert_eq!(new_row_of(&row), Some(Sel::Row { section: "Scratch".to_owned(), row: RowKey::Ix(2) }));
    let geometry = json!({"section": "Geometry2", "row": 2});
    assert_eq!(new_row_of(&geometry), Some(Sel::Row { section: "Geometry2".to_owned(), row: RowKey::Ix(2) }));
    let section = json!({"section": "Prop", "rows": ["Row_1"]});
    assert_eq!(new_row_of(&section), Some(Sel::Row { section: "Prop".to_owned(), row: RowKey::name("Row_1") }));
    assert_eq!(new_row_of(&json!({"section": "Text Transform", "rows": []})), None, "a group of cells has no row");
}

#[test]
fn the_footer_says_what_a_renumbering_did() {
    assert_eq!(renumber_words(&json!({})), "");
    let moved = json!({"renumbered": {"rows": 2, "formulas": 3, "copied": {"rows": 0}}});
    assert_eq!(renumber_words(&moved), " 2 rows after it were numbered again, and 3 formulas follow the rows that moved.");
    let rows_only = json!({"renumbered": {"rows": 1, "formulas": 0}});
    assert_eq!(renumber_words(&rows_only), " 1 row after it was numbered again.");
    let one = json!({"renumbered": {"rows": 1, "formulas": 1}});
    assert_eq!(renumber_words(&one), " 1 row after it was numbered again, and 1 formula follows the rows that moved.");
    let copied = json!({"renumbered": {"rows": 0, "copied": {"rows": 4}}, "note": "rows past the 10th are ignored"});
    assert_eq!(renumber_words(&copied), " The sheet took its own copy of the 4 rows it inherits first. rows past the 10th are ignored");
}
