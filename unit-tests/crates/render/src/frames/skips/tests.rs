use super::*;

#[test]
fn the_counts_of_a_kind_are_added_and_the_first_kept() {
    let one = |kind, count, first: &str| Skipped { kind, count, first: first.to_owned() };
    let mut all = vec![one(SkipKind::TextAsOutlines, 2, "first")];
    merge_skipped(&mut all, vec![one(SkipKind::TextAsOutlines, 3, "second"), one(SkipKind::Guide, 1, "g"), one(SkipKind::Guide, usize::MAX, "h")]);
    assert_eq!(all, vec![one(SkipKind::TextAsOutlines, 5, "first"), one(SkipKind::Guide, usize::MAX, "g")]);
}
