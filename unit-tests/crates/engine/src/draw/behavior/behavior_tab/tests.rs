use super::*;

/// The kinds a box can fit, a connector, a two-dimensional shape and a group, in that order.
struct Kinds;

impl Kinds {
    const ALL: [Kind; 3] = [Kind::Connector, Kind::Box, Kind::Group];
}

/// Every choice of a list is found by its word, in any case, and read back from its code; a number no choice has reads as the first.
#[test]
fn the_words_and_codes_of_each_list_read_back() {
    for choice in Resize::ALL {
        assert_eq!(Resize::from_word(choice.word()), Some(*choice));
        assert_eq!(Resize::from_number(f64::from(choice.code())), *choice);
    }
    for choice in Select::ALL {
        assert_eq!(Select::from_word(&choice.word().to_uppercase()), Some(*choice));
        assert_eq!(Select::from_number(f64::from(choice.code())), *choice);
    }
    for choice in Content::ALL {
        assert_eq!(Content::from_word(&format!(" {} ", choice.word())), Some(*choice));
        assert_eq!(Content::from_number(f64::from(choice.code())), *choice);
    }
    assert_eq!(Select::from_word("Group First"), Some(Select::GroupFirst));
    assert_eq!(Select::from_word("front"), None);
    assert_eq!(Select::from_number(f64::NAN), Select::GroupOnly);
    assert_eq!(Content::from_number(9.0), Content::Hide, "a number no choice has reads as the list's first");
    assert_eq!(Resize::from_number(1.4), Resize::Reposition, "a number is rounded");
}

/// A box fits the kinds of shape the specification gives it, and a guide none.
#[test]
fn each_box_fits_the_kinds_it_is_for() {
    for field in Field::ALL {
        assert!(!field.fits(Kind::Guide), "{field:?} fits no guide");
    }
    let group_only = [Field::Select, Field::OwnContent, Field::EditGroupText, Field::SnapToMembers, Field::TakesDrops];
    for field in group_only {
        assert_eq!(Kinds::ALL.map(|kind| field.fits(kind)), [false, false, true], "{field:?} is for a group");
    }
    for field in [Field::InGroup, Field::Splits] {
        assert_eq!(Kinds::ALL.map(|kind| field.fits(kind)), [false, true, true], "{field:?} is for a two-dimensional shape");
    }
    assert_eq!(Kinds::ALL.map(|kind| Field::CanBeSplit.fits(kind)), [true, false, false]);
    for field in [Field::ShowHandles, Field::ShowControlHandles, Field::ShowBox, Field::NonPrinting, Field::JoinsGroups] {
        assert_eq!(Kinds::ALL.map(|kind| field.fits(kind)), [true, true, true], "{field:?} is for every shape but a guide");
    }
}

/// The boxes a change sets are named in the tab's order, and an empty change names none.
#[test]
fn a_change_names_the_boxes_it_sets_in_the_tabs_order() {
    let change = Change { takes_drops: Some(true), show_box: Some(false), select: Some(Select::GroupOnly), ..Change::default() };
    assert_eq!(change.fields().collect::<Vec<_>>(), [Field::ShowBox, Field::Select, Field::TakesDrops]);
    assert!(Change::default().is_empty() && Change::default().fields().next().is_none());
    assert!(!change.is_empty());
}
