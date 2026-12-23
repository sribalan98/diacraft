use super::*;

pub(super) fn zero(at: usize, len: usize, field: Option<&'static str>, seq: usize) -> Zero {
    Zero { bytes: (seq * 10, seq * 10 + 5), at, len, field, scope: 0, seq, between: false, shown: None }
}

#[test]
fn the_fields_are_listed_in_order_once_and_each_is_found() {
    assert!(FIELDS.windows(2).all(|w| w[0] < w[1]), "sorted and with no name twice: the search is a binary one");
    for name in FIELDS {
        assert_eq!(field_name(name), Some(name), "{name}");
        assert_eq!(mark_name(name), None, "{name}");
    }
    // The names of the neighbours in the order, and of the ends, are not fields.
    for name in ["author", "zzz", "aaa", "date-", "tim", "titles", "sender", "word", "page", "file"] {
        assert_eq!(field_name(name), None, "{name}");
    }
    // The count is the list's (a name added to one and not the other would not compile).
    assert_eq!(FIELDS.len(), 45);
}

#[test]
fn the_names_places_are_the_marks_and_the_fields_and_nothing_else() {
    for name in ["bookmark", "bookmark-start", "bookmark-end", "reference-mark", "reference-mark-start", "reference-mark-end", "soft-page-break"] {
        assert_eq!(mark_name(name), Some(name));
        assert_eq!(field_name(name), None, "a mark is no field");
    }
    for name in ["author-name", "title", "date", "time", "page-number", "page-count", "file-name"] {
        assert_eq!(field_name(name), Some(name));
        assert_eq!(mark_name(name), None);
    }
    // What R10 does not name is neither.
    for name in ["a", "span", "s", "tab", "line-break", "change", "change-start", "toc-mark", "alphabetical-index-mark", ""] {
        assert_eq!((mark_name(name), field_name(name)), (None, None), "{name}");
    }
}

fn land_one(old: &[&str], new: &[&str], zeros: Vec<(usize, Zero)>, before: Option<usize>, after: Option<usize>) -> (Vec<Landed>, Vec<&'static str>) {
    let old_paras: Vec<(usize, &str)> = old.iter().enumerate().map(|(i, s)| (i, *s)).collect();
    let new_paras: Vec<(usize, &str)> = new.iter().enumerate().map(|(i, s)| (i, *s)).collect();
    let mut anchors: HashMap<usize, Vec<Zero>> = HashMap::new();
    for (p, z) in zeros {
        anchors.entry(p).or_default().push(z);
    }
    let (mut landed, mut plain) = (Vec::new(), Vec::new());
    let block = Block { old: &old_paras, new: &new_paras, new_fields: &[], before, after };
    land(&block, &anchors, &mut 0, &mut landed, &mut plain).unwrap();
    (landed, plain)
}

#[test]
fn an_element_lands_in_the_paragraph_the_new_text_has_at_its_place_and_at_the_end_of_one_it_stays_there() {
    // `ab\ncd` to `ab\nXcd`; a mark at the start of the second paragraph (offset 3 of the block) stays before its `c`... the prefix is `ab\n`.
    let (landed, _) = land_one(&["ab", "cd"], &["ab", "Xcd"], vec![(1, zero(0, 0, None, 0))], None, None);
    assert_eq!(landed.len(), 1);
    assert_eq!((landed[0].target, landed[0].zero.at), (Target::New(1), 0));
    // A mark at the end of the first paragraph (offset 2): before the line feed, so the end of the first paragraph.
    let (landed, _) = land_one(&["ab", "cd"], &["ab", "Xcd"], vec![(0, zero(2, 0, None, 0))], None, None);
    assert_eq!((landed[0].target, landed[0].zero.at), (Target::New(0), 2));
}

#[test]
fn a_block_with_no_new_paragraph_sends_its_elements_to_the_start_of_the_next_paragraph_kept_or_the_end_of_the_last() {
    // The removed paragraph's start anchor goes to the start of the next paragraph kept.
    let (landed, _) = land_one(&["start here"], &[], vec![(0, zero(6, 0, None, 0))], Some(3), Some(5));
    assert_eq!((landed[0].target, landed[0].zero.at), (Target::Start(5), 0));
    // None follows: the end of the last paragraph the plan kept.
    let (landed, _) = land_one(&["start here"], &[], vec![(0, zero(6, 0, None, 0))], Some(3), None);
    assert_eq!(landed[0].target, Target::End(3));
    // Neither: refused in words.
    let old = [(0usize, "x")];
    let mut anchors = HashMap::new();
    anchors.insert(0usize, vec![zero(0, 0, None, 0)]);
    let block = Block { old: &old, new: &[], new_fields: &[], before: None, after: None };
    assert!(land(&block, &anchors, &mut 0, &mut Vec::new(), &mut Vec::new()).is_err());
}

