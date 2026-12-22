use super::cut;

#[test]
fn a_cut_is_at_a_character() {
    assert_eq!(cut("abcdef", 3), "abc");
    assert_eq!(cut("éé", 3), "é", "a character is not cut in two");
    assert_eq!(cut("é", 1), "");
    assert_eq!(cut("abc", 10), "abc");
}
