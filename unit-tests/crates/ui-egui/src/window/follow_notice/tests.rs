use serde_json::json;

use super::*;

#[test]
fn an_answer_with_no_notes_says_nothing() {
    for answer in [json!({}), json!({"follow_notes": []}), json!({"follow_notes": [""]}), json!({"follow_notes": "text"}), json!([1]), json!(null)] {
        assert_eq!(words(&answer), None, "{answer}");
    }
}

#[test]
fn the_notes_are_joined_and_what_is_not_written_is_counted() {
    assert_eq!(words(&json!({"follow_notes": ["One."]})).as_deref(), Some("One."));
    assert_eq!(words(&json!({"follow_notes": ["One.", "Two.", "Three.", "Four."]})).as_deref(), Some("One. Two. Three. Four."));
    assert_eq!(words(&json!({"follow_notes": ["1.", "2.", "3.", "4.", "5.", "6."]})).as_deref(), Some("1. 2. 3. 4. (and 2 more)"));
    // The engine's own count of those past its cap is added.
    assert_eq!(
        words(&json!({"follow_notes": ["1.", "2.", "3.", "4.", "5."], "follow_notes_unlisted": 10})).as_deref(),
        Some("1. 2. 3. 4. (and 11 more)")
    );
    // What is no text is passed over.
    assert_eq!(words(&json!({"follow_notes": [1, null, "Two."]})).as_deref(), Some("Two."));
}

#[test]
fn a_long_note_is_cut_and_the_count_stays() {
    let long = "x".repeat(512);
    let said = words(&json!({"follow_notes": [long, "Two."]})).unwrap();
    assert!(said.ends_with("\u{2026} (and 1 more)"), "{said}");
    assert!(said.chars().count() <= MAX_CHARS + " (and 1 more)".len(), "{}", said.chars().count());
    // A later one that does not fit whole is counted, not cut.
    let said = words(&json!({"follow_notes": ["a".repeat(200), "b".repeat(200)]})).unwrap();
    assert!(said.starts_with(&"a".repeat(200)) && !said.contains('b') && said.ends_with("(and 1 more)"), "{said}");
}
