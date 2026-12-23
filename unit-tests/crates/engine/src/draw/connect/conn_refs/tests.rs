use super::*;

fn named(index: u32, name: &str, fate: Fate) -> RowEntry {
    RowEntry { index, name: Some(name.into()), fate }
}

#[test]
fn a_name_is_found_in_any_case_the_exact_spelling_first_and_then_the_lower_row() {
    let map = RowMap::new(vec![named(0, "Tally", Fate::Kept(0)), named(1, "TALLY", Fate::Kept(1)), named(2, "other", Fate::Kept(2))]).unwrap();
    assert_eq!(map.entry_named("TALLY").map(|e| e.index), Some(1));
    assert_eq!(map.entry_named("Tally").map(|e| e.index), Some(0));
    assert_eq!(map.entry_named("tally").map(|e| e.index), Some(0), "no exact spelling: the lower row");
    assert_eq!(map.entry_named("OTHER").map(|e| e.index), Some(2));
    assert_eq!(map.entry_named("nothing").map(|e| e.index), None);
    assert_eq!(map.entry_named("").map(|e| e.index), None);
}

#[test]
fn the_exact_spelling_and_the_lowest_row_win_among_rows_that_share_a_name() {
    let map = RowMap::new(vec![
        named(0, "tally", Fate::Kept(0)),
        named(1, "Tally", Fate::Kept(1)),
        named(2, "Tally", Fate::Kept(2)),
        named(3, "TALLY", Fate::Kept(3)),
        named(4, "TALLY", Fate::Kept(4)),
    ])
    .unwrap();
    let at = |name: &str| map.entry_named(name).map(|e| e.index);
    assert_eq!(at("Tally"), Some(1), "the lowest row of the exact spelling");
    assert_eq!(at("TALLY"), Some(3));
    assert_eq!(at("tally"), Some(0));
    assert_eq!(at("tAlLy"), Some(0), "no exact spelling: the lowest row of any case");
    assert_eq!(at("tall"), None);
    assert_eq!(at("tallyx"), None);
}

#[test]
fn a_reference_to_a_name_that_65536_rows_share_looks_at_one_row_or_two_in_any_letter_case() {
    let rows: Vec<RowEntry> = (0..65_536).map(|i| named(i, "Tally", Fate::Kept(i))).collect();
    let map = RowMap::new(rows).unwrap();
    let spellings = ["TALLY", "tally", "tAlLy", "Tally", "TaLLY", "nothing", "Tall"];
    crate::tally::draw::reset();
    for _ in 0..200 {
        for spelling in spellings {
            let found = map.entry_named(spelling).map(|e| e.index);
            assert_eq!(found, if spelling.eq_ignore_ascii_case("tally") { Some(0) } else { None }, "{spelling}");
        }
    }
    let looks = crate::tally::draw::named_looks();
    assert!(looks <= 2 * 200 * spellings.len(), "{looks} rows looked at for {} references", 200 * spellings.len());
}

#[test]
fn a_reference_is_left_renumbered_or_gone_by_what_became_of_its_row() {
    let map = RowMap::new(vec![
        RowEntry { index: 0, name: None, fate: Fate::Kept(0) },
        RowEntry { index: 1, name: None, fate: Fate::removed_to(0) },
        RowEntry { index: 2, name: None, fate: Fate::Kept(1) },
        RowEntry { index: 3, name: None, fate: Fate::Removed(None) },
        named(4, "Row_5", Fate::Kept(2)),
    ])
    .unwrap();
    let to = |row: RowName, end: Option<(u32, Which)>| match map.formula_row(&row, end) {
        Mapped::Leave => "leave".to_owned(),
        Mapped::To(r) => format!("{r:?}"),
        Mapped::Gone => "gone".to_owned(),
    };
    assert_eq!(to(RowName::Number(1), None), "leave");
    assert_eq!(to(RowName::Number(2), None), "Number(1)");
    assert_eq!(to(RowName::Number(3), None), "Number(2)");
    assert_eq!(to(RowName::Number(4), None), "gone");
    assert_eq!(to(RowName::Number(5), None), "Number(3)", "a row by its place is renumbered whether or not it has a name");
    assert_eq!(to(RowName::Name("ROW_5".into()), None), "leave", "a name goes with its row");
    assert_eq!(to(RowName::Number(99), None), "leave", "a row the map does not list is none of its concern");
    assert_eq!(to(RowName::Number(0), None), "leave");
    // The bare reference is row 1.
    assert_eq!(to(RowName::Default, None), "leave");
}

#[test]
fn an_end_that_chose_a_row_takes_it_only_for_a_row_that_goes() {
    let mut map =
        RowMap::new(vec![RowEntry { index: 0, name: None, fate: Fate::removed_to(5) }, RowEntry { index: 1, name: None, fate: Fate::Kept(0) }])
            .unwrap();
    map.glue_end(9, Which::End, 3);
    assert!(matches!(map.part_row(0, Some((9, Which::End))), Moved::To(3)));
    assert!(matches!(map.part_row(0, Some((9, Which::Begin))), Moved::To(5)), "the other end of the connector takes the successor");
    assert!(matches!(map.part_row(0, Some((8, Which::End))), Moved::To(5)), "and so does another connector");
    assert!(matches!(map.part_row(1, Some((9, Which::End))), Moved::To(0)), "a row that stays has no choice to make");
}

#[test]
fn the_marker_keeps_a_moved_rows_term_and_never_maps_a_removed_one() {
    let map = RowMap::new(vec![RowEntry { index: 4, name: None, fate: Fate::removed_to(0) }, RowEntry { index: 5, name: None, fate: Fate::Kept(4) }])
        .unwrap();
    assert_eq!(map.marker_row(&RowName::Number(5)), None);
    assert_eq!(map.marker_row(&RowName::Number(6)), Some(RowName::Number(5)));
    assert_eq!(map.marker_row(&RowName::Number(7)), None, "a row the map does not list has no term to keep");
    assert_eq!(map.canonical(&RowName::Number(6)), Some(Found { spelling: RowName::Number(6), identity: 5 }));
    assert_eq!(map.canonical(&RowName::Number(7)), None);
}
