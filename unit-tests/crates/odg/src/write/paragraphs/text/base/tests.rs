use super::*;
use crate::write::paragraphs::text::tests::*;

#[test]
fn a_run_of_the_new_text_stands_where_the_head_and_the_tail_the_two_texts_share_put_it() {
    // `ab|cd` against `abX|cYd`: the head is `ab`, the tail `d`; the runs of the old text are `ab` and `cd`.
    let old = paragraph("abcd", &[(0, 2, "r0"), (2, 4, "r1")]);
    let names = vec![Some("T0".to_owned()), Some("T1".to_owned())];
    let new = paragraph("abXcYd", &[(0, 3, "r0"), (3, 6, "r1")]);
    let base = Base::new(&old, &new, &names);
    assert_eq!((base.head, base.tail, base.old_len, base.new_len), (2, 1, 4, 6));
    // In the head: the same place.
    assert_eq!(base.old_place(0), Some(0));
    assert_eq!(base.old_place(1), Some(1));
    // In the middle, which was changed: the first place that was.
    assert_eq!(base.old_place(2), Some(2));
    assert_eq!(base.old_place(3), Some(2));
    assert_eq!(base.old_place(4), Some(2));
    // In the tail: the same distance from the end.
    assert_eq!(base.old_place(5), Some(3));
    // The run of the new text that starts at 3 stands in the place of the old `cd`, whose style and row it takes.
    let (style, props) = base.run_at(3).unwrap();
    assert_eq!((style, props.key.as_str()), ("T1", "r1"));
    let (style, props) = base.run_at(0).unwrap();
    assert_eq!((style, props.key.as_str()), ("T0", "r0"));
    // A text with a tail that reaches the front: `abc` against `xabc`, the head 0 and the tail 3.
    let (old, new) = (paragraph("abc", &[(0, 3, "r0")]), paragraph("xabc", &[(0, 4, "r0")]));
    let base = Base::new(&old, &new, &names);
    assert_eq!((base.head, base.tail), (0, 3));
    assert_eq!((base.old_place(0), base.old_place(1), base.old_place(3)), (Some(0), Some(0), Some(2)));
    // A place past the end of the old text is its last character.
    let (old, new) = (paragraph("ab", &[(0, 2, "r0")]), paragraph("abcdef", &[(0, 6, "r0")]));
    let base = Base::new(&old, &new, &names);
    assert_eq!((base.head, base.tail), (2, 0));
    assert_eq!(base.old_place(5), Some(1));
    assert_eq!(base.old_place(2), Some(1));
    // A character taken out: `abcd` against `abd`, the head 2 and the tail 1. The place the head ends at is the first of the tail (the `d`), not the changed `c`.
    let (old, new) = (paragraph("abcd", &[(0, 2, "r0"), (2, 3, "r1"), (3, 4, "r2")]), paragraph("abd", &[(0, 2, "r0"), (2, 3, "r2")]));
    let names3 = vec![Some("T0".to_owned()), Some("T1".to_owned()), Some("T2".to_owned())];
    let base = Base::new(&old, &new, &names3);
    assert_eq!((base.head, base.tail), (2, 1));
    assert_eq!((base.old_place(1), base.old_place(2)), (Some(1), Some(3)));
    assert_eq!(base.run_at(2).map(|r| r.0), Some("T2"));
    // A text that repeats itself, `ab` against `abab`: the tail the two share is what is left after the head and is not counted over it, so the characters put in
    // stand at the first place of the old text the head did not take, clamped to its last character (the tail counted over the head would give place 0).
    let (old, new) = (paragraph("ab", &[(0, 1, "r0"), (1, 2, "r1")]), paragraph("abab", &[(0, 4, "r0")]));
    let names2 = vec![Some("T0".to_owned()), Some("T1".to_owned())];
    let base = Base::new(&old, &new, &names2);
    assert_eq!((base.head, base.tail), (2, 0));
    assert_eq!((base.old_place(2), base.old_place(3)), (Some(1), Some(1)));
    // An old text of no characters has no run to stand in the place of.
    let (old, new) = (paragraph("", &[]), paragraph("ab", &[(0, 2, "r0")]));
    let base = Base::new(&old, &new, &names);
    assert_eq!((base.old_place(0), base.run_at(0).map(|r| r.0)), (None, None));
}

#[test]
fn a_run_is_found_by_the_place_it_stands_in_and_has_a_style_only_when_the_old_run_has_a_row_that_writes_and_a_span_that_names_a_style() {
    let old = paragraph("abcdef", &[(0, 2, "r0"), (2, 4, ""), (4, 6, "r2")]);
    let new = paragraph("abcdef", &[(0, 6, "x")]);
    // The first run has a span, the second no row, the third a row and no span that names one.
    let names = vec![Some("T0".to_owned()), None, None];
    let base = Base::new(&old, &new, &names);
    assert_eq!(base.run_at(0).map(|r| r.0), Some("T0"));
    assert_eq!(base.run_at(1).map(|r| r.0), Some("T0"), "the last character of the run");
    assert_eq!(base.run_at(2).map(|r| r.0), None, "a run with no row");
    assert_eq!(base.run_at(3).map(|r| r.0), None);
    assert_eq!(base.run_at(4).map(|r| r.0), None, "a row and no style");
    // The names are one for each run: a list that is short names none.
    let short = Vec::new();
    let base = Base::new(&old, &new, &short);
    assert_eq!(base.run_at(0).map(|r| r.0), None);
}
