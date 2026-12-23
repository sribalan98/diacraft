use serde_json::json;

use super::*;

fn doc() -> Arc<Document> {
    Arc::new(Document::new_blank())
}

fn label() -> Arc<str> {
    Arc::from("edit")
}

#[test]
fn the_redo_steps_let_go_of_hold_no_bytes_and_hand_over_their_documents() {
    let mut h = History::default();
    let current = doc();
    h.record(label(), doc(), 10);
    h.undo(Arc::clone(&current), 7).unwrap();
    let gone = h.drop_redo();
    assert!(matches!(gone.as_slice(), [held] if Arc::ptr_eq(held, &current)));
    assert_eq!((h.redo_len(), h.redo_bytes(), h.undo_len()), (0, 0, 0));
}

#[test]
fn the_redo_steps_a_session_lets_go_of_are_no_longer_held() {
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0})).unwrap();
    s.execute("shape.set_text", &json!({"id": 1, "text": "a".repeat(50_000)})).unwrap();
    s.execute("edit.undo", &json!({})).unwrap();
    let with_redo = s.model_held_exact().unwrap();
    s.drop_redo_steps();
    assert_eq!(s.history().map(|h| (h.redo_len(), h.redo_bytes())), Some((0, 0)));
    let (held, exact) = (s.model_held().unwrap(), s.model_held_exact().unwrap());
    assert!(exact + 40_000 < with_redo, "no document holds what the step held: {exact} against {with_redo}");
    assert!(held >= exact, "the count is never under what is held: {held} against {exact}");
    assert_eq!(s.model_held_drifted(), Some(true), "a cache may hold parts of the step, so the count says it may be over");
    assert_eq!(s.published_held(), held, "the process is told");
}

#[test]
fn a_step_is_charged_what_it_holds_and_the_oldest_go_past_the_budget() {
    let mut h = History::with_limits(1_000, 100);
    for _ in 0..3 {
        h.record(label(), doc(), 30);
    }
    assert_eq!((h.undo_len(), h.undo_bytes(), h.undo_was_cut()), (3, 90, false), "90 of 100 held");
    h.record(label(), doc(), 30);
    // 120 would be held: the oldest step goes, and the others are what is held.
    assert_eq!((h.undo_len(), h.undo_bytes(), h.undo_was_cut()), (3, 90, true));
    h.record(label(), doc(), 75);
    // 165: the two oldest go, 105 is still past the budget, and a third goes too, leaving the newest alone at 75.
    assert_eq!((h.undo_len(), h.undo_bytes()), (1, 75));
}

#[test]
fn the_steps_a_limit_of_steps_lets_go_of_are_given_to_the_session_oldest_first_and_their_bytes_are_no_longer_held() {
    // The cut by the number of steps (not by bytes): the oldest steps go, their documents are handed over once, the bytes they held are let go of, and no words say it
    // was for memory.
    let mut h = History::with_limits(History::MIN_STEPS, 1_000_000);
    let docs: Vec<Arc<Document>> = (0..12).map(|_| doc()).collect();
    for (i, d) in docs.iter().enumerate() {
        h.record(label(), Arc::clone(d), 10 * (i as u64 + 1));
    }
    // Twelve steps of 10, 20, ... 120 bytes under a limit of eight: the eight newest are held, 50 + 60 + ... + 120 = 680 bytes.
    assert_eq!((h.undo_len(), h.undo_bytes()), (History::MIN_STEPS, 680));
    assert!(!h.undo_was_cut(), "a cut by the number of steps is no cut for bytes");
    let cut = h.take_cut();
    assert_eq!(cut.len(), 4);
    assert!(cut.iter().zip(&docs).all(|(gone, first)| Arc::ptr_eq(gone, first)), "the oldest first");
    assert!(h.take_cut().is_empty(), "handed over once");
    // One more step past the limit lets the oldest of the eight go, and its bytes with it.
    h.record(label(), doc(), 5);
    assert_eq!((h.undo_len(), h.undo_bytes()), (History::MIN_STEPS, 680 - 50 + 5));
    let cut = h.take_cut();
    assert_eq!(cut.len(), 1);
    assert!(Arc::ptr_eq(&cut[0], &docs[4]));
    // The redo steps are held to the same limit and given the same way: undo them all, then record more than the limit and undo again.
    let mut h = History::with_limits(History::MIN_STEPS, 1_000_000);
    for _ in 0..History::MIN_STEPS {
        h.record(label(), doc(), 10);
    }
    for _ in 0..History::MIN_STEPS {
        h.undo(doc(), 7).unwrap();
    }
    assert_eq!((h.undo_len(), h.redo_len(), h.redo_bytes()), (0, History::MIN_STEPS, 7 * History::MIN_STEPS as u64));
    assert!(h.take_cut().is_empty(), "nothing is past the limit");
}

#[test]
fn the_refusal_says_the_budget_in_whole_mebibytes_from_one_up_and_in_bytes_below() {
    assert_eq!(size_words(0), "0 bytes");
    assert_eq!(size_words(1_048_575), "1048575 bytes");
    assert_eq!(size_words(1_048_576), "1 MiB");
    assert_eq!(size_words(History::DEFAULT_BYTES), "192 MiB");
    let mut h = History::default();
    h.record(label(), doc(), History::DEFAULT_BYTES);
    h.record(label(), doc(), History::DEFAULT_BYTES);
    assert!(h.undo_refusal().contains("within 192 MiB,"), "{}", h.undo_refusal());
}

