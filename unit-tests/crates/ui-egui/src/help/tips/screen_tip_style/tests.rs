use super::*;

#[test]
fn the_style_words_are_read_back() {
    for style in ScreenTipStyle::ALL {
        assert_eq!(ScreenTipStyle::from_word(style.word()), Some(style));
    }
    assert_eq!(ScreenTipStyle::from_word("loud"), None);
}
