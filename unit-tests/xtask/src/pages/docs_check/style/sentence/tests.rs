use super::*;
use crate::pages::docs_check::style::inline;
use crate::pages::docs_check::style::rules::{Rule, page_findings};

/// The sentence lengths of a piece of Markdown, as the rules count them.
fn split(markdown: &str) -> Vec<usize> {
    lengths(&inline::clean_keeping_code(markdown))
}

#[test]
fn a_code_span_after_a_full_stop_starts_a_sentence() {
    for end in ['.', '!', '?'] {
        assert_eq!(split(&format!("It ends here{end} `code` starts the next one.")), [3, 5], "{end}");
    }
    for span in ["`code`", "`dash::SNAP_MAX_PX`", "`` `code` ``", "` code `", "[`code`](page.md)", "**`code`**"] {
        assert_eq!(split(&format!("It ends here. {span} starts the next one.")), [3, 5], "{span}");
    }
    // A span that begins with a mark no sentence begins with, and a span after a bold lead.
    assert_eq!(split("It ends here. `,` parts the next one."), [3, 4]);
    assert_eq!(split("**The count.** `code` starts the next one."), [2, 5]);
}

#[test]
fn the_reported_bullet_is_two_sentences() {
    let page = "- On screen, a thin straight run along the pixel grid is drawn on the middles of pixels, so it shows full colour \
                on whole pixels. `dash::SNAP_MAX_PX` gives the weight it applies to and the measurements behind it, and every \
                export keeps the drawing's place.\n";
    let long: Vec<String> = page_findings("docs/architecture.md", page).into_iter().filter(|f| f.rule == Rule::Sentence).map(|f| f.detail).collect();
    assert!(long.is_empty(), "{long:?}");
}

#[test]
fn a_full_stop_inside_a_code_span_takes_no_span_for_a_new_sentence() {
    for text in ["Type `a.` `b` to go on.", "Type `a.` then go on.", "Type `a. b` to go on.", "The `.` `,` keys move."] {
        assert_eq!(split(text).len(), 1, "{text}");
    }
}

#[test]
fn a_full_stop_inside_a_code_span_before_a_capital_or_digit_ends_nothing() {
    for text in ["Type `a. B` to go on.", "Type `a. 5` to go on.", "Type `a. B and c. D` to go on."] {
        assert_eq!(split(text).len(), 1, "{text}");
    }
}

#[test]
fn an_abbreviation_before_a_code_span_ends_nothing() {
    for joint in ["e.g. `word`", "i.e. `word`", "etc. `word`", "vs. `word`", "No. `5`", "Dr. `word`"] {
        let text = format!("Read one {joint} and go on.");
        assert_eq!(split(&text).len(), 1, "{text}");
    }
}

#[test]
fn a_backtick_that_closes_no_span_starts_no_sentence() {
    for text in ["It ends here. ` and goes on.", "It ends here. `` and goes on`.", "It ends here.` and goes on."] {
        assert_eq!(split(text).len(), 1, "{text}");
    }
}

#[test]
fn a_code_span_that_holds_only_a_tag_starts_a_sentence() {
    // A tag inside a code span is part of the span, so the span keeps its word.
    assert_eq!(split("It ends here. `<svg>` starts the next one."), [3, 5]);
    assert_eq!(split("It ends here. `<svg>`, `<g>` and more."), [3, 4]);
    // A full stop inside the span before it still ends nothing.
    assert_eq!(split("Type `a.` `<x>` on.").len(), 1);
}
