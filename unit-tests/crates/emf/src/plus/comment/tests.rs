use super::*;
use crate::plus::pty;

#[test]
fn records_go_on_in_the_next_comment_at_a_record_s_end() {
    let mut out = Out::new(1 << 20);
    let mut c = Comment::new();
    let big = vec![0u8; 40_000];
    assert!(c.record(&mut out, pty::OBJECT, 0x0300, &big));
    assert_eq!(out.records(), 0, "held");
    assert!(c.record(&mut out, pty::OBJECT, 0x0300, &big));
    assert_eq!(out.records(), 1, "the first comment written when the second record would pass the cap");
    assert!(c.flush(&mut out));
    assert_eq!(out.records(), 2);
    assert_eq!(out.len(), 2 * (COMMENT_HEAD + RECORD_HEAD + 40_000));
}
