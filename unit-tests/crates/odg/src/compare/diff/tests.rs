use super::*;

#[test]
fn a_name_is_cut_at_the_end_of_a_character() {
    // Three-byte characters after a three-byte prefix: byte 128 falls inside one, so the cut is at 126.
    let name = format!("xy:{}", "\u{3042}".repeat(50));
    let cut_name = cut(&name, 128);
    assert_eq!(cut_name.len(), 126 + '…'.len_utf8());
    assert!(cut_name.ends_with('…') && name.starts_with(cut_name.trim_end_matches('…')));
    // After a one-byte prefix the characters end at 4, 7, ... 127: the cut is at 127.
    let odd = format!("x{}", "\u{3042}".repeat(50));
    assert_eq!(cut(&odd, 128).len(), 127 + '…'.len_utf8());
    assert_eq!(cut("short", 128), "short");
    assert_eq!(cut(&"a".repeat(129), 128), format!("{}…", "a".repeat(128)));
}
