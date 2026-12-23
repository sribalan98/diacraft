use super::*;

#[test]
fn letters_and_pixels_past_the_most_of_a_call_are_refused_with_their_count() {
    let words = |budget: Budget| budget.check().unwrap_err().message;
    assert!(Budget { letters: 100_000, pixels: MAX_PIXELS, ..Budget::default() }.check().is_ok());
    assert!(words(Budget { letters: 100_001, ..Budget::default() }).contains("100001 characters of text"));
    assert!(words(Budget { pixels: MAX_PIXELS + 1, ..Budget::default() }).contains("pixels of pictures"));
}
