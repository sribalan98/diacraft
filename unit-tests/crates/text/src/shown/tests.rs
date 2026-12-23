use std::sync::Arc;

use super::*;
use crate::{CharFormat, ParaFormat};

fn run(text: &str, case: u8) -> Run {
    Run::new(text, Arc::new(CharFormat { case, ..CharFormat::default() }), Arc::new(ParaFormat::default()))
}

#[test]
fn the_text_is_in_capitals_where_case_says_so() {
    let shown = ShownText::new(&[run("stra\u{df}e ", 1), run("and more", 0)]);
    assert_eq!(shown.of(0..7), "STRASSE ");
    assert_eq!(shown.of(5..6), "E", "one character may draw two");
    assert_eq!(shown.of(7..15), "and more");
    let words = ShownText::new(&[run("he", 2), run("llo there", 2)]);
    assert_eq!(words.of(0..11), "Hello There", "a word runs on from one run into the next");
}

#[test]
fn every_break_is_a_line_feed_and_what_draws_nothing_is_left_out() {
    let shown = ShownText::new(&[run("a\u{2028}b\r\nc\u{ad}d\te", 0)]);
    assert_eq!(shown.of(0..10), "a\nb\ncd\te");
    assert_eq!(shown.of(2..4), "b", "the carriage return draws nothing");
}

#[test]
fn characters_past_the_text_are_none() {
    let shown = ShownText::new(&[run("ab", 0)]);
    assert_eq!(shown.of(1..9), "b");
    assert_eq!(shown.of(7..9), "");
    #[expect(clippy::reversed_empty_ranges, reason = "a hostile range")]
    {
        assert_eq!(shown.of(2..1), "");
    }
    assert_eq!(ShownText::new(&[]).of(0..1), "");
}
