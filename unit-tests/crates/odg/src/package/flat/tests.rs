use super::*;

pub(super) const O: &str = "urn:oasis:names:tc:opendocument:xmlns:office:1.0";

pub(super) fn doc(root: &str) -> String {
    format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n{root}<office:body/></office:document>")
}

#[test]
fn the_root_is_found_by_its_uri_whatever_its_prefix() {
    let plain = doc(&format!("<office:document xmlns:office=\"{O}\" office:mimetype=\"application/vnd.oasis.opendocument.graphics\">"));
    let h = head(plain.as_bytes()).expect("a root");
    assert_eq!(h.claim, Claim::Drawing);
    assert_eq!(h.prefix(), "office");
    let other = format!("<o:document xmlns:o=\"{O}\" o:mimetype=\"application/vnd.oasis.opendocument.graphics-template\">");
    assert_eq!(head(doc(&other).as_bytes()).map(|h| h.claim), Some(Claim::Template));
    // A prefix that merely looks like the office one, with another URI.
    let wrong = "<office:document xmlns:office=\"urn:x\" office:mimetype=\"application/vnd.oasis.opendocument.graphics\">";
    assert!(head(doc(wrong).as_bytes()).is_none());
    // The default namespace.
    let default = format!("<document xmlns=\"{O}\" xmlns:o=\"{O}\" o:mimetype=\"application/vnd.oasis.opendocument.graphics\">");
    let h = head(doc(&default).as_bytes()).expect("a default-namespace root");
    assert_eq!((&h.claim, h.prefix(), h.attr_prefix.as_deref()), (&Claim::Drawing, "", Some("o")));
}

#[test]
fn nothing_that_is_no_start_tag_before_the_root_is_passed() {
    let root = format!("<office:document xmlns:office=\"{O}\">");
    for text in [
        format!("<!DOCTYPE x>{root}"),
        format!("<!-- c --><!DOCTYPE x>{root}"),
        format!("<![CDATA[x]]>{root}"),
        format!("text{root}"),
        "<?xml version=\"1.0\"?>".to_owned(),
        "<?xml".to_owned(),
        "<!-- unended".to_owned(),
        "<".to_owned(),
        String::new(),
    ] {
        assert!(head(text.as_bytes()).is_none(), "{text}");
    }
    // Comments and instructions are passed, and a `>` inside a value does not end the tag.
    let text = format!("<?xml version=\"1.0\"?><!-- a -->\n<?pi x?><office:document xmlns:office=\"{O}\" x=\">\" office:mimetype=\"m\">");
    assert!(head(text.as_bytes()).is_some());
}

#[test]
fn what_follows_the_angle_bracket_must_begin_a_name() {
    let root = |first: &str| format!("<{first}:document xmlns:{first}=\"{O}\"></{first}:document>");
    // A letter and an underscore begin a name; a digit, a hyphen, a dot, a space, a slash and a quote do not.
    for ok in ["o", "_o", "Zo"] {
        assert!(head(root(ok).as_bytes()).is_some(), "{ok}");
    }
    for bad in ["1o", "-o", ".o", " o", "/o", "\"o"] {
        let text = format!("<{bad}:document xmlns:{bad}=\"{O}\"></{bad}:document>");
        assert!(head(text.as_bytes()).is_none(), "{bad}");
    }
}

#[test]
fn the_start_tag_ends_within_the_head_at_the_byte_and_not_one_after() {
    let tag = |len: usize| {
        // A root start tag of exactly `len` bytes (its `>` at index `len - 1`): the name and a declaration, padded with an attribute.
        let open = format!("<office:document xmlns:office=\"{O}\" x=\"");
        let pad = len - open.len() - 2;
        format!("{open}{}\">", "a".repeat(pad))
    };
    assert!(head(tag(HEAD_BYTES).as_bytes()).is_some(), "the `>` is the last byte of the head");
    assert!(head(tag(HEAD_BYTES + 1).as_bytes()).is_none(), "one byte past it");
    // The same after an XML declaration and white space: the tag's end is what counts, from the start of the file.
    let declaration = "<?xml version=\"1.0\"?>\n";
    assert!(head(format!("{declaration}{}", tag(HEAD_BYTES - declaration.len())).as_bytes()).is_some());
    assert!(head(format!("{declaration}{}", tag(HEAD_BYTES - declaration.len() + 1)).as_bytes()).is_none());
}

#[test]
fn the_start_tag_must_end_within_the_head() {
    let root = format!("<office:document xmlns:office=\"{O}\" x=\"{}\">", "a".repeat(HEAD_BYTES));
    assert!(head(root.as_bytes()).is_none());
    let comment = format!("<!--{}-->{}", "c".repeat(HEAD_BYTES), "<office:document xmlns:office=\"{O}\">");
    assert!(head(comment.as_bytes()).is_none());
}

#[test]
fn the_fingerprint_changes_with_a_byte_and_with_the_length() {
    // The low 32 bits of a 64-bit hash of the bytes, and the length.
    use std::hash::Hasher;
    let mut hasher = std::hash::DefaultHasher::new();
    hasher.write(b"<a/>");
    assert_eq!(fingerprint(b"<a/>"), ((hasher.finish() & 0xFFFF_FFFF) as u32, 4));
    let a = fingerprint(b"<a/>");
    assert_eq!(a, fingerprint(b"<a/>"));
    assert_ne!(a, fingerprint(b"<b/>"));
    assert_ne!(a.1, fingerprint(b"<a/> ").1);
}
