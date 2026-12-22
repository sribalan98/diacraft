use std::io::BufReader;

use super::{Next, read_line, skip_line};

#[test]
fn a_line_as_long_as_the_limit_is_taken_whether_lf_or_crlf_ends_it() {
    for ending in ["\n", "\r\n"] {
        let text = format!("abcd{ending}next\n");
        let mut input = text.as_bytes();
        let mut line = Vec::new();
        for wanted in ["abcd", "next"] {
            assert!(matches!(read_line(&mut input, &mut line, 4).unwrap(), Next::Line { ended: true }), "ended by {ending:?}");
            assert_eq!(line, wanted.as_bytes(), "ended by {ending:?}");
        }
        assert!(matches!(read_line(&mut input, &mut line, 4).unwrap(), Next::End), "ended by {ending:?}");
    }
}

#[test]
fn a_line_the_end_of_the_input_cuts_off_is_given_as_one_not_ended() {
    let mut input = &b"abcd"[..];
    let mut line = Vec::new();
    assert!(matches!(read_line(&mut input, &mut line, 4).unwrap(), Next::Line { ended: false }));
    assert_eq!(line, b"abcd");
}

/// Over the limit, the rest of the line is unread only when the limit, and not the input or the line's end, stopped the read.
#[test]
fn a_line_over_the_limit_says_whether_its_end_is_still_unread() {
    for (text, unread) in [("abcde\n", false), ("abcde\r\n", false), ("abcde", false), ("abcdefghij\n", true)] {
        let mut input = text.as_bytes();
        let mut line = Vec::new();
        match read_line(&mut input, &mut line, 4).unwrap() {
            Next::TooLong { rest_unread } => assert_eq!(rest_unread, unread, "{text:?}"),
            Next::End | Next::Line { .. } => panic!("{text:?} is over the limit"),
        }
    }
}

#[test]
fn skipping_drops_the_rest_of_a_line_and_no_more() {
    // A buffer of two bytes: the skip reads the line a piece at a time.
    let mut input = BufReader::with_capacity(2, &b"the rest of a line\nnext\n"[..]);
    skip_line(&mut input).unwrap();
    let mut line = Vec::new();
    assert!(matches!(read_line(&mut input, &mut line, 8).unwrap(), Next::Line { ended: true }));
    assert_eq!(line, b"next");
    let mut cut_off = BufReader::with_capacity(2, &b"no end"[..]);
    skip_line(&mut cut_off).unwrap();
    assert!(matches!(read_line(&mut cut_off, &mut line, 8).unwrap(), Next::End));
}