#[test]
fn the_newest_step_is_kept_whatever_it_holds() {
    let mut h = History::with_limits(1_000, 10);
    h.record(label(), doc(), 500);
    assert_eq!((h.undo_len(), h.undo_bytes(), h.undo_was_cut()), (1, 500, false), "one step is all there is to keep");
    h.record(label(), doc(), 500);
    assert_eq!((h.undo_len(), h.undo_bytes(), h.undo_was_cut()), (1, 500, true), "the older one went");
}

#[test]
fn a_limit_of_steps_lets_go_of_the_bytes_too_and_says_nothing_of_it() {
    let mut h = History::with_limits(8, u64::MAX);
    for _ in 0..20 {
        h.record(label(), doc(), 10);
    }
    assert_eq!((h.undo_len(), h.undo_bytes(), h.undo_was_cut()), (8, 80, false), "dropped for their number, not for their bytes");
    assert_eq!(h.undo_refusal(), "nothing to undo");
}

#[test]
fn an_undo_past_the_steps_let_go_for_bytes_is_refused_in_words() {
    let mut h = History::with_limits(1_000, 50);
    for _ in 0..4 {
        h.record(label(), doc(), 30);
    }
    assert_eq!(h.undo_len(), 1);
    assert!(h.undo(doc(), 30).is_some());
    assert_eq!(h.undo_len(), 0);
    assert!(h.undo(doc(), 30).is_none());
    let words = h.undo_refusal();
    assert!(
        words.contains("older steps were let go") && words.contains("within 50 bytes") && words.contains("nothing before them can be undone"),
        "{words}"
    );
    let mut fresh = History::default();
    assert_eq!((fresh.undo_refusal().as_str(), fresh.redo_refusal().as_str()), ("nothing to undo", "nothing to redo"));
    assert!(fresh.undo(doc(), 0).is_none());
}

#[test]
fn the_bytes_go_with_a_step_from_one_direction_to_the_other() {
    let mut h = History::default();
    h.record(label(), doc(), 40);
    h.record(label(), doc(), 60);
    assert_eq!((h.undo_bytes(), h.redo_bytes()), (100, 0));
    // The step that takes the place of the one taken is charged what the version left holds beside the one gone back to.
    h.undo(doc(), 25).unwrap();
    assert_eq!((h.undo_len(), h.undo_bytes(), h.redo_len(), h.redo_bytes()), (1, 40, 1, 25));
    h.redo(doc(), 70).unwrap();
    assert_eq!((h.undo_len(), h.undo_bytes(), h.redo_len(), h.redo_bytes()), (2, 110, 0, 0));
    // A new edit ends the redo steps, and what they held.
    h.undo(doc(), 25).unwrap();
    h.record(label(), doc(), 5);
    assert_eq!((h.redo_len(), h.redo_bytes(), h.redo_was_cut()), (0, 0, false));
}

#[test]
fn the_redo_steps_are_held_to_the_budget_too_and_say_so() {
    let mut h = History::with_limits(1_000, 50);
    for _ in 0..6 {
        h.record(label(), doc(), 10);
    }
    // Six steps of 10 are 60, past 50: the oldest went, and five are left to take back.
    for _ in 0..5 {
        h.undo(doc(), 30).unwrap();
    }
    // Five redo steps of 30 are 150, past 50: the farthest go, and redo past the ones left is refused in words.
    assert_eq!((h.redo_len(), h.redo_bytes(), h.redo_was_cut()), (1, 30, true));
    h.redo(doc(), 10).unwrap();
    assert!(h.redo(doc(), 10).is_none());
    assert!(h.redo_refusal().contains("farther steps were let go"), "{}", h.redo_refusal());
}

#[test]
fn what_was_selected_goes_with_its_step_from_one_direction_to_the_other_and_is_charged() {
    let selected = |ids: &[u32]| Some(Selected { page: 3, ids: Arc::from(ids) });
    let kept = |h: &History| h.next_undo_selected().map(|s| (s.page, s.ids.to_vec()));
    let mut h = History::default();
    h.record(label(), doc(), 40);
    h.record_selected(label(), doc(), 10, selected(&[7, 2]));
    // Two `ID`s are eight bytes beside the ten of the step.
    assert_eq!((h.undo_bytes(), kept(&h)), (58, Some((3, vec![7, 2]))));
    h.undo(doc(), 25).unwrap();
    assert_eq!((h.undo_bytes(), h.redo_bytes(), kept(&h)), (40, 33, None), "the step before it keeps none");
    h.redo(doc(), 10).unwrap();
    assert_eq!((h.undo_bytes(), h.redo_bytes(), kept(&h)), (58, 0, Some((3, vec![7, 2]))));
}

#[test]
fn new_limits_apply_to_the_steps_held() {
    let mut h = History::default();
    for _ in 0..10 {
        h.record(label(), doc(), 10);
    }
    h.set_limits(1_000, 35);
    assert_eq!((h.undo_len(), h.undo_bytes(), h.undo_was_cut(), h.byte_limit()), (3, 30, true, 35));
    h.set_limits(8, 1_000);
    assert_eq!((h.undo_len(), h.limit()), (3, 8));
}
