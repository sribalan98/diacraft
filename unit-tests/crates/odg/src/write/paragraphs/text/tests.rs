use super::*;
use diacraft_doc::{Cell, CellName, Row, Section, Value};
use diacraft_doc::{Text, TextPart};

const BOLD: &[(&str, f64)] = &[("Style", 1.0), ("Size", 0.25)];
const ITALIC: &[(&str, f64)] = &[("Style", 2.0), ("Size", 0.25)];

fn text(parts: Vec<TextPart>) -> Arc<Text> {
    Arc::new(Text { parts, ..Default::default() })
}

/// A field written again is its start tag and end tag as they are around the new characters, escaped; the start tag ends at the first `>` outside a
/// quoted value, and an element with no content to replace gives none.
#[test]
fn a_refreshed_field_is_its_own_tags_around_the_new_characters() {
    assert_eq!(refreshed_field("<text:page-number>3</text:page-number>", "12").as_deref(), Some("<text:page-number>12</text:page-number>"));
    assert_eq!(
        refreshed_field(r#"<t:file-name t:display="x>y" a='>'>old<t:s/></t:file-name>"#, "a<b&c").as_deref(),
        Some(r#"<t:file-name t:display="x>y" a='>'>a&lt;b&amp;c</t:file-name>"#)
    );
    assert_eq!(refreshed_field("<text:page-number/>", "1"), None);
    assert_eq!(refreshed_field("<text:page-number>3", "1"), None);
    assert_eq!(refreshed_field("<text:page-number a=\"", "1"), None);
    assert_eq!(refreshed_field("", "1"), None);
}

fn chars(s: &str) -> TextPart {
    TextPart::Chars(Arc::from(s))
}

#[test]
fn the_paragraphs_written_are_read_back_and_must_read_as_the_text_the_model_has() {
    let part = concat!(
        r#"<office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" "#,
        r#"xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0">"#,
        r#"<office:body><office:drawing><draw:page draw:name="p"><draw:custom-shape svg:width="1cm" svg:height="1cm">"#,
        r#"<text:p>hello<text:tab/>you</text:p><text:p/></draw:custom-shape></draw:page></office:drawing></office:body></office:document-content>"#
    );
    let check = |shape: u32, paras: Vec<(usize, String)>| {
        check_paragraphs(part.as_bytes(), PartKind::Content, (&[(0, shape, paras)], &[], &[]), &Limits::default(), &mut WriteWork::default())
    };
    assert!(check(1, vec![(0, "hello\tyou".into()), (1, String::new())]).is_ok());
    let why = |r: Result<(), WriteError>| match r {
        Err(WriteError::SelfCheck(words)) => words,
        other => panic!("expected a refusal: {other:?}"),
    };
    assert!(why(check(1, vec![(0, "hullo\tyou".into())])).contains("does not read as the text"));
    assert!(why(check(1, vec![(2, "x".into())])).contains("not in the part"));
    assert!(why(check(9, vec![(0, "x".into())])).contains("not in the part"));
}

/// The check of the paragraphs written, each by itself: a `text:p` that is the child of a list and not of a list
/// item is refused (the reader skips it), and a paragraph put in must name the paragraph style the writer named for it.
#[test]
fn a_paragraph_in_a_list_that_is_no_items_child_and_a_paragraph_with_another_style_are_refused() {
    let head = concat!(
        r#"<office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" "#,
        r#"xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0">"#,
        r#"<office:body><office:drawing><draw:page draw:name="p"><draw:custom-shape svg:width="1cm" svg:height="1cm">"#
    );
    let tail = "</draw:custom-shape></draw:page></office:drawing></office:body></office:document-content>";
    let why = |r: Result<(), WriteError>| match r {
        Err(WriteError::SelfCheck(words)) => words,
        other => panic!("expected a refusal: {other:?}"),
    };
    let check = |body: &str, paras: Vec<(usize, String)>, styles: Vec<(usize, Option<String>)>| {
        let part = format!("{head}{body}{tail}");
        check_paragraphs(
            part.as_bytes(),
            PartKind::Content,
            (&[(0, 1, paras)], &[(0, 1, styles)], &[]),
            &Limits::default(),
            &mut WriteWork::default(),
        )
    };
    let one = || vec![(0, "x".to_owned())];
    // A paragraph that is the child of a list item is read; the child of the list itself is not.
    assert!(check("<text:list><text:list-item><text:p>x</text:p></text:list-item></text:list>", one(), Vec::new()).is_ok());
    let words = why(check("<text:list><text:p>x</text:p></text:list>", one(), Vec::new()));
    assert!(words.contains("child of a list") && words.contains("reader does not read"), "{words}");
    // The style a paragraph put in names: the same, another, none where one was written, one where none was.
    let styled = "<text:p text:style-name=\"P2\">x</text:p>";
    assert!(check(styled, one(), vec![(0, Some("P2".to_owned()))]).is_ok());
    assert!(check("<text:p>x</text:p>", one(), vec![(0, None)]).is_ok());
    for (body, expected) in [(styled, Some("P3")), (styled, None), ("<text:p>x</text:p>", Some("P2"))] {
        let words = why(check(body, one(), vec![(0, expected.map(str::to_owned))]));
        assert!(words.contains("another paragraph style"), "{body} {expected:?}: {words}");
    }
    // A paragraph put in that the part does not hold, and a style named for a paragraph of the text that was not written (no check of its style).
    assert!(why(check(styled, one(), vec![(4, None)])).contains("not in the part"));
    assert!(check(styled, one(), Vec::new()).is_ok());
}

#[test]
fn a_row_of_spaces_is_one_space_and_a_count_except_at_the_edges_where_it_is_all_counted() {
    // A first space is itself, the rest are counted; a row at the start or the end of the paragraph is counted whole. Several rows in one
    // paragraph each find their own place from the characters before them.
    let w = |s: &str| encode(s, "t", "");
    assert_eq!(w("a b"), "a b");
    assert_eq!(w("a  b"), "a <t:s/>b");
    assert_eq!(w("a   b"), "a <t:s t:c=\"2\"/>b");
    assert_eq!(w("a  b  "), "a <t:s/>b<t:s t:c=\"2\"/>");
    assert_eq!(w("  a"), "<t:s t:c=\"2\"/>a");
    assert_eq!(w("a   "), "a<t:s t:c=\"3\"/>");
    assert_eq!(w(" "), "<t:s/>");
    assert_eq!(w("a  b  c   d"), "a <t:s/>b <t:s/>c <t:s t:c=\"2\"/>d");
    assert_eq!(w("  a  b  "), "<t:s t:c=\"2\"/>a <t:s/>b<t:s t:c=\"2\"/>");
}

/// The tokens of a span say where its element is in the part, the paragraph being no earlier than the part's start: the open tag's start and the end of the
/// close tag, or of the empty element (the mutation of `tokenize` and `kept_runs`).
#[test]
fn the_tokens_of_a_span_name_the_bytes_of_its_element_in_the_part() {
    let ns = |n: &str| -> Option<&'static str> { Some(local_name(n.split_once(':')?.1)) };
    let part = "01234ab<t:span t:style-name=\"T1\">cd</t:span><t:span t:style-name=\"T2\"/>ef";
    let (tokens, structure) = tokenize(part.as_bytes(), 5, part.len(), &ns).unwrap();
    assert!(structure);
    let spans: Vec<&Token> = tokens.iter().filter(|t| matches!(t, Token::SpanOpen { .. } | Token::SpanClose { .. })).collect();
    let first = part.find("<t:span t:style-name=\"T1\">").unwrap();
    let first_end = part.find("</t:span>").unwrap() + "</t:span>".len();
    let second = part.find("<t:span t:style-name=\"T2\"/>").unwrap();
    let second_end = second + "<t:span t:style-name=\"T2\"/>".len();
    assert_eq!(
        spans,
        [
            &Token::SpanOpen { style: Some("T1".to_owned()), at: first },
            &Token::SpanClose { end: first_end },
            &Token::SpanOpen { style: Some("T2".to_owned()), at: second },
            &Token::SpanClose { end: second_end },
        ]
    );
}

#[test]
fn a_paragraph_that_stands_for_more_than_one_and_a_half_times_the_budget_and_eight_is_not_built() {
    let ns = |n: &str| -> Option<&'static str> { Some(local_name(n.split_once(':')?.1)) };
    // `abcd`, a counted run of spaces and `e` stand for 4 + the count + 1 characters; with a budget of 4 the paragraph may stand for 4 + 2 + 8 = 14 before it
    // is built.
    let gate = |count: usize| {
        let content = format!("abcd<text:s text:c=\"{count}\"/>e");
        let (tokens, _) = tokenize(content.as_bytes(), 0, content.len(), &ns).unwrap();
        (stands_for(&tokens), stands_for_too_much(&tokens, 4))
    };
    assert_eq!(gate(9), (14, false), "4 + 9 + 1 stand for 14, which is not over 14");
    assert_eq!(gate(10), (15, true), "15 are");
    // And what is over the model's paragraph is no paragraph the reader made, built or not: refused.
    let content = "abcd<text:s text:c=\"3\"/>e";
    let (tokens, _) = tokenize(content.as_bytes(), 0, content.len(), &ns).unwrap();
    assert_eq!(read_chars(&tokens, 8).as_deref(), Some("abcd   e"));
    assert_eq!(read_chars(&tokens, 7), None, "one character over the model's");
    // A run at the end that lays the file out goes, a run of spaces there is one space of the text, and a counted space never goes.
    for (tail, read) in [("\n", "abcd  "), (" \n ", "abcd  "), ("\t", "abcd  "), (" ", "abcd   "), ("   ", "abcd   ")] {
        let content = format!("abcd<text:s text:c=\"2\"/>{tail}");
        let (tokens, _) = tokenize(content.as_bytes(), 0, content.len(), &ns).unwrap();
        assert_eq!(read_chars(&tokens, 7).as_deref(), Some(read), "{tail:?}");
    }
    // Raw white space is no such amplification: indentation of any length, however many characters, stands for what it reads as.
    let indented = format!("\n{}abcd\n{}", " ".repeat(500), " ".repeat(500));
    let (tokens, _) = tokenize(indented.as_bytes(), 0, indented.len(), &ns).unwrap();
    assert_eq!(stands_for(&tokens), 1 + 4 + 1);
    assert_eq!(read_chars(&tokens, 4).as_deref(), Some("abcd"));
    assert_eq!(collapsed(&[' ', '\t', 'a', ' ', '\n', ' ', 'b']), 4, "a run of white space is one character");
}

#[test]
fn a_white_space_element_is_the_empty_element_and_a_pair_of_tags_or_a_start_tag_alone_is_not_mapped() {
    let ns = |n: &str| -> Option<&'static str> { Some(local_name(n.split_once(':')?.1)) };
    for content in ["<text:tab/>", "<text:line-break/>", "<text:s/>", "<text:s text:c=\"3\"/>"] {
        assert!(tokenize(content.as_bytes(), 0, content.len(), &ns).is_some(), "{content}");
    }
    for content in ["<text:tab>", "<text:tab></text:tab>", "<text:line-break>", "<text:s>", "<text:s text:c=\"3\"></text:s>", "</text:tab>"] {
        assert!(tokenize(content.as_bytes(), 0, content.len(), &ns).is_none(), "{content}");
    }
}

#[test]
fn text_is_written_as_writes_it_and_reads_back_as_it_was() {
    let ns = |n: &str| -> Option<&'static str> {
        Some(match n.split_once(':')?.1 {
            "span" => "span",
            "s" => "s",
            "tab" => "tab",
            "line-break" => "line-break",
            _ => "",
        })
    };
    // `a`, a space, `text:s` of 2, `b`, tab, `c`, line break, `d`.
    let model = "a   b\tc\u{2028}d";
    let written = encode(model, "text", "");
    assert_eq!(written, r#"a <text:s text:c="2"/>b<text:tab/>c<text:line-break/>d"#);
    let (tokens, structure) = tokenize(written.as_bytes(), 0, written.len(), &ns).unwrap();
    assert!(!structure);
    assert_eq!(read_chars(&tokens, 1_000_000).unwrap(), model);
    // Leading, trailing and lone spaces; markup characters; a single space between words is itself.
    for (model, shown) in [
        (" a", "<text:s/>a"),
        ("a ", "a<text:s/>"),
        ("a b", "a b"),
        ("a  b", "a <text:s/>b"),
        ("   ", r#"<text:s text:c="3"/>"#),
        ("<a&b>", "&lt;a&amp;b&gt;"),
    ] {
        let written = encode(model, "text", "");
        assert_eq!(written, shown);
        let (tokens, _) = tokenize(written.as_bytes(), 0, written.len(), &ns).unwrap();
        let back = read_chars(&tokens, 1_000_000).unwrap();
        assert_eq!(back, model, "{shown}");
    }
    assert_eq!(encode("x", "t1", " xmlns:t1=\"u\""), "x");
    assert_eq!(encode("\t", "t1", " xmlns:t1=\"u\""), "<t1:tab xmlns:t1=\"u\"/>");
}

#[test]
fn a_count_of_spaces_is_clamped_as_the_reader_clamps_it_and_never_built_past_what_the_model_says() {
    // `text:c` was parsed up to a million and a string of that many characters built for each element.
    let ns = |n: &str| -> Option<&'static str> { Some(local_name(n.split_once(':')?.1)) };
    let content = r#"a<text:s text:c="999999"/>b<text:s text:c="0"/><text:s text:c="-4"/><text:s/>"#;
    let (tokens, _) = tokenize(content.as_bytes(), 0, content.len(), &ns).unwrap();
    let counts: Vec<usize> = tokens.iter().filter_map(|t| if let Token::Element(s) = t { Some(s.len()) } else { None }).collect();
    assert_eq!(counts, [65_536, 1, 1, 1], "clamped to 1 to the reader's bound, whatever the file says");
    assert_eq!(stands_for(&tokens), 1 + 65_536 + 1 + 3);
    // Built only up to the length the model says: one character short of what it stands for is refused, with nothing made.
    let full = 1 + 65_536 + 1 + 3;
    assert_eq!(read_chars(&tokens, full).map(|s| s.chars().count()), Some(full));
    assert!(read_chars(&tokens, 10).is_none(), "a paragraph that stands for far more than the model says is not built");
    // A thousand such elements stand for 65 MB and are counted at once, and the model of a paragraph that small is what is built.
    let many = r#"<text:s text:c="999999"/>"#.repeat(1_000);
    let (tokens, _) = tokenize(many.as_bytes(), 0, many.len(), &ns).unwrap();
    assert_eq!(stands_for(&tokens), 65_536_000);
    assert!(read_chars(&tokens, 1_000).is_none(), "refused by the count, before a string is made of it");
    // What is written is written in elements no longer than the bound, and reads back.
    let spaces = format!("x{}y", " ".repeat(65_536 * 2 + 5));
    let written = encode(&spaces, "text", "");
    assert_eq!(written.matches("<text:s").count(), 3, "{}", written.len());
    assert!(written.contains(r#"text:c="65536""#) && !written.contains("text:c=\"65537\""));
    let (tokens, _) = tokenize(written.as_bytes(), 0, written.len(), &ns).unwrap();
    assert_eq!(read_chars(&tokens, spaces.chars().count()).as_deref(), Some(spaces.as_str()));
}

/// The tokens of the elements a paragraph may hold: where each element is in the part, what a field shows, and what the reader makes of them: the offset of
/// each element in the paragraph's characters (a mark after a collapsed space is after it; one after the white space the paragraph's end takes off is at the end).
#[test]
fn the_tokens_of_an_element_name_its_bytes_and_the_reading_gives_the_offset_it_stands_at() {
    let ns = |n: &str| -> Option<&'static str> { Some(local_name(n.split_once(':')?.1)) };
    let content = "a <t:bookmark t:name=\"B\"/> b<t:title>T&amp;U</t:title><t:reference-mark t:name=\"r\"></t:reference-mark><t:soft-page-break/>";
    let (tokens, structure) = tokenize(content.as_bytes(), 0, content.len(), &ns).unwrap();
    assert!(structure);
    let at = |needle: &str| content.find(needle).unwrap();
    let marks: Vec<(usize, usize)> = tokens
        .iter()
        .filter_map(|t| match t {
            Token::Mark { bytes } => Some(*bytes),
            _ => None,
        })
        .collect();
    let long_form = "<t:reference-mark t:name=\"r\"></t:reference-mark>";
    assert_eq!(
        marks,
        [
            (at("<t:bookmark"), at("<t:bookmark") + "<t:bookmark t:name=\"B\"/>".len()),
            (at("<t:reference-mark"), at("<t:reference-mark") + long_form.len()),
            (at("<t:soft-page-break/>"), content.len()),
        ]
    );
    let field = tokens.iter().find_map(|t| match t {
        Token::Field { bytes, chars, kind } => Some((*bytes, chars.iter().collect::<String>(), *kind)),
        _ => None,
    });
    assert_eq!(
        field,
        Some(((at("<t:title>"), at("<t:reference-mark")), "T&U".to_owned(), "title")),
        "the characters are what the references stand for"
    );
    // The reading: `a b` and `T&U` after it; the mark after the space is at 2, the field at 3 for 3 characters, the marks after it at 6.
    let read = reading(&tokens, 100, true).unwrap();
    assert_eq!(read.chars, "a bT&U");
    let places: Vec<(usize, usize)> = read.placed.iter().map(|(_, at, len)| (*at, *len)).collect();
    assert_eq!(places, [(2, 0), (3, 3), (6, 0), (6, 0)]);
    assert_eq!(read.total, 6);
    // A mark after the white space that lays the file out at the paragraph's end is at the end, as the characters are one fewer than the count at the mark; after a
    // space that ends the paragraph it is after that space.
    for (content, total) in [("a\n<t:bookmark t:name=\"B\"/>", 1), ("a <t:bookmark t:name=\"B\"/>", 2)] {
        let (tokens, _) = tokenize(content.as_bytes(), 0, content.len(), &ns).unwrap();
        let read = reading(&tokens, 100, false).unwrap();
        assert_eq!((read.total, read.placed.iter().map(|p| p.1).collect::<Vec<_>>()), (total, vec![total]), "{content:?}");
    }
    // A mark at the start, before white space that goes: at 0.
    let content = " <t:bookmark t:name=\"B\"/> a";
    let (tokens, _) = tokenize(content.as_bytes(), 0, content.len(), &ns).unwrap();
    let read = reading(&tokens, 100, true).unwrap();
    assert_eq!((read.chars.as_str(), read.placed.iter().map(|p| p.1).collect::<Vec<_>>()), ("a", vec![0]));
    // A quote in an attribute holds a `>`; an empty field shows nothing; an element that holds another is none the writer maps.
    let mark = "<t:bookmark t:name=\"a>b\" t:x='c>d'/>";
    let content = format!("{mark}<t:title/>");
    let (tokens, _) = tokenize(content.as_bytes(), 0, content.len(), &ns).unwrap();
    let [Token::Mark { bytes }, Token::Field { bytes: field, chars, .. }] = tokens.as_slice() else { panic!("{tokens:?}") };
    assert_eq!((*bytes, *field, chars.len()), ((0, mark.len()), (mark.len(), content.len()), 0));
    for content in
        ["<t:title><t:span>x</t:span></t:title>", "<t:bookmark>x</t:bookmark>", "</t:bookmark>", "</t:title>", "<t:bookmark t:name=\"a", "<t:title>x"]
    {
        assert!(tokenize(content.as_bytes(), 0, content.len(), &ns).is_none(), "{content}");
    }
}

/// An edit spliced into a run of raw text is one only where the paragraph still reads as the model has it (the reader's white space state, which an element does
/// not move): an edit that takes a text out from before a plain space, or leaves a text ending in a space at the paragraph's end, is written whole.
#[test]
fn an_edit_in_place_leaves_the_white_space_after_it_read_as_it_was() {
    let ns = |n: &str| -> Option<&'static str> { Some(local_name(n.split_once(':')?.1)) };
    let pfx = Pfx { draw: "d".into(), svg: "s".into(), fo: "f".into(), style: "st".into(), text: "t".into(), declare: String::new() };
    let try_edit = |content: &str, old: &str, new: &str| -> Option<(usize, usize, String)> {
        let (tokens, _) = tokenize(content.as_bytes(), 0, content.len(), &ns).unwrap();
        let view = |s: &str| View { chars: s.to_owned(), ..View::default() };
        Editor::in_place(content.as_bytes(), &tokens, &view(old), &view(new), &pfx)
    };
    // A word typed in the middle of a text node: in place.
    assert!(try_edit("ab<t:bookmark t:name=\"x\"/>cd", "abcd", "aXbcd").is_some());
    // The word before a plain space taken out: the space would be the paragraph's first, and goes: whole.
    assert!(try_edit("a<t:bookmark t:name=\"x\"/> b", "a b", " b").is_none());
    // The text before the end taken out where a space is left at the end: whole.
    assert!(try_edit("a b<t:bookmark t:name=\"x\"/>", "a b", "a ").is_none());
    // A space typed after a word, beside a bookmark and another space.
    assert!(try_edit("a<t:bookmark t:name=\"x\"/> b", "a b", "aX b").is_some());
    // Typed at the start of a text that is not the paragraph's first thing, after an element that is no text: the place is a boundary, and the paragraph is written
    // whole; at the start of the paragraph's first text, with other things after it, it is in place.
    assert!(try_edit("<t:tab/>cd", "\tcd", "\tXcd").is_none());
    assert!(try_edit("ab<t:bookmark t:name=\"x\"/>cd", "abcd", "Xabcd").is_some());
    assert!(try_edit("<t:bookmark t:name=\"x\"/>ab", "ab", "Xab").is_none(), "after an element that stands first: the place is a boundary");
    assert!(try_edit("ab", "ab", "Xab").is_some(), "a paragraph of one text");
    // A word replaced from the start of a text: in place.
    assert!(try_edit("ab<t:bookmark t:name=\"x\"/>cd", "abcd", "abXd").is_some());
    // A text that starts with a space after a character, or ends with one before the end: the walk and the state decide, as for any other.
    assert!(try_edit("a<t:bookmark t:name=\"x\"/> b c", "a b c", "a b X").is_some());
    assert!(
        try_edit("<t:bookmark t:name=\"x\"/> ab", "ab", "aXb").is_none(),
        "a space the paragraph's start drops: the characters are not one to one"
    );
    assert!(try_edit("ab\n<t:bookmark t:name=\"x\"/>", "ab", "abX").is_some(), "the line feed at the end goes, and stays gone");
    assert!(try_edit("ab <t:bookmark t:name=\"x\"/>", "ab ", "aX ").is_some(), "a space at the end stays");
    // A field before the text edited does not stop the edit, whatever it shows.
    assert!(try_edit("by <t:title>Ann</t:title> today", "by Ann today", "by Ann todayX").is_some());
    assert!(
        try_edit("by <t:title>A  n</t:title> today", "by A n today", "by A n todayX").is_none(),
        "a field whose white space collapses is not one to one"
    );
}

/// An edit in place that reaches the paragraph's last character takes the white space the reader dropped at the paragraph's end with it
/// (what a span held after its last character stayed after the new text); an edit that stops before it, and one with anything after the node but the ends of spans,
/// leave it. A space that ends the paragraph is a character of the model and goes only when the edit takes it.
#[test]
fn an_edit_in_place_that_reaches_the_paragraphs_last_character_takes_the_white_space_that_ends_it() {
    let ns = |n: &str| -> Option<&'static str> { Some(local_name(n.split_once(':')?.1)) };
    let pfx = Pfx { draw: "d".into(), svg: "s".into(), fo: "f".into(), style: "st".into(), text: "t".into(), declare: String::new() };
    let try_edit = |content: &str, old: &str, new: &str| -> Option<(usize, usize, String)> {
        let (tokens, _) = tokenize(content.as_bytes(), 0, content.len(), &ns).unwrap();
        let view = |s: &str| View { chars: s.to_owned(), ..View::default() };
        Editor::in_place(content.as_bytes(), &tokens, &view(old), &view(new), &pfx)
    };
    // `<t:span>` is 8 bytes: the node `Hello` and its line feed is bytes 8 to 14, and the model's text is `Hello`.
    let span = "<t:span>Hello\n</t:span>";
    assert_eq!(try_edit(span, "Hello", "World"), Some((8, 14, "World".to_owned())), "the whole text: the line feed goes with it");
    assert_eq!(try_edit(span, "Hello", "Help"), Some((11, 14, "p".to_owned())), "the last characters: the line feed goes with them");
    assert_eq!(try_edit(span, "Hello", "Hello!"), Some((13, 14, "!".to_owned())), "text typed at the end: the line feed is where it goes");
    assert_eq!(try_edit(span, "Hello", "Hell"), Some((12, 14, String::new())), "the last character taken out");
    assert_eq!(try_edit(span, "Hello", "Jello"), Some((8, 9, "J".to_owned())), "an edit that stops before the last character leaves the line feed");
    // A run of two spans, the last one's space: the same, in the last.
    let two = "<t:span>Hello</t:span><t:span> there\n</t:span>";
    assert_eq!(try_edit(two, "Hello there", "Hello you"), Some((31, 37, "you".to_owned())), "the last span's node to its end");
    assert_eq!(try_edit(two, "Hello there", "Jello there"), Some((8, 9, "J".to_owned())), "the first span, which does not reach the end");
    // Anything after the node but the end of a span stops it (a text after the node is no case: the edit would not reach the paragraph's last character).
    let element = "<t:span>Hello\n</t:span><t:bookmark t:name=\"x\"/>";
    assert_eq!(try_edit(element, "Hello", "World"), Some((8, 13, "World".to_owned())), "an element after: the line feed stays");
    // A space that ends the paragraph is the model's: an edit before it leaves it, and an edit that takes it takes its byte.
    let spaced = "<t:span>Hello </t:span>";
    assert_eq!(try_edit(spaced, "Hello ", "World "), Some((8, 13, "World".to_owned())));
    assert_eq!(try_edit(spaced, "Hello ", "World"), Some((8, 14, "World".to_owned())), "the whole text, its space with it");
    assert_eq!(try_edit(spaced, "Hello ", "Hello !"), Some((14, 14, "!".to_owned())), "typed after the space");
    assert_eq!(try_edit(spaced, "Hello ", "Hello"), None, "the space alone taken out puts nothing after the word: the paragraph is written whole");
    // A paragraph whose last node holds no white space at its end is unchanged by it.
    assert_eq!(try_edit("<t:span>Hello</t:span>", "Hello", "World"), Some((8, 13, "World".to_owned())));
}

#[test]
fn the_reader_s_white_space_state_counts_what_it_reads_and_moves_on() {
    let word = |s: &str| s.chars().collect::<Vec<char>>();
    // Each character of a word counts, and the state after it is a character; a space counts once after a character and not after a space or at the start.
    let mut state = START;
    assert_eq!(walk(&word("a b"), &mut state), 3);
    assert_eq!(state, (false, false));
    let mut state = START;
    assert_eq!(walk(&word(" a  b "), &mut state), 4, "the leading space and the second of two go; the last space counts");
    assert_eq!(state, (true, true), "a collapsed space is the last character");
    let mut state = START;
    assert_eq!(walk(&word("  \t\n"), &mut state), 0);
    assert_eq!(state, START);
    let mut state = (false, false);
    assert_eq!(walk(&word(" x"), &mut state), 2, "a space after a character counts");
    // A field whose text ends in a line feed that the paragraph's end takes off is shorter by it: the element at the end shows what is left. One that ends in a space
    // keeps it, as the reader keeps a field's characters.
    let ns = |n: &str| -> Option<&'static str> { Some(local_name(n.split_once(':')?.1)) };
    for (content, chars, shown) in [("x<t:title>Ann\n</t:title>", "xAnn", 3), ("x<t:title>Ann </t:title>", "xAnn ", 4)] {
        let (tokens, _) = tokenize(content.as_bytes(), 0, content.len(), &ns).unwrap();
        let read = reading(&tokens, 100, true).unwrap();
        assert_eq!((read.chars.as_str(), read.total), (chars, chars.len()), "{content:?}");
        assert_eq!(read.placed.iter().map(|p| (p.1, p.2)).collect::<Vec<_>>(), [(1, shown)], "{content:?}");
    }
}

#[test]
fn where_a_tag_and_an_end_tag_end_is_told_by_quotes_and_by_the_name() {
    // A `>` in a quoted value (either quote) does not end the tag; the end is after the first `>` outside the quotes; a tag not closed has none.
    assert_eq!(tag_end(b"<a x=\"1>2\" y='3>4'>rest", 0), Some(19));
    assert_eq!(tag_end(b"..<a/>", 2), Some(6));
    assert_eq!(tag_end(b"<a x=\"1>", 0), None);
    assert_eq!(tag_end(b"<a x=1", 0), None);
    assert_eq!(tag_end(b"<a>", 9), None, "a start past the end");
    // An end tag is `</`, the name and `>` at once.
    assert_eq!(end_tag_after(b"</t:a>", 0, "t:a"), Some(6));
    assert_eq!(end_tag_after(b"xx</t:a>yy", 2, "t:a"), Some(8));
    for (bytes, name) in
        [(&b"</t:a >"[..], "t:a"), (b"</t:b>", "t:a"), (b"xxt:a>", "t:a"), (b"<t:a>", "t:a"), (b"</t:a", "t:a"), (b"</t:aa>", "t:a"), (b"", "t:a")]
    {
        assert_eq!(end_tag_after(bytes, 0, name), None, "{}", String::from_utf8_lossy(bytes));
    }
    assert_eq!(end_tag_after(b"</t:a>", 9, "t:a"), None, "a start past the end");
}

#[test]
fn content_the_writer_does_not_map_is_none() {
    let ns = |n: &str| -> Option<&'static str> { Some(if n == "text:span" { "span" } else { "" }) };
    for content in ["a<text:a>b</text:a>", "<!-- c -->"] {
        assert!(tokenize(content.as_bytes(), 0, content.len(), &ns).is_none(), "{content}");
    }
    // A reference is read as the character it stands for, and is no raw text to map byte for byte.
    let content = "a &amp; b";
    let (tokens, _) = tokenize(content.as_bytes(), 0, content.len(), &ns).unwrap();
    assert!(matches!(&tokens[0], Token::Text { reference: true, .. }));
    assert_eq!(read_chars(&tokens, 1_000_000).unwrap(), "a & b");
}

/// A shape whose text is `parts` and whose `Character` rows (`IX` and cells) and `Paragraph` rows are as given.
fn shape(parts: Vec<TextPart>, characters: &[(u32, &[(&str, f64)])], paragraphs: &[(u32, &[(&str, f64)])]) -> Shape {
    let mut s = Shape::new(1);
    s.text = (!parts.is_empty()).then(|| text(parts));
    let sheet = Arc::make_mut(&mut s.sheet);
    for (name, rows) in [("Character", characters), ("Paragraph", paragraphs)] {
        if rows.is_empty() {
            continue;
        }
        let mut section = Section::new(name, None);
        for (ix, cells) in rows {
            let mut row = Row { ix: Some(*ix), ..Row::default() };
            for (cell, v) in *cells {
                row.cells.insert(CellName::new(cell), Cell::constant(Value::from_number(*v).unwrap()));
            }
            section.rows.push(Arc::new(row));
        }
        sheet.sections.push(Arc::new(section));
    }
    s
}

#[test]
fn a_text_that_is_the_same_by_the_cells_of_its_rows_is_no_edit_whatever_the_ix_of_the_rows_are() {
    let a = shape(vec![chars("ab"), TextPart::Cp(1), chars("cd")], &[(0, &[]), (1, BOLD)], &[]);
    let same = shape(vec![chars("ab"), TextPart::Cp(7), chars("cd")], &[(0, &[]), (7, BOLD)], &[]);
    assert!(
        text_edit(&a, &same, &runs::fixtures::no_palette, &mut 0, &mut runs::fixtures::all_the_room()).unwrap().is_none(),
        "the engine numbers the rows of a text anew when it formats part of it"
    );
    // The same characters under rows whose cells differ are an edit; so is a change of a cell of a row the text uses.
    let other = shape(vec![chars("ab"), TextPart::Cp(1), chars("cd")], &[(0, &[]), (1, ITALIC)], &[]);
    let edit = text_edit(&a, &other, &runs::fixtures::no_palette, &mut 0, &mut runs::fixtures::all_the_room()).unwrap().unwrap();
    assert_eq!(edit.steps, [Step::Edit { old: 0, new: 0 }]);
    // A row nothing in the text uses, changed to cells the old rows have none like, is a format with no character to carry it: refused, and not no edit. The
    // same rows renumbered, or the cells of a row it already had, are no change.
    let a = shape(vec![chars("ab")], &[(0, &[]), (5, BOLD)], &[]);
    let b = shape(vec![chars("ab")], &[(0, &[]), (5, ITALIC)], &[]);
    assert!(text_edit(&a, &b, &runs::fixtures::no_palette, &mut 0, &mut runs::fixtures::all_the_room()).unwrap_err().contains("no character"));
    let renumbered = shape(vec![chars("ab")], &[(0, &[]), (9, BOLD)], &[]);
    assert!(text_edit(&a, &renumbered, &runs::fixtures::no_palette, &mut 0, &mut runs::fixtures::all_the_room()).unwrap().is_none());
    let fewer = shape(vec![chars("ab")], &[(0, &[])], &[]);
    assert!(
        text_edit(&a, &fewer, &runs::fixtures::no_palette, &mut 0, &mut runs::fixtures::all_the_room()).unwrap().is_none(),
        "a row gone is no format with nothing to carry it"
    );
}

#[test]
fn a_retype_inside_a_run_is_one_edited_paragraph_and_the_others_are_kept() {
    let old = shape(vec![chars("one\ntwo\nthree")], &[], &[]);
    let new = shape(vec![chars("one\ntwx\nthree")], &[], &[]);
    let edit = text_edit(&old, &new, &runs::fixtures::no_palette, &mut 0, &mut runs::fixtures::all_the_room()).unwrap().unwrap();
    assert_eq!(edit.steps, [Step::Keep { old: 0, new: 0 }, Step::Edit { old: 1, new: 1 }, Step::Keep { old: 2, new: 2 }]);
    assert_eq!(edit.written(), [(1, "twx".to_owned())]);
    assert!(edit.old[0].chars.is_empty() && edit.new[2].chars.is_empty(), "what is kept is let go");
    assert!(edit.holds_text());
    // Nothing is text but an empty paragraph written: no text to hold.
    let blank = shape(vec![chars("one\n")], &[], &[]);
    let edit = text_edit(&old, &blank, &runs::fixtures::no_palette, &mut 0, &mut runs::fixtures::all_the_room()).unwrap().unwrap();
    assert!(edit.steps.iter().any(|s| matches!(s, Step::Remove { .. })));
}

#[test]
fn a_paragraph_added_or_taken_away_is_an_insert_or_a_remove() {
    let old = shape(vec![chars("a\nc")], &[], &[]);
    let more = shape(vec![chars("a\nb\nc")], &[], &[]);
    let edit = text_edit(&old, &more, &runs::fixtures::no_palette, &mut 0, &mut runs::fixtures::all_the_room()).unwrap().unwrap();
    assert_eq!(edit.steps, [Step::Keep { old: 0, new: 0 }, Step::Insert { new: 1 }, Step::Keep { old: 1, new: 2 }]);
    assert_eq!(edit.written(), [(1, "b".to_owned())]);
    let edit = text_edit(&more, &old, &runs::fixtures::no_palette, &mut 0, &mut runs::fixtures::all_the_room()).unwrap().unwrap();
    assert_eq!(edit.steps, [Step::Keep { old: 0, new: 0 }, Step::Remove { old: 1 }, Step::Keep { old: 2, new: 1 }]);
    assert!(edit.written().is_empty() && !edit.holds_text());
}

#[test]
fn a_row_in_force_holds_across_paragraphs_and_the_last_pp_before_a_paragraph_s_end_sets_it() {
    // `cp` 1 holds from the start to the end of both paragraphs: both are one run of the bold row.
    let s = shape(vec![TextPart::Cp(1), chars("ab\ncd")], &[(0, &[]), (1, BOLD)], &[]);
    let views = {
        let (mut c, mut p) =
            (Rows::of(&s.sheet, false, &runs::fixtures::no_palette, &mut 0), Rows::of(&s.sheet, true, &runs::fixtures::no_palette, &mut 0));
        runs::views(s.text.as_ref(), &mut c, &mut p, &mut 0).unwrap()
    };
    assert_eq!(views.len(), 2);
    for v in &views {
        assert_eq!(v.runs.len(), 1);
        assert!(v.runs[0].props.is_some());
    }
    // `pp` 1 stands at the end of the first paragraph (the last one before a paragraph's end sets the whole of it) and holds for the second.
    let aligned: &[(&str, f64)] = &[("HorzAlign", 1.0)];
    let s = shape(vec![chars("ab"), TextPart::Pp(1), chars("\ncd")], &[], &[(0, &[]), (1, aligned)]);
    let views = {
        let (mut c, mut p) =
            (Rows::of(&s.sheet, false, &runs::fixtures::no_palette, &mut 0), Rows::of(&s.sheet, true, &runs::fixtures::no_palette, &mut 0));
        runs::views(s.text.as_ref(), &mut c, &mut p, &mut 0).unwrap()
    };
    assert!(views.iter().all(|v| v.pp.as_deref().is_some_and(|p| p.key.contains("HorzAlign"))));
    // A text with no marker has row 0, and no style when row 0 has no cell.
    let plain = shape(vec![chars("ab")], &[(0, &[])], &[]);
    let views = {
        let (mut c, mut p) =
            (Rows::of(&plain.sheet, false, &runs::fixtures::no_palette, &mut 0), Rows::of(&plain.sheet, true, &runs::fixtures::no_palette, &mut 0));
        runs::views(plain.text.as_ref(), &mut c, &mut p, &mut 0).unwrap()
    };
    assert!(views[0].runs.is_empty() && views[0].pp.is_none());
}

#[test]
fn what_the_writer_does_not_write_is_refused_in_words() {
    let ok = shape(vec![chars("ab")], &[], &[]);
    let words = |new: Shape| text_edit(&ok, &new, &runs::fixtures::no_palette, &mut 0, &mut runs::fixtures::all_the_room()).unwrap_err();
    assert!(words(shape(vec![TextPart::Tp(0), chars("ab")], &[], &[])).contains("tab stop marker"));
    assert!(words(shape(vec![TextPart::Cp(0), chars("x")], &[(0, &[("Locale", 3.0)])], &[])).contains("no attribute of a text style"));
    assert!(words(shape(vec![TextPart::Pp(0), chars("x")], &[], &[(0, &[("Tabs", 3.0)])])).contains("no attribute of a paragraph style"));
    assert!(words(shape(vec![TextPart::Cp(0), chars("x")], &[(0, &[("Style", 300.0)])], &[])).contains("value its attribute cannot hold"));
    // A cell that holds a formula is written as the value it was worked out to: its formula rides in DiaCraft's data (`own::sheet_change`).
    let mut formula = shape(vec![TextPart::Cp(0), chars("x")], &[(0, &[("Size", 0.2)])], &[]);
    {
        let sheet = Arc::make_mut(&mut formula.sheet);
        let section = Arc::make_mut(sheet.sections.get_mut(0).unwrap());
        let row = Arc::make_mut(section.rows.get_mut(0).unwrap());
        row.cells.insert(CellName::new("Size"), Cell::read(Some("1/4"), Some("0.25"), None, None, &mut 1_000));
    }
    let edit = text_edit(&ok, &formula, &runs::fixtures::no_palette, &mut 0, &mut runs::fixtures::all_the_room()).unwrap().unwrap();
    assert!(edit.new[0].runs.iter().any(|r| r.props.as_ref().is_some_and(|p| p.key.contains("Size=0.25"))), "{edit:?}");
    // A text of more than 16 MiB, and of more paragraphs than a retext holds.
    let big = shape(vec![TextPart::Chars(Arc::from("x".repeat(MOST_EDITED_TEXT + 1)))], &[], &[]);
    assert!(text_edit(&ok, &big, &runs::fixtures::no_palette, &mut 0, &mut runs::fixtures::all_the_room()).unwrap_err().contains("16 MiB"));
    let lines = shape(vec![TextPart::Chars(Arc::from("\n".repeat(runs::MOST_PARAGRAPHS)))], &[], &[]);
    assert!(
        text_edit(&ok, &lines, &runs::fixtures::no_palette, &mut 0, &mut runs::fixtures::all_the_room())
            .unwrap_err()
            .contains("2,000,000 paragraphs")
    );
    // The cells a row's attributes are written from: bold, italic, underline, strike, size, colour.
    let cells: &[(&str, f64)] = &[("Style", 7.0), ("Size", 14.0 / 72.0), ("Strikethru", 1.0), ("DblUnderline", 0.0), ("Case", 1.0)];
    let rich = shape(vec![TextPart::Cp(0), chars("x")], &[(0, cells)], &[]);
    let (mut c, mut p) =
        (Rows::of(&rich.sheet, false, &runs::fixtures::no_palette, &mut 0), Rows::of(&rich.sheet, true, &runs::fixtures::no_palette, &mut 0));
    let views = runs::views(rich.text.as_ref(), &mut c, &mut p, &mut 0).unwrap();
    let props = views[0].runs[0].props.clone().unwrap();
    let attrs: Vec<(String, String)> = props
        .ops
        .iter()
        .map(|o| {
            (
                o.local.to_owned(),
                match &o.val {
                    Val::Text(t) => t.clone(),
                    other => format!("{other:?}"),
                },
            )
        })
        .collect();
    let get = |n: &str| attrs.iter().find(|(l, _)| l == n).map(|(_, v)| v.as_str());
    assert_eq!(get("font-weight"), Some("bold"));
    assert_eq!(get("font-style"), Some("italic"));
    assert_eq!(get("font-size"), Some("14pt"), "A size of 14 pt is written in points");
    assert_eq!(get("text-underline-style"), Some("solid"));
    assert_eq!(get("text-underline-type"), Some("single"));
    assert_eq!(get("text-line-through-style"), Some("solid"));
    assert_eq!(get("text-transform"), Some("uppercase"));
}

/// A text of `n` characters with the room for them asked for as `text_chars` asks it (one for each byte of raw text).
fn text_token(n: usize) -> Token {
    let mut chars: Vec<char> = Vec::new();
    chars.try_reserve_exact(n).expect("room");
    chars.extend(std::iter::repeat_n('a', n));
    Token::Text { span: (0, n), chars, reference: false }
}

/// A token is its own size, and a text or a field also the room its characters were asked for, four bytes each and the allocation's own.
#[test]
fn a_paragraph_s_tokens_hold_a_token_each_and_four_bytes_for_each_character_room_of_a_text_or_a_field() {
    let token = size_of::<Token>() as u64;
    assert_eq!(tokens_bytes(&[]), 0);
    for plain in [Token::SpanClose { end: 3 }, Token::Mark { bytes: (0, 4) }, Token::SpanOpen { style: None, at: 0 }] {
        assert_eq!(tokens_bytes(std::slice::from_ref(&plain)), token, "{plain:?} holds no characters");
    }
    let text = text_token(10);
    let Token::Text { chars, .. } = &text else { panic!("a text") };
    let room = chars.capacity() as u64;
    assert!(room >= 10);
    assert_eq!(tokens_bytes(std::slice::from_ref(&text)), token + room * 4 + ALLOCATION_BYTES);
    let field = Token::Field { bytes: (0, 9), chars: vec!['t'; 5], kind: "title" };
    let Token::Field { chars, .. } = &field else { panic!("a field") };
    let room_of_field = chars.capacity() as u64;
    assert_eq!(tokens_bytes(std::slice::from_ref(&field)), token + room_of_field * 4 + ALLOCATION_BYTES);
    // The sum of every token of a paragraph, and the room of a text asked for is what is held, not the characters it came to.
    let all = [text, Token::Mark { bytes: (0, 4) }, field, text_token(0)];
    let one = |t: &Token| tokens_bytes(std::slice::from_ref(t));
    assert_eq!(tokens_bytes(&all), all.iter().map(one).sum::<u64>());
    assert_eq!(one(&text_token(0)), token + ALLOCATION_BYTES, "an empty text still has its allocation counted");
    let wide = text_token(1000);
    assert!(one(&wide) >= token + 4000 + ALLOCATION_BYTES, "four bytes for each character of room");
}

/// A range that is not in the text, or a tag that is not text, is a fault and never an empty piece or a tag that holds nothing.
#[test]
fn a_range_that_is_not_in_the_text_is_a_fault_and_not_an_empty_piece() {
    // The characters a paragraph's text is read in, one place for each.
    let text = "aéb";
    let mut chars = text.char_indices().peekable();
    assert_eq!(take(text, &mut chars, 1).unwrap(), "a");
    assert_eq!(take(text, &mut chars, 1).unwrap(), "é");
    assert_eq!(take(text, &mut chars, 0).unwrap(), "", "no characters is an empty piece");
    assert_eq!(take(text, &mut chars, 5).unwrap(), "b", "past the end is what is left");
    assert_eq!(take(text, &mut chars, 1).unwrap(), "", "and then nothing");
    // A walk of the places of another text, which put the end inside a character of this one: no piece.
    let mut off = "aéb".char_indices().peekable();
    assert!(matches!(take("éaab", &mut off, 0), Ok("")), "an empty piece at a place that is a boundary");
    let mut off = "aéb".char_indices().peekable();
    off.next();
    assert!(matches!(take("éaab", &mut off, 1), Err(WriteError::Mismatch(_))), "a piece that ends inside a character");
    // A tag that is not text is a fault; one that is, is looked at.
    let wanted = |local: &str| local == "bookmark";
    assert_eq!(holds_tag(b"a<text:bookmark text:name=\"x\"/>b", "text", wanted).ok(), Some(true));
    assert_eq!(holds_tag(b"a<text:span>b</text:span>", "text", wanted).ok(), Some(false));
    assert_eq!(holds_tag(b"</text:bookmark>", "text", wanted).ok(), Some(false), "an end tag is no element");
    assert_eq!(holds_tag(b"<other:bookmark/>", "text", wanted).ok(), Some(false), "another namespace");
    assert_eq!(holds_tag(b"no tag at all", "text", wanted).ok(), Some(false));
    assert_eq!(holds_tag(b"<text:bookmark", "text", wanted).ok(), Some(false), "a tag that is not closed is left to the tokenizer");
    assert!(matches!(holds_tag(b"<text:book\xFFmark/>", "text", wanted), Err(WriteError::Mismatch(_))), "a tag that is not text");
    assert!(matches!(holds_tag(b"<text:bookmark/><text:\xFF/>", "text", wanted), Ok(true)), "found before the tag that is not text");
    assert!(matches!(holds_tag(b"<a/><\xFF>", "text", wanted), Err(WriteError::Mismatch(_))), "a bad tag after a good one");
}

/// A paragraph of `chars` with runs `(start, end, key)`; a key that is empty is a run with no row.
pub(super) fn paragraph(chars: &str, runs: &[(usize, usize, &str)]) -> View {
    let props = |key: &str| {
        (!key.is_empty()).then(|| {
            Arc::new(Props {
                key: key.to_owned(),
                ops: vec![Op { prop: 2, ns: Ns::Fo, local: "font-size", val: Val::Text("1pt".to_owned()) }],
                faces: Vec::new(),
                bullet: false,
                list: None,
                parts: Vec::new(),
            })
        })
    };
    View {
        chars: chars.to_owned(),
        runs: runs.iter().map(|(start, end, key)| runs::Run { start: *start, end: *end, props: props(key) }).collect(),
        ..View::default()
    }
}

fn token(style: Option<&str>) -> Token {
    Token::SpanOpen { style: style.map(str::to_owned), at: 0 }
}

fn chars_token(n: usize) -> Token {
    Token::Text { span: (0, 0), chars: vec!['x'; n], reference: false }
}

#[test]
fn the_style_of_each_run_is_the_style_of_the_one_span_it_lies_in_and_nothing_for_any_other_run() {
    let run = |start, end| runs::Run { start, end, props: None };
    let close = Token::SpanClose { end: 0 };
    // `a` outside any span, `bc` in a span of T1, `de` in a span of T2 inside one of T3 (two spans: no style).
    let tokens = vec![
        chars_token(1),
        token(Some("T1")),
        chars_token(2),
        close.clone(),
        token(Some("T3")),
        token(Some("T2")),
        chars_token(2),
        close.clone(),
        close,
    ];
    let runs = [run(0, 1), run(1, 3), run(3, 5)];
    assert_eq!(names_of(&tokens, &runs), [None, Some("T1".to_owned()), None], "outside, in one span, in two spans");
    // Across two spans, across a span and the text before it, across the whole, and two runs in one span.
    assert_eq!(names_of(&tokens, &[run(0, 3), run(3, 5)]), [None, None]);
    assert_eq!(names_of(&tokens, &[run(0, 1), run(1, 5)]), [None, None]);
    assert_eq!(names_of(&tokens, &[run(0, 5)]), [None]);
    let two = [run(0, 1), run(1, 2), run(2, 3), run(3, 5)];
    assert_eq!(names_of(&tokens, &two), [None, Some("T1".to_owned()), Some("T1".to_owned()), None]);
    // Runs that are not in order are found as they would be by looking at every segment.
    let unordered = [run(3, 5), run(0, 1), run(1, 3), run(1, 2), run(3, 5)];
    assert_eq!(names_of(&tokens, &unordered), [None, None, Some("T1".to_owned()), Some("T1".to_owned()), None]);
    // A text whose characters are not the runs' end: none is given a style.
    assert!(names_of(&tokens, &[run(0, 4)]).is_empty());
    assert!(names_of(&[], &[]).is_empty());
    // A span that names no style gives none.
    let tokens = vec![token(None), chars_token(2), Token::SpanClose { end: 0 }];
    assert_eq!(names_of(&tokens, &[run(0, 2)]), [None]);
}

/// The style of each run, the steps not asked for.
fn names_of(tokens: &[Token], runs: &[runs::Run]) -> Vec<Option<String>> {
    run_style_names(tokens, runs, &mut 0).unwrap_or_default()
}

/// A paragraph of `n` one-character spans, alternately of `T0` and `T1`, and a run for each: the style of each run is the span's, in work that is a step or two for
/// each run and each segment, **whatever the number of them** (a pass over every segment for each run was `n` times `n`).
#[test]
fn the_style_of_each_run_of_n_and_4n_spans_is_found_in_steps_that_grow_with_n() {
    let steps_of = |n: usize| {
        let mut tokens: Vec<Token> = Vec::new();
        for k in 0..n {
            tokens.push(token(Some(if k % 2 == 0 { "T0" } else { "T1" })));
            tokens.push(chars_token(1));
            tokens.push(Token::SpanClose { end: 0 });
        }
        let runs: Vec<runs::Run> = (0..n).map(|k| runs::Run { start: k, end: k + 1, props: None }).collect();
        let mut steps = 0u64;
        let names = run_style_names(&tokens, &runs, &mut steps).unwrap_or_default();
        assert_eq!(names.len(), n);
        assert!(names.iter().enumerate().all(|(k, name)| name.as_deref() == Some(if k % 2 == 0 { "T0" } else { "T1" })));
        steps
    };
    let (small, large) = (steps_of(500), steps_of(2_000));
    // A step for each run's segment, and one for each segment passed over: two for each run at most.
    assert!((500..=2 * 500 + 2).contains(&small), "{small}");
    assert!((2_000..=2 * 2_000 + 2).contains(&large), "{large}");
    // Two runs that begin at one place are not a step back: the segment the first one stopped at is the second one's, and nothing is walked again (a step for the
    // segment passed over and a step for each looked at: 1 + 1 + 1 + 1).
    let tokens = vec![token(Some("T0")), chars_token(1), Token::SpanClose { end: 0 }, token(Some("T1")), chars_token(1), Token::SpanClose { end: 0 }];
    let runs =
        [runs::Run { start: 0, end: 1, props: None }, runs::Run { start: 1, end: 2, props: None }, runs::Run { start: 1, end: 2, props: None }];
    let mut steps = 0u64;
    assert_eq!(run_style_names(&tokens, &runs, &mut steps).ok(), Some(vec![Some("T0".to_owned()), Some("T1".to_owned()), Some("T1".to_owned())]));
    assert_eq!(steps, 4);
    // Runs that are not in order are looked for from the front again, and cost what that costs, the answer the same.
    let tokens = vec![token(Some("T0")), chars_token(2), Token::SpanClose { end: 0 }];
    let runs =
        [runs::Run { start: 1, end: 2, props: None }, runs::Run { start: 0, end: 1, props: None }, runs::Run { start: 1, end: 2, props: None }];
    assert_eq!(names_of(&tokens, &[runs[0].clone(), runs[1].clone(), runs[2].clone()]), vec![Some("T0".to_owned()); 3]);
}

/// The reuse of a style by the row it was made for: the first style a row has, and no row that writes nothing.
#[test]
fn the_style_a_row_has_is_the_first_one_a_span_names_for_it() {
    let run = |start, end, key: &str| paragraph("", &[(start, end, key)]).runs.remove(0);
    let runs = [run(0, 1, "a"), run(1, 2, "a"), run(2, 3, "b"), run(3, 4, "")];
    let names = [Some("T1".to_owned()), Some("T2".to_owned()), None, Some("T4".to_owned())];
    let mut reuse = HashMap::new();
    reuse_from(&runs, &names, &mut reuse);
    let mut got: Vec<_> = reuse.into_iter().collect();
    got.sort();
    assert_eq!(
        got,
        [("a".to_owned(), "T1".to_owned())],
        "the first of a row's, none for a run with no span's style, none for a row that writes nothing"
    );
}

/// The edit in the markup of a text whose line break at the end the data says (`was_in_data`), or did not say.
fn in_markup(old: &Shape, new: &Shape, was_in_data: bool) -> Option<TextEdit> {
    text_edit_in_markup(old, new, &runs::fixtures::no_palette, (&mut 0, &mut runs::fixtures::all_the_room()), was_in_data).unwrap()
}

#[test]
fn the_markup_has_no_paragraph_for_a_line_break_typed_at_the_end_and_the_data_says_it() {
    let of = |s: &str| shape(vec![chars(s)], &[], &[]);
    // Typed after the words: every paragraph is kept, and the data changes alone.
    let edit = in_markup(&of("a"), &of("a\n"), false).unwrap();
    assert_eq!((edit.steps.as_slice(), edit.in_data), ([Step::Keep { old: 0, new: 0 }].as_slice(), true));
    assert!(edit.written().is_empty() && !edit.holds_text());
    // A second one is the empty line that is seen.
    let edit = in_markup(&of("a\n"), &of("a\n\n"), true).unwrap();
    assert_eq!((edit.steps.as_slice(), edit.in_data), ([Step::Keep { old: 0, new: 0 }, Step::Insert { new: 1 }].as_slice(), true));
    // Taken away again; and no edit of the same text, said as it was.
    let edit = in_markup(&of("a\n"), &of("a"), true).unwrap();
    assert_eq!((edit.steps.as_slice(), edit.in_data), ([Step::Keep { old: 0, new: 0 }].as_slice(), false));
    assert!(in_markup(&of("a\n"), &of("a\n"), true).is_none());
    // Words typed into a text that the data says the end of.
    let edit = in_markup(&of("a\n"), &of("b\n"), true).unwrap();
    assert_eq!((edit.written(), edit.in_data), (vec![(0, "b".to_owned())], true));
}

#[test]
fn an_empty_last_paragraph_of_the_file_a_line_with_a_look_of_its_own_and_a_text_of_no_character_are_not_left_out() {
    let of = |s: &str| shape(vec![chars(s)], &[], &[]);
    // The file has the paragraph: another program draws a line there, which stays.
    let edit = in_markup(&of("a\n"), &of("b\n"), false).unwrap();
    assert_eq!((edit.steps.as_slice(), edit.in_data), ([Step::Edit { old: 0, new: 0 }, Step::Keep { old: 1, new: 1 }].as_slice(), false));
    // The line after the last line break has a paragraph row of its own.
    let rows: &[(u32, &[(&str, f64)])] = &[(0, &[]), (1, &[("HorzAlign", 2.0)])];
    let own = shape(vec![TextPart::Pp(0), chars("a\n"), TextPart::Pp(1)], &[], rows);
    let edit = in_markup(&shape(vec![TextPart::Pp(0), chars("a")], &[], rows), &own, false).unwrap();
    assert!(!edit.in_data && edit.new.len() == 2);
    // Nothing but a line break: two empty paragraphs, which no character tells apart from one.
    let edit = in_markup(&of("a"), &of("\n"), false).unwrap();
    assert!(!edit.in_data && edit.new.len() == 2);
}