/// A field that shows nothing is a point like a mark: it goes where the mapping puts a point, and is never dropped for its characters.
#[test]
fn a_field_that_shows_nothing_is_carried_as_a_point() {
    let empty = zero(2, 0, Some("title"), 0);
    // `abcd` to `ad`: p = 1, s = 1; the point at 2 is in the removed text and goes to p, as a mark does.
    let (landed, plain) = land_one(&["abcd"], &["ad"], vec![(0, empty.clone())], None, None);
    assert_eq!((landed.len(), plain.len()), (1, 0), "{plain:?}");
    assert_eq!((landed[0].target, landed[0].zero.at, landed[0].zero.len), (Target::New(0), 1, 0));
    // One in the prefix stays, one in the suffix moves by the change of length.
    let (landed, _) = land_one(&["abcd"], &["abXcd"], vec![(0, zero(1, 0, Some("title"), 0)), (0, zero(3, 0, Some("title"), 1))], None, None);
    assert_eq!(landed.iter().map(|l| l.zero.at).collect::<Vec<_>>(), [1, 4]);
}

#[test]
fn a_field_whose_characters_changed_is_named_for_the_note_and_does_not_land_unless_the_text_went_with_its_paragraph() {
    // `by Ann today` to `by Bob today`: the field is dropped and named.
    let field = zero(3, 3, Some("author-name"), 0);
    let (landed, plain) = land_one(&["by Ann today"], &["by Bob today"], vec![(0, field.clone())], None, None);
    assert!(landed.is_empty());
    assert_eq!(plain, ["author-name"]);
    // Unchanged characters: kept, and lands where it was.
    let (landed, plain) = land_one(&["by Ann today"], &["by Ann today"], vec![(0, field.clone())], None, None);
    assert_eq!((landed.len(), plain.len()), (1, 0));
    assert_eq!((landed[0].target, landed[0].zero.at, landed[0].zero.len), (Target::New(0), 3, 3));
    // The paragraph went: no characters are written, no note.
    let (landed, plain) = land_one(&["by Ann today"], &[], vec![(0, field)], Some(1), Some(2));
    assert!(landed.is_empty() && plain.is_empty());
}

#[test]
fn elements_land_in_the_order_they_stood_in_and_arrange_keeps_them_apart_from_a_field_s_characters() {
    let mut zs = vec![zero(4, 0, None, 2), zero(2, 0, None, 1), zero(4, 0, None, 0), zero(3, 3, Some("title"), 3)];
    assert_eq!(arrange(&mut zs, 10), None);
    let order: Vec<(usize, usize)> = zs.iter().map(|z| (z.at, z.seq)).collect();
    // By offset, then by seq; the field at 3 covers 3 to 6, so the elements at 4 (seq 0 and 2) go to 6... they were sorted before the field? 2, 3(field), then 4s.
    assert_eq!(order, [(2, 1), (3, 3), (6, 0), (6, 2)]);
    // A field that does not fit in the paragraph is reported.
    let mut zs = vec![zero(8, 5, Some("title"), 0)];
    assert_eq!(arrange(&mut zs, 10), Some(8));
}

/// What the writer makes of the paragraph `chars` cut into `pieces` (the stretches between elements and runs: no element is written, they write nothing of
/// their own here), a field of this many characters standing after the piece with this number.
fn written(chars: &str, pieces: &[&str], fields: &[(usize, usize)]) -> String {
    let mut w = Spaces::new(chars, "t", "");
    let mut out = String::new();
    for (k, piece) in pieces.iter().enumerate() {
        w.text(piece, &mut out);
        for (_, len) in fields.iter().filter(|(after, _)| *after == k) {
            out.push_str("[F]");
            w.field(*len);
        }
    }
    out
}

