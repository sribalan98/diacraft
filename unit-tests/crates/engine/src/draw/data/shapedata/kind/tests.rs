use super::*;

#[test]
fn the_eight_types_have_their_numbers_and_words() {
    for (n, kind) in Kind::ALL.into_iter().enumerate() {
        assert_eq!(usize::from(kind.code()), n);
        assert_eq!(Kind::from_code(n as i64), Some(kind));
        assert_eq!(Kind::from_word(kind.word()), Some(kind));
        assert_eq!(Kind::from_word(&kind.label().to_uppercase()), Some(kind), "the dialog's label, in any case");
    }
    assert_eq!(Kind::from_code(8), None);
    assert_eq!(Kind::from_code(-1), None);
}
