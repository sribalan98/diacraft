use super::PathEntry;

#[test]
fn the_path_to_an_entry_is_its_places_from_the_top_level_down() {
    let entry = |parent, at| PathEntry { parent, at };
    // A top shape, the fourth of the list, with two members; the second of them has one member.
    let entries = [entry(PathEntry::NO_PARENT, 3), entry(0, 0), entry(0, 1), entry(2, 5)];
    assert_eq!(PathEntry::path_to(&entries, 0), Some(vec![3]));
    assert_eq!(PathEntry::path_to(&entries, 1), Some(vec![3, 0]));
    assert_eq!(PathEntry::path_to(&entries, 3), Some(vec![3, 1, 5]));
    assert_eq!(PathEntry::path_to(&entries, 4), None, "no such entry");
    assert_eq!(PathEntry::path_to(&entries, PathEntry::NO_PARENT), None);
}

#[test]
fn a_table_that_goes_round_gives_no_path() {
    let entries = [PathEntry { parent: 1, at: 0 }, PathEntry { parent: 0, at: 0 }];
    assert_eq!(PathEntry::path_to(&entries, 0), None);
}
