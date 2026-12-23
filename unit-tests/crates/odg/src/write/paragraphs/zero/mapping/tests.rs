use super::*;

/// `alpha beta gamma` (16) to `alpha gamma` (11); p is 6 and s is 5; an offset in the removed `beta ` goes to p.
#[test]
fn the_prefix_and_the_suffix_and_an_offset_in_the_removed_text() {
    let m = Mapping::of(&["alpha beta gamma"], &["alpha gamma"]);
    assert_eq!(m, Mapping { p: 6, s: 5, old_len: 16, new_len: 11 });
    assert_eq!(m.map(10), 6, "inside the removed text");
    assert_eq!(m.map(0), 0);
    assert_eq!(m.map(6), 6, "x up to p stays");
    assert_eq!(m.map(11), 6, "the start of the suffix is the end of the removed text, mapped to p");
    assert_eq!(m.map(16), 11, "the end moves by the change of length");
}

/// `one two four` (12) to `one four` (8): both ends of a range inside the removed text map to 4, and keep their order.
#[test]
fn a_range_that_collapses_maps_both_ends_to_one_place() {
    let m = Mapping::of(&["one two four"], &["one four"]);
    assert_eq!(m, Mapping { p: 4, s: 4, old_len: 12, new_len: 8 });
    assert_eq!((m.map(4), m.map(7)), (4, 4));
}

/// The prefix first. `one two three` to `one three` is p = 5 (`one t`) and s = 4 (`hree`), and 7 maps to 5; the suffix first would give s = 6 and 3.
#[test]
fn the_prefix_is_taken_first() {
    let m = Mapping::of(&["one two three"], &["one three"]);
    assert_eq!(m, Mapping { p: 5, s: 4, old_len: 13, new_len: 9 });
    assert_eq!(m.map(7), 5);
    assert_ne!(m.map(7), 3, "taking the suffix first (s = 6) puts it at 3");
}

#[test]
fn a_suffix_can_reach_across_the_line_feed_between_paragraphs() {
    // `x\nab` to `y\nab`: the suffix is `\nab`, the line feed with it.
    assert_eq!(Mapping::of(&["x", "ab"], &["y", "ab"]), Mapping { p: 0, s: 3, old_len: 4, new_len: 4 });
    assert_eq!(Mapping::of(&["ab", "x"], &["ab", "y"]), Mapping { p: 3, s: 0, old_len: 4, new_len: 4 });
    assert_eq!(Mapping::of(&["a", "b", "c"], &["a", "b", "c", "d"]), Mapping { p: 5, s: 0, old_len: 5, new_len: 7 });
    assert_eq!(Mapping::of(&["b", "c"], &["a", "b", "c"]), Mapping { p: 0, s: 3, old_len: 3, new_len: 5 });
}

#[test]
fn the_suffix_never_overlaps_the_prefix_and_blocks_of_several_paragraphs_are_joined_by_a_line_feed() {
    // `aa` to `aaa`: the prefix takes the two, the suffix has nothing left to match.
    assert_eq!(Mapping::of(&["aa"], &["aaa"]), Mapping { p: 2, s: 0, old_len: 2, new_len: 3 });
    assert_eq!(Mapping::of(&["aaa"], &["aa"]), Mapping { p: 2, s: 0, old_len: 3, new_len: 2 });
    // Two paragraphs, `ab\ncd`, to one, `abcd`: the line feed is what differs.
    let m = Mapping::of(&["ab", "cd"], &["abcd"]);
    assert_eq!(m, Mapping { p: 2, s: 2, old_len: 5, new_len: 4 });
    // Nothing on either side.
    assert_eq!(Mapping::of(&[], &[]), Mapping { p: 0, s: 0, old_len: 0, new_len: 0 });
    assert_eq!(Mapping::of(&["x"], &[]), Mapping { p: 0, s: 0, old_len: 1, new_len: 0 });
    assert_eq!(Mapping::of(&["x"], &[]).map(1), 0);
    // Characters of more than one byte count once.
    assert_eq!(Mapping::of(&["ée"], &["éée"]), Mapping { p: 1, s: 1, old_len: 2, new_len: 3 });
}

#[test]
fn a_field_is_kept_when_its_characters_lie_wholly_in_the_prefix_or_the_suffix() {
    // `by Ann today` to `by Bob today`: p = 3, s = 6 (` today`), the field `Ann` is at 3 to 6.
    let m = Mapping::of(&["by Ann today"], &["by Bob today"]);
    assert_eq!((m.p, m.s), (3, 6));
    assert_eq!(m.kept(3, 3), None, "the characters changed");
    // `today` made bold, nothing else changed: the whole text is the prefix.
    let same = Mapping::of(&["by Ann today"], &["by Ann today"]);
    assert_eq!(same.kept(3, 3), Some(3));
    // A field after an insertion moves with the suffix; one before it stays.
    let m = Mapping::of(&["Ann x"], &["Ann new x"]);
    assert_eq!(m.kept(0, 3), Some(0));
    let m = Mapping::of(&["x Ann"], &["new x Ann"]);
    assert_eq!(m.kept(2, 3), Some(6));
    // At the one offset where the prefix and the suffix meet, a mark stays (R10 item 3: x up to p) and a field in the suffix moves.
    let m = Mapping::of(&["by Ann today"], &["by new Ann today"]);
    assert_eq!((m.p, m.s), (3, 9));
    assert_eq!(m.map(3), 3);
    assert_eq!(m.kept(3, 3), Some(7));
}
