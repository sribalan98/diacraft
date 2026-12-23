use super::*;

fn row(index: u32, name: Option<&str>) -> PointRow {
    let name = name.map(std::sync::Arc::<str>::from);
    PointRow { index, name, x: 0.0, y: 0.0, dir_x: 0.0, dir_y: 0.0, kind: 0.0, extended: false, guarded: false, path_section: None }
}

fn term(row: RowName, generation: u8) -> conn_marker::Term {
    conn_marker::Term { row, generation }
}

#[test]
fn a_term_names_the_row_that_spells_it_so_and_a_row_of_another_case_only_when_none_does() {
    // A section keyed by name, `ROW_5` first: R63, whichever row comes first.
    let rows = [row(0, Some("ROW_5")), row(1, Some("Row_5")), row(2, Some("Row_6"))];
    let name = |text: &str| RowName::Name(text.into());
    let marker = Marker::with_terms(vec![
        term(name("Row_5"), 1),
        term(name("row_6"), 2),
        // A number names a named row (by its place) and gives it no generation: the row stays an original. One past the rows names none.
        term(RowName::Number(1), 3),
        term(RowName::Number(9), 3),
    ])
    .unwrap();
    let (named, added) = name_terms(&rows, &marker);
    assert_eq!(named, [Some(1), Some(2), Some(0), None], "Row_5 is the row of that spelling, row_6 the first row of the name in any case");
    assert_eq!(added, HashMap::from([(1, 1), (2, 2)]), "ROW_5 is an original");
    // A name no row spells so is the first row of the name.
    let marker = Marker::with_terms(vec![term(name("rOw_5"), 4)]).unwrap();
    let (named, added) = name_terms(&rows, &marker);
    assert_eq!((named, added), (vec![Some(0)], HashMap::from([(0, 4)])));
    // A name that no row has names none.
    let marker = Marker::with_terms(vec![term(name("Row_7"), 4)]).unwrap();
    assert_eq!(name_terms(&rows, &marker), (vec![None], HashMap::new()));
}

#[test]
fn a_number_names_the_row_of_that_ix_in_a_numbered_section_and_gives_it_its_generation() {
    // `IX` 0, 1 and 5: a number is the `IX` plus one, and a row that is not there is named by no number. A name names no row of a section with none.
    let rows = [row(0, None), row(1, None), row(5, None)];
    let marker = Marker::with_terms(vec![
        term(RowName::Number(6), 2),
        term(RowName::Number(1), 1),
        term(RowName::Number(3), 3),
        term(RowName::Name("Row_1".into()), 3),
    ])
    .unwrap();
    let (named, added) = name_terms(&rows, &marker);
    assert_eq!(named, [Some(5), Some(0), None, None]);
    assert_eq!(added, HashMap::from([(5, 2), (0, 1)]));
}
