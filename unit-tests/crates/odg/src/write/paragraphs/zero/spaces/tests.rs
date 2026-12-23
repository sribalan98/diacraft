use super::super::*;
use crate::write::paragraphs::zero::tests::*;

/// `page 3 of 9` to `page 12 of 9`, the page number a field of the model before and after (a refresh). The page count lies in the suffix and is
/// kept; the page number's characters changed, and it lands on the model's field with the new characters. Without the model's field (or with a field of a kind
/// the model holds as text) it is R10 item 4's plain text and note.
#[test]
fn a_field_a_refresh_changed_lands_on_the_models_field_with_its_new_characters() {
    let old = [(0usize, "page 3 of 9")];
    let new = [(0usize, "page 12 of 9")];
    let mut anchors: HashMap<usize, Vec<Zero>> = HashMap::new();
    anchors.insert(0, vec![zero(5, 1, Some("page-number"), 0), zero(10, 1, Some("page-count"), 1)]);
    let both = [FieldAt { at: 5, len: 2, bytes: (5, 7) }, FieldAt { at: 11, len: 1, bytes: (11, 12) }];
    let fields: [&[FieldAt]; 1] = [&both];
    let block = Block { old: &old, new: &new, new_fields: &fields, before: None, after: None };
    let (mut landed, mut plain) = (Vec::new(), Vec::new());
    land(&block, &anchors, &mut 0, &mut landed, &mut plain).unwrap();
    assert!(plain.is_empty(), "{plain:?}");
    let got: Vec<(usize, usize, Option<&str>)> = landed.iter().map(|l| (l.zero.at, l.zero.len, l.zero.shown.as_deref())).collect();
    assert_eq!(got, [(5, 2, Some("12")), (11, 1, None)]);
    // The model has the page count only: the changed field has no field to be, and is the new characters with a note.
    let count_only = [FieldAt { at: 11, len: 1, bytes: (11, 12) }];
    let fields: [&[FieldAt]; 1] = [&count_only];
    let block = Block { old: &old, new: &new, new_fields: &fields, before: None, after: None };
    let (mut landed, mut plain) = (Vec::new(), Vec::new());
    land(&block, &anchors, &mut 0, &mut landed, &mut plain).unwrap();
    assert_eq!(plain, ["page-number"]);
    assert_eq!(landed.len(), 1);
    // A field the model holds as text (an author's name) whose characters changed pairs with nothing, and nor does any other changed field of the block.
    let mut anchors: HashMap<usize, Vec<Zero>> = HashMap::new();
    anchors.insert(0, vec![zero(5, 1, Some("author-name"), 0), zero(10, 1, Some("page-count"), 1)]);
    let fields: [&[FieldAt]; 1] = [&both];
    let block = Block { old: &old, new: &new, new_fields: &fields, before: None, after: None };
    let (mut landed, mut plain) = (Vec::new(), Vec::new());
    land(&block, &anchors, &mut 0, &mut landed, &mut plain).unwrap();
    assert_eq!(plain, ["author-name"]);
    // Characters a field cannot hold as plain text (two spaces in a row) are written as R10 item 4 says.
    let spaced = [(0usize, "page 1  2 of 9")];
    let wide = [FieldAt { at: 5, len: 4, bytes: (5, 9) }, FieldAt { at: 13, len: 1, bytes: (13, 14) }];
    let fields: [&[FieldAt]; 1] = [&wide];
    let mut anchors: HashMap<usize, Vec<Zero>> = HashMap::new();
    anchors.insert(0, vec![zero(5, 1, Some("page-number"), 0), zero(10, 1, Some("page-count"), 1)]);
    let block = Block { old: &old, new: &spaced, new_fields: &fields, before: None, after: None };
    let (mut landed, mut plain) = (Vec::new(), Vec::new());
    land(&block, &anchors, &mut 0, &mut landed, &mut plain).unwrap();
    assert_eq!(plain, ["page-number"]);
}
