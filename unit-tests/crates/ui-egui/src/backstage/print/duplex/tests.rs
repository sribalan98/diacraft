use super::*;

#[test]
fn two_sided_words_round_trip() {
    for d in Duplex::ALL {
        assert_eq!(Duplex::from_word(d.word()), Some(d));
    }
    assert_eq!(Duplex::from_word("LONG"), Some(Duplex::LongEdge));
    assert_eq!(Duplex::from_word("both"), None);
}