#[test]
fn spaces_are_written_as_a_whole_paragraph_s_are_when_nothing_is_between() {
    // One piece alone is the encoding of a whole paragraph.
    for s in ["a b", "a  b", "a   b", "  a", "a  ", " ", "a  b  c   d", "  a  b  ", "a\tb", "a \tb", "x\u{2028} y"] {
        assert_eq!(written(s, &[s], &[]), super::super::text::encode(s, "t", ""), "{s:?}");
    }
}

/// `a b` cut after the space (a mark between the pieces): the space stays plain, as it is not at the paragraph's end and the character after it is not a
/// space; `a  b` cut after the first space: the second follows a space, so it is `text:s`.
#[test]
fn a_space_after_a_space_with_a_mark_between_is_text_s_and_the_first_stays_plain() {
    assert_eq!(written("a b", &["a ", "b"], &[]), "a b");
    assert_eq!(written("a  b", &["a ", " b"], &[]), "a <t:s/>b");
    assert_eq!(written("a  b", &["a  b"], &[]), "a <t:s/>b", "a row that stays whole is as before");
    // Cut before the first space, and between the three of a row: only the first of a row is plain, wherever the row is cut.
    assert_eq!(written("a  b", &["a", "  b"], &[]), "a <t:s/>b");
    assert_eq!(written("a   b", &["a ", " ", " b"], &[]), "a <t:s/><t:s/>b");
}

#[test]
fn a_space_at_the_start_of_the_paragraph_after_marks_alone_is_text_s() {
    // The paragraph's first character is a space: `text:s`, however many elements come before it (they write nothing here).
    assert_eq!(written(" a", &["", " a"], &[]), "<t:s/>a");
    assert_eq!(written("  a", &["", " ", " a"], &[]), "<t:s/><t:s/>a");
}

/// `by Ann today` with the field `Ann` of 3 characters: `by ` (plain: a space before a field is read back as it was), the field, then ` today`, whose first
/// space follows a field and is `text:s`, so that both forms of the collapsing algorithm read it.
#[test]
fn a_space_after_a_field_is_text_s_and_one_before_it_is_plain() {
    assert_eq!(written("by Ann today", &["by ", " today"], &[(0, 3)]), "by [F]<t:s/>today");
    // After a field, a row of spaces is one `text:s` with its count; after a field that shows nothing too.
    assert_eq!(written("x   y", &["x", "   y"], &[(0, 0)]), "x[F]<t:s t:c=\"3\"/>y");
    // A field alone, with no space beside it, changes nothing.
    assert_eq!(written("abc", &["a", "c"], &[(0, 1)]), "a[F]c");
}

#[test]
fn the_spaces_at_the_end_of_the_paragraph_are_text_s_however_the_pieces_are_cut() {
    // `a` and two spaces, cut after the first space: both are at the end.
    assert_eq!(written("a  ", &["a ", " "], &[]), "a<t:s/><t:s/>");
    // A counted row longer than the reader's bound is written as several elements.
    let long = format!("a{}", " ".repeat(65_536 + 3));
    let out = written(&long, &[&long], &[]);
    assert_eq!(out.matches("<t:s ").count(), 2, "{}", out.len());
    assert!(out.contains("t:c=\"65536\"") && out.contains("t:c=\"3\""));
}

#[test]
fn a_tab_or_a_line_break_moves_the_place_the_spaces_at_the_end_are_told_by() {
    // The spaces after a tab or a line break at the paragraph's end are at the end: counted.
    assert_eq!(written("a\t ", &["a\t ", ""], &[]), "a<t:tab/><t:s/>");
    assert_eq!(written("a\u{2028}  ", &["a\u{2028}  "], &[]), "a<t:line-break/><t:s t:c=\"2\"/>");
    // And not at the end: a plain space (the characters after it).
    assert_eq!(written("a\t b", &["a\t b"], &[]), "a<t:tab/> b");
    assert_eq!(written("a\u{2028} b c ", &["a\u{2028} b c "], &[]), "a<t:line-break/> b c<t:s/>");
}

#[test]
fn a_tab_a_line_break_and_text_that_needs_escaping_are_written_as_writes_them() {
    assert_eq!(written("a\tb\u{2028}c", &["a\tb\u{2028}c"], &[]), "a<t:tab/>b<t:line-break/>c");
    assert_eq!(written("<a&b>", &["<a&b>"], &[]), "&lt;a&amp;b&gt;");
    // A space after a tab is not after a space: plain.
    assert_eq!(written("a\t b", &["a\t b"], &[]), "a<t:tab/> b");
}
