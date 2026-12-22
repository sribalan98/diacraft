use super::super::tests::{A, B, C, doc_with, master};
use super::Identity;

#[test]
fn identity_counts_the_ids_of_the_masters_of_a_document() {
    let from = doc_with(vec![
        master(1, "One", Some(A), Some(B)),
        master(2, "Two", Some(A), Some(C)),
        master(3, "Three", Some(C), Some(C)),
        master(4, "Four", None, None),
    ]);
    assert_eq!(Identity::within(&from, 0), Identity { unique_is_unique: false, base_is_unique: true });
    assert_eq!(Identity::within(&from, 1), Identity { unique_is_unique: false, base_is_unique: false });
    assert_eq!(Identity::within(&from, 2), Identity { unique_is_unique: true, base_is_unique: false });
    assert_eq!(Identity::within(&from, 3), Identity { unique_is_unique: false, base_is_unique: false }, "no id says nothing");
    assert_eq!(Identity::within(&from, 9), Identity { unique_is_unique: false, base_is_unique: false });
}
