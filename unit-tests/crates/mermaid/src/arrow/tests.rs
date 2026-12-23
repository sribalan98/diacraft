use super::{Mark, Opening, Stroke, agree, find_closing, opening};

const TABLE: &str = include_str!("tests.tsv");

fn whole(text: &str) -> (Stroke, Option<Mark>, Option<Mark>, usize) {
    match opening(text.as_bytes()) {
        Some((Opening::Whole { stroke, begin, end }, length)) => (stroke, begin, end, length),
        other => panic!("{text}: {other:?}"),
    }
}

fn stroke(name: &str) -> Stroke {
    match name {
        "Normal" => Stroke::Normal,
        "Thick" => Stroke::Thick,
        "Dotted" => Stroke::Dotted,
        "Invisible" => Stroke::Invisible,
        other => panic!("unknown stroke {other:?}"),
    }
}

fn mark(name: &str) -> Option<Mark> {
    match name {
        "" => None,
        "Point" => Some(Mark::Point),
        "Circle" => Some(Mark::Circle),
        "Cross" => Some(Mark::Cross),
        other => panic!("unknown mark {other:?}"),
    }
}

#[test]
fn a_whole_link_has_its_stroke_and_its_marks_whatever_its_length() {
    for row in diacraft_testkit_base::tsv::rows(TABLE).iter().filter(|row| row.get("case") == "whole") {
        let text = row.get("text");
        let (line, begin, end) = (stroke(row.get("stroke")), mark(row.get("begin")), mark(row.get("end")));
        assert_eq!(whole(text), (line, begin, end, text.len()), "{text}");
        assert_eq!(whole(&format!("{text} B")), (line, begin, end, text.len()), "{text}, with a node after it");
    }
}

#[test]
fn a_letter_right_after_three_dashes_is_a_mark_and_after_a_blank_a_node() {
    assert_eq!(whole("---oB"), (Stroke::Normal, None, Some(Mark::Circle), 4));
    assert_eq!(whole("---xB"), (Stroke::Normal, None, Some(Mark::Cross), 4));
    assert_eq!(whole("--- oB"), (Stroke::Normal, None, None, 3));
}

#[test]
fn two_of_a_line_and_anything_else_start_a_text() {
    for row in diacraft_testkit_base::tsv::rows(TABLE).iter().filter(|row| row.get("case") == "before") {
        let text = row.get("text");
        let (line, begin) = (stroke(row.get("stroke")), mark(row.get("begin")));
        assert_eq!(opening(text.as_bytes()), Some((Opening::BeforeText { stroke: line, begin }, 2 + usize::from(begin.is_some()))), "{text}");
    }
}

#[test]
fn what_is_no_link_is_none() {
    for text in ["", "-", "->", "->>", "- -", "=", "=>", "~~", "~", "<", "<-", "<a", "o", "x", "oa", ">--", "B", "&", "é--"] {
        assert_eq!(opening(text.as_bytes()), None, "{text}");
    }
}

#[test]
fn a_mark_where_a_link_begins_goes_with_the_same_one_at_its_end() {
    let marks = [None, Some(Mark::Point), Some(Mark::Circle), Some(Mark::Cross)];
    for begin in marks {
        for end in marks {
            assert_eq!(agree(begin, end), begin.is_none() || begin == end);
        }
    }
}

#[test]
fn the_text_of_a_link_ends_at_the_next_part_of_the_same_stroke() {
    for row in diacraft_testkit_base::tsv::rows(TABLE).iter().filter(|row| row.get("case") == "closing") {
        let text = row.get("text");
        let line = stroke(row.get("stroke"));
        let place = usize::try_from(row.i64("place")).unwrap();
        let end = (mark(row.get("end")), usize::try_from(row.i64("length")).unwrap());
        assert_eq!(find_closing(text, line), Some((place, end)), "{text}");
    }
}

#[test]
fn a_text_with_no_end_on_its_line_is_none() {
    for text in ["yes", "yes -- B", "yes\n--> B", "say \"no\" --> B", "yes ==> B"] {
        assert_eq!(find_closing(text, Stroke::Normal), None, "{text}");
    }
    let dots = "x".to_owned() + &".".repeat(200_000);
    assert_eq!(find_closing(&dots, Stroke::Dotted), None, "a run of dots is passed at once");
}
