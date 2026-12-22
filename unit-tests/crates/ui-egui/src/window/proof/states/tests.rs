use serde_json::json;

use super::*;

/// The words for each state: a ready language says where its dictionary comes from.
#[test]
fn an_entry_with_a_state_says_it_and_one_without_says_nothing() {
    for (entry, words) in [
        (json!({"proofing": "ready", "source": "built-in"}), Some("Proofing ready: built in")),
        (json!({"proofing": "ready", "source": "system"}), Some("Proofing ready: from the system")),
        (json!({"proofing": "ready", "source": "added"}), Some("Proofing ready: added by you")),
        (json!({"proofing": "ready"}), Some("Proofing ready")),
        (json!({"proofing": "loading"}), Some("Proofing is loading")),
        (json!({"proofing": "missing"}), Some("Proofing not installed")),
        (json!({"proofing": "unreadable"}), Some("Proofing dictionary cannot be read")),
        (json!({"proofing": "nonsense"}), None),
        (json!({"proofing": 1}), None),
        (json!({"tag": "en-US"}), None),
        (json!(null), None),
    ] {
        assert_eq!(state_words(&entry), words, "{entry}");
    }
    assert!(is_missing(&json!({"proofing": "missing"})));
    assert!(!is_missing(&json!({"proofing": "ready"})));
    assert!(!is_missing(&json!({})));
}
