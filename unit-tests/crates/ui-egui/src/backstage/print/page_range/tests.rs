use super::*;

#[test]
fn page_range_words_round_trip() {
    for r in PageRange::ALL {
        assert_eq!(PageRange::from_word(r.word()), Some(r));
    }
    assert_eq!(PageRange::from_word("VIEW"), Some(PageRange::View));
    assert_eq!(PageRange::from_word("some"), None);
}
