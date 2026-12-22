//! The marks of a `Menu` text.

use proptest::prelude::*;

use super::{AccessKey, read};

/// The label, the two flags and the access key of a text.
fn marks(menu: &str) -> (String, bool, bool, Option<(char, usize)>) {
    let m = read(menu);
    (m.label, m.at_bottom, m.separator, m.access.map(|AccessKey { key, at }| (key, at)))
}

#[test]
fn the_marks_are_read_and_not_shown() {
    for (menu, label, at_bottom, separator, access) in [
        ("_&Lock", "Lock", false, true, Some(('L', 0))),
        ("%_Reset", "Reset", true, true, None),
        ("%Properties", "Properties", true, false, None),
        ("Sa&ve as a Copy", "Save as a Copy", false, false, Some(('v', 2))),
        ("Plain", "Plain", false, false, None),
        ("", "", false, false, None),
        ("%", "", true, false, None),
        ("%_", "", true, true, None),
        // Two ampersands show one, and one that stands before no letter is a character like any other.
        ("R&&D", "R&D", false, false, None),
        ("Precision & Units...", "Precision & Units...", false, false, None),
        ("Ends with &", "Ends with &", false, false, None),
        // One access key: a second mark is shown.
        ("&One &Two", "One &Two", false, false, Some(('O', 0))),
        // The marks count only in their places.
        ("_%Odd", "%Odd", false, true, None),
        ("%%Twice", "%Twice", true, false, None),
        ("50% _off", "50% _off", false, false, None),
        ("&&&Three", "&Three", false, false, Some(('T', 1))),
        ("&\u{c9}tat", "\u{c9}tat", false, false, Some(('\u{c9}', 0))),
    ] {
        assert_eq!(marks(menu), (label.to_owned(), at_bottom, separator, access), "{menu:?}");
    }
}

proptest! {
    #![proptest_config(proptest::prelude::ProptestConfig { failure_persistence: Some(Box::new(proptest::test_runner::FileFailurePersistence::WithSource("proptest-regressions"))), ..proptest::prelude::ProptestConfig::default() })]
    /// Any text gives a label that is no longer than it, whose access key is the character at its place.
    #[test]
    fn the_access_key_is_the_character_of_the_label_at_its_place(menu in "[%_&a-c \u{e9}]{0,24}") {
        let m = read(&menu);
        prop_assert!(m.label.chars().count() <= menu.chars().count());
        if let Some(access) = m.access {
            prop_assert_eq!(m.label.chars().nth(access.at), Some(access.key));
        }
    }
}
