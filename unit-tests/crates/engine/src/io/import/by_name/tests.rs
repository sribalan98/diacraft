use super::*;

const DOT: u64 = diacraft_dot::MAX_FILE_BYTES as u64;

/// The start of a legacy XML drawing.
const LEGACY: &[u8] = b"<VisioDocument><Pages>"; // brand-ok: the root element the format defines

#[test]
fn only_a_file_past_the_most_of_its_names_reader_is_looked_at_first() {
    assert_eq!(probe_length("a.gv", DOT), 0);
    assert!((1..=64 * 1024).contains(&probe_length("a.gv", DOT + 1)));
    for name in ["a.vdx", "a.VSX", "b/a.vtx"] {
        assert_eq!(probe_length(name, MAX_LEGACY_BYTES), 0);
        assert!((1..=64 * 1024).contains(&probe_length(name, MAX_LEGACY_BYTES + 1)));
    }
    assert_eq!(probe_length("a.vsdx", u64::MAX), 0);
    assert_eq!(file_limit("a.vsdx", b"digraph { a -> b }"), None);
}

#[test]
fn the_first_bytes_choose_the_most_of_the_reader_that_takes_the_file() {
    let limit = |head: &[u8]| file_limit("plan.DOT", head);
    assert_eq!(limit(b"digraph { a -> b }"), Some(DOT));
    assert_eq!(limit(b""), Some(DOT));
    assert_eq!(limit(b"PK\x03\x04"), None);
    assert_eq!(limit(b"\x1f\x8b"), Some(MAX_SVG_PICTURE_BYTES));
    assert_eq!(limit(br#"<svg width="20" height="20">"#), Some(MAX_SVG_PICTURE_BYTES));
    assert_eq!(limit(br#"<svg content="a diagram">"#), Some(MAX_DIAGRAM_BYTES));
    assert_eq!(limit(br#"<svg width="20" content=""#), Some(MAX_DIAGRAM_BYTES), "the tag is not whole");
    assert_eq!(limit(b"<mxfile>"), Some(MAX_DIAGRAM_BYTES));
    assert_eq!(limit(LEGACY), Some(MAX_LEGACY_BYTES), "its root tells it under any name");
}

/// A legacy XML drawing has the most of its reader by its name, and a drawing of another format under that name has its own reader's.
#[test]
fn a_file_named_as_a_legacy_xml_drawing_has_the_most_of_the_reader_that_takes_it() {
    for name in ["plan.vdx", "plan.vsx", "plan.VTX"] {
        for head in [LEGACY, b"", b"digraph { a -> b }", b"<other>"] {
            assert_eq!(file_limit(name, head), Some(MAX_LEGACY_BYTES), "{name}");
        }
        assert_eq!(file_limit(name, b"PK\x03\x04"), None, "a package has the most of any drawing");
        assert_eq!(file_limit(name, b"<mxfile>"), Some(MAX_DIAGRAM_BYTES));
        assert_eq!(file_limit(name, br#"<svg width="20">"#), Some(MAX_SVG_PICTURE_BYTES));
    }
}

/// Whatever a file starts with, the answer is the most of one of the readers.
#[test]
#[expect(clippy::cast_possible_truncation, reason = "the noise's random byte is the top eight bits of the seeded xorshift")]
fn any_first_bytes_give_the_most_of_some_reader() {
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    let starts: [&[u8]; 10] = [
        LEGACY,
        b"",
        b"PK",
        b"\x1f\x8b\x08",
        b"<svg ",
        b"<?xml version=\"1.0\"?><",
        b"<mxfile ",
        b"\x89PNG\r\n\x1a\n",
        b"<!DOCTYPE svg [",
        b"\xff\xfe<\0",
    ];
    for round in 0..4_000_usize {
        let mut head = starts[round % starts.len()].to_vec();
        for _ in 0..round % 60 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            head.push((state >> 32) as u8);
        }
        let limit = file_limit("a.gv", &head);
        let known = [None, Some(DOT), Some(MAX_LEGACY_BYTES), Some(MAX_SVG_PICTURE_BYTES), Some(MAX_DIAGRAM_BYTES)];
        assert!(known.contains(&limit), "{head:?}: {limit:?}");
    }
}
