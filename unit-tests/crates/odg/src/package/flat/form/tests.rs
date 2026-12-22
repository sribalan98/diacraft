use super::super::*;

#[test]
fn the_form_is_told_by_the_first_bytes() {
    assert_eq!(Form::of(b"PK\x03\x04rest"), Form::Package);
    assert_eq!(Form::of(b"  \n<?xml version=\"1.0\"?><a/>"), Form::Flat);
    assert_eq!(Form::of(b"\xEF\xBB\xBF<a/>"), Form::Flat);
    assert_eq!(Form::of(b"\xFF\xFE<\0a\0/\0>\0"), Form::Flat);
    assert_eq!(Form::of(b"<\0?\0"), Form::Flat);
    assert_eq!(Form::of(b"not a file"), Form::Package);
    assert_eq!(Form::of(b""), Form::Package);
    // White space up to the head's end is no XML there; one byte less and the `<` is within the head.
    assert_eq!(Form::of(&[vec![b' '; HEAD_BYTES], b"<a/>".to_vec()].concat()), Form::Package);
    assert_eq!(Form::of(&[vec![b' '; HEAD_BYTES - 1], b"<a/>".to_vec()].concat()), Form::Flat);
    // The byte-order mark is not counted as white space, and not part of the window of the head's first byte.
    assert_eq!(Form::of(&[b"\xEF\xBB\xBF".to_vec(), vec![b'\n'; 10], b"<a/>".to_vec()].concat()), Form::Flat);
    assert_eq!(Form::of(b"\xEF\xBB\xBFx<a/>"), Form::Package);
}
