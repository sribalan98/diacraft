use super::*;

use diacraft_engine::draw::alt_text::Part;

pub(super) fn part(text: &str, length: usize) -> Part {
    Part { text: text.to_owned(), length, from: diacraft_engine::doc::alt_text::Where::Own, formula: None, protected: false }
}

#[test]
fn only_a_text_that_was_changed_is_sent_and_a_page_with_nothing_changed_sends_nothing() {
    let mut alt = Alt { title: Text::of(&part("Plant", 5)), description: Text::of(&part("", 0)), focus_title: false };
    assert!(alt.command(3).is_none());
    alt.description.shown = "Line one\r\nLine two".to_owned();
    assert_eq!(alt.command(3), Some(json!({"page": 3, "description": "Line one\nLine two"})));
    alt.title.shown = "A\nB".to_owned();
    assert_eq!(alt.command(3), Some(json!({"page": 3, "title": "A B", "description": "Line one\nLine two"})));
    alt.title.shown = "Plant".to_owned();
    alt.description.shown.clear();
    assert!(alt.command(3).is_none(), "typed back to what it was");
}
