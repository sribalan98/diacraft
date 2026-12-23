use std::ops::ControlFlow;

use super::{MAX_WORD_CHARS, Word, each_word};

#[test]
fn a_word_of_a_million_letters_is_one_word_that_is_not_given_and_costs_no_memory() {
    let text = format!("start {} end", "z".repeat(1_000_000));
    let mut seen = Vec::new();
    let _ = each_word::<()>(&text, |w| {
        seen.push(match w {
            Word::Fits(w) => w.to_owned(),
            Word::TooLong => "<too long>".to_owned(),
        });
        ControlFlow::Continue(())
    });
    assert_eq!(seen, ["start", "<too long>", "end"]);
    // A word of exactly the most is given, whole.
    let exact = "q".repeat(MAX_WORD_CHARS);
    let mut got = None;
    let _ = each_word::<()>(&exact, |w| {
        if let Word::Fits(w) = w {
            got = Some(w.len());
        }
        ControlFlow::Continue(())
    });
    assert_eq!(got, Some(MAX_WORD_CHARS));
}
