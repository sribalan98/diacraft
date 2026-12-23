//! The names of the custom properties a program writes into a file of its own accord, which are no properties of the drawing.

use diacraft_doc::{PROGRAM_PROPERTIES, is_program_property};

#[test]
fn a_name_a_program_writes_is_known_in_any_case_and_with_blanks_round_it() {
    for name in PROGRAM_PROPERTIES {
        for written in [name.to_owned(), name.to_uppercase(), format!(" {} ", name.to_lowercase())] {
            assert!(is_program_property(&written), "{written:?}");
        }
    }
    for name in ["Project", "IsMetric2", "Build Number Edited", ""] {
        assert!(!is_program_property(name), "{name:?}");
    }
}
