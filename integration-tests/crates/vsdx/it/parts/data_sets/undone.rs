//! A save of a drawing whose first data set was taken back after the save that wrote it.

use super::*;

#[test]
fn a_first_data_set_taken_back_after_a_save_is_not_in_the_next_save() {
    let original = base().build();
    let (before, _) = read_ok(&original);
    let mut doc = before.clone();
    add_costs(&mut doc, key(&["ID"]));
    let first = save_into(&doc, &original);
    assert_eq!(read_ok(&first.bytes).0.data_sets.len(), 1, "the first save writes the data set");
    // An undo gives back the drawing as it was before the import, which holds no data set, and the file on disk is the first save's.
    let second = write_with(&before, Some(&OriginalBytes { bytes: &first.bytes, baseline: Some(&first.document) }), &options(false)).unwrap();
    let (back, _) = read_ok(&second.bytes);
    assert_eq!(back.data_sets.len(), 0, "the file still holds the data set, and the save says {:?}", second.warnings);
}
