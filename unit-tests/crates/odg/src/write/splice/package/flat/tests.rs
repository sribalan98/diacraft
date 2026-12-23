use std::sync::Arc;

use diacraft_doc::RawAttrs;

use super::super::super::package::flat::*;

const OFFICE: &str = "urn:oasis:names:tc:opendocument:xmlns:office:1.0";

fn el(name: &str, attrs: &[(&str, &str)], children: Vec<RawNode>) -> RawElement {
    RawElement { name: Arc::from(name), attrs: RawAttrs::from_pairs(attrs.iter().copied()), children }
}

fn text_of(el: &RawElement) -> Result<String, WriteError> {
    element_text(el, &mut WriteWork::default(), &Limits::default())
}

#[test]
fn a_name_with_a_connector_or_a_combining_mark_is_an_xml_name() {
    for name in ["a\u{203F}b", "a\u{2040}b", "a\u{0301}b"] {
        let written = text_of(&el(name, &[], Vec::new()));
        assert_eq!(written.unwrap(), format!("<{name}/>"), "{name}");
    }
    assert!(matches!(text_of(&el("1a", &[], Vec::new())), Err(WriteError::Unsupported(_))));
    assert!(matches!(text_of(&el("a b", &[], Vec::new())), Err(WriteError::Unsupported(_))));
}

#[test]
fn a_name_is_an_xml_name_and_nothing_that_ends_one() {
    for ok in ["a", "dc:Data", "_x", ":a", "a-b.c", "a1", "é"] {
        assert!(is_name(ok), "{ok}");
    }
    for bad in ["", "1a", "-a", "a b", "a<b", "a=b", "a/b", "a\"b", "a>b", "a&b", " a", "a\n"] {
        assert!(!is_name(bad), "{bad:?}");
    }
}

#[test]
fn text_is_escaped_as_content_and_a_carriage_return_is_a_reference() {
    let out = crate::write::splice::shapes::alt::content("a&b<c>d\re'\"");
    assert_eq!(out, "a&amp;b&lt;c&gt;d&#13;e'\"");
}

#[test]
fn an_extension_is_written_as_it_is_held_and_nothing_is_added() {
    let child = el("dc:snap", &[("n", "1"), ("t", "a\"b&c\nd")], Vec::new());
    let data = el(
        "dc:Data",
        &[("xmlns:dc", "urn:x"), ("dc:version", "1")],
        vec![
            RawNode::Text(Arc::from(" ")),
            RawNode::Element(child),
            RawNode::Comment(Arc::from(" kept ")),
            RawNode::Pi { target: Arc::from("t"), data: Arc::from("d") },
            RawNode::Pi { target: Arc::from("e"), data: Arc::from("") },
            RawNode::Text(Arc::from("x<y")),
            RawNode::Element(el("dc:e", &[], Vec::new())),
        ],
    );
    assert_eq!(
        text_of(&data).unwrap(),
        "<dc:Data xmlns:dc=\"urn:x\" dc:version=\"1\"> <dc:snap n=\"1\" t=\"a&quot;b&amp;c&#10;d\"/><!-- kept --><?t d?><?e?>x&lt;y<dc:e/></dc:Data>"
    );
    assert_eq!(text_of(&el("a", &[], Vec::new())).unwrap(), "<a/>");
}

#[test]
fn an_extension_with_what_xml_does_not_allow_is_refused_in_words() {
    let refused = |e: RawElement| matches!(text_of(&e), Err(WriteError::Unsupported(_)));
    assert!(refused(el("a b", &[], Vec::new())), "an element name");
    assert!(refused(el("a", &[("b c", "1")], Vec::new())), "an attribute name");
    assert!(refused(el("a", &[], vec![RawNode::Comment(Arc::from("x--y"))])), "a comment with two hyphens");
    assert!(refused(el("a", &[], vec![RawNode::Comment(Arc::from("x-"))])), "a comment that ends in one");
    assert!(refused(el("a", &[], vec![RawNode::Pi { target: Arc::from("xml"), data: Arc::from("") }])), "xml as a target");
    assert!(refused(el("a", &[], vec![RawNode::Pi { target: Arc::from("XML"), data: Arc::from("") }])), "XML as a target");
    assert!(refused(el("a", &[], vec![RawNode::Pi { target: Arc::from("t"), data: Arc::from("a?>b") }])), "an end in the data");
    assert!(refused(el("a", &[], vec![RawNode::Pi { target: Arc::from("a b"), data: Arc::from("") }])), "a target that is no name");
    assert!(refused(el("a", &[], vec![RawNode::Text(Arc::from("\u{1}"))])), "a control character");
    assert!(refused(el("a", &[("b", "\u{0}")], Vec::new())), "a control character in a value");
}

#[test]
fn an_extension_is_written_to_the_depth_a_document_can_hold_and_no_deeper() {
    let nested = |depth: usize| {
        let mut inner = el("leaf", &[], Vec::new());
        for _ in 1..depth {
            inner = el("n", &[], vec![RawNode::Element(inner)]);
        }
        inner
    };
    assert!(text_of(&nested(MOST_EXTENSION_DEPTH)).is_ok());
    assert!(matches!(text_of(&nested(MOST_EXTENSION_DEPTH + 1)), Err(WriteError::Unsupported(_))));
}

#[test]
fn an_extension_is_written_up_to_its_bytes_exactly_and_siblings_are_no_depth() {
    // The cap's words: sixteen mebibytes, as the documentation says.
    assert_eq!(MOST_EXTENSION_BYTES, 16_777_216);
    // `<a v="..."/>` is nine bytes and the value: exactly the cap is written, one more is not.
    let at = |bytes: usize| el("a", &[("v", &"x".repeat(bytes - 9))], Vec::new());
    assert_eq!(text_of(&at(MOST_EXTENSION_BYTES)).map(|t| t.len()).ok(), Some(MOST_EXTENSION_BYTES));
    assert!(matches!(text_of(&at(MOST_EXTENSION_BYTES + 1)), Err(WriteError::Limit { .. })));
    // A megabyte of text in one value is what the reader's attribute cap admits, and is written whole.
    assert!(text_of(&el("a", &[("v", &"y".repeat(1 << 20))], Vec::new())).is_ok());
    // Many empty children are siblings, not levels: past the depth cap by count and written all the same.
    let many = el("a", &[], (0..MOST_EXTENSION_DEPTH * 3).map(|_| RawNode::Element(el("b", &[], Vec::new()))).collect());
    let text = text_of(&many).unwrap();
    assert_eq!(text.matches("<b/>").count(), MOST_EXTENSION_DEPTH * 3);
    // Nor are the children of siblings: each closes before the next opens.
    let deep: Vec<RawNode> =
        (0..MOST_EXTENSION_DEPTH * 2).map(|_| RawNode::Element(el("c", &[], vec![RawNode::Element(el("d", &[], Vec::new()))]))).collect();
    assert!(text_of(&el("a", &[], deep)).is_ok());
}

#[test]
fn an_extension_is_held_to_its_bytes_and_charged_to_the_copy() {
    let big = el("a", &[("v", &"x".repeat(MOST_EXTENSION_BYTES / 2))], Vec::new());
    let two = el("a", &[], vec![RawNode::Element(big.clone()), RawNode::Element(big.clone()), RawNode::Element(big)]);
    assert!(matches!(text_of(&two), Err(WriteError::Limit { what: "bytes of DiaCraft's extension", .. })));
    // Charged: the text's length is added to the bytes copied.
    let mut work = WriteWork::default();
    let text = element_text(&el("a", &[("b", "c")], Vec::new()), &mut work, &Limits::default()).unwrap();
    assert_eq!(work.bytes_copied, text.len() as u64);
    // And past the cap of copies, refused.
    let limits = Limits { max_write_bytes: 3, ..Limits::default() };
    assert!(matches!(element_text(&el("a", &[("b", "c")], Vec::new()), &mut WriteWork::default(), &limits), Err(WriteError::Limit { .. })));
}

fn head_of(text: &str) -> Option<Head> {
    shape::head(text.as_bytes())
}

#[test]
fn a_kind_is_written_when_the_root_does_not_say_it() {
    let root = |media: Option<&str>| {
        let attr = media.map(|m| format!(" office:mimetype=\"{m}\"")).unwrap_or_default();
        head_of(&format!("<office:document xmlns:office=\"{OFFICE}\"{attr}/>"))
    };
    let drawing = Some("application/vnd.oasis.opendocument.graphics");
    let template = Some("application/vnd.oasis.opendocument.graphics-template");
    assert_eq!(media_to_write(root(drawing).as_ref(), None).unwrap(), None, "nothing asked");
    assert_eq!(media_to_write(root(drawing).as_ref(), Some(Variant::Drawing)).unwrap(), None, "the root says it");
    assert_eq!(media_to_write(root(template).as_ref(), Some(Variant::Template)).unwrap(), None);
    assert_eq!(media_to_write(root(drawing).as_ref(), Some(Variant::Template)).unwrap(), Some(Variant::Template));
    assert_eq!(media_to_write(root(template).as_ref(), Some(Variant::Drawing)).unwrap(), Some(Variant::Drawing));
    // Nothing, or what is no kind this crate knows, is given the kind asked for.
    for odd in [None, Some("application/vnd.oasis.opendocument.graphics-flat-xml"), Some("x")] {
        assert_eq!(media_to_write(root(odd).as_ref(), Some(Variant::Drawing)).unwrap(), Some(Variant::Drawing), "{odd:?}");
        assert_eq!(media_to_write(root(odd).as_ref(), Some(Variant::Template)).unwrap(), Some(Variant::Template), "{odd:?}");
    }
    // A root that cannot be told cannot state one.
    assert!(matches!(media_to_write(None, Some(Variant::Drawing)), Err(WriteError::MediaType(_))));
    assert_eq!(media_to_write(None, None).unwrap(), None);
}

#[test]
fn the_document_made_is_checked_for_the_kind_on_its_root() {
    let doc = |m: &str| format!("<office:document xmlns:office=\"{OFFICE}\" office:mimetype=\"{m}\"/>");
    let drawing = doc("application/vnd.oasis.opendocument.graphics");
    let template = doc("application/vnd.oasis.opendocument.graphics-template");
    assert!(check_media(drawing.as_bytes(), Variant::Drawing).is_ok());
    assert!(check_media(template.as_bytes(), Variant::Template).is_ok());
    assert!(check_media(drawing.as_bytes(), Variant::Template).is_err());
    assert!(check_media(template.as_bytes(), Variant::Drawing).is_err());
    assert!(check_media(doc("x").as_bytes(), Variant::Drawing).is_err());
    assert!(check_media(b"not xml", Variant::Drawing).is_err());
}

#[test]
fn the_fingerprint_of_a_flat_document_is_the_one_part() {
    let f = flat_fingerprint(b"<a/>");
    assert_eq!(f.styles, (0, 0));
    assert_eq!(f.content, shape::fingerprint(b"<a/>"));
    assert_ne!(f, flat_fingerprint(b"<b/>"));
}

#[test]
fn the_extension_the_document_made_holds_is_checked_against_the_model() {
    let urn = diacraft_doc::DIACRAFT_URN;
    let doc = |inner: &str| format!("<office:document xmlns:office=\"{OFFICE}\" xmlns:dc=\"{urn}\">{inner}</office:document>").into_bytes();
    let wanted = el("dc:Data", &[("dc:version", "1")], Vec::new());
    let held = doc("<office:body/><dc:Data dc:version=\"1\"/>");
    let check = |bytes: &[u8], wanted: Option<&RawElement>| check_extension(bytes, wanted, &Limits::default(), &mut WriteWork::default());
    assert!(check(&held, Some(&wanted)).is_ok(), "the element is there as the model has it");
    assert!(check(&doc("<office:body/>"), None).is_ok(), "none wanted, none there");
    // Another text, none written, one that should be gone, and a document that does not scan: each a fault of the save.
    assert!(check(&doc("<dc:Data dc:version=\"2\"/>"), Some(&wanted)).is_err());
    assert!(check(&doc("<office:body/>"), Some(&wanted)).is_err());
    assert!(check(&held, None).is_err());
    assert!(check(b"<a><b></a>", None).is_err());
}

#[test]
fn a_save_that_asks_for_nothing_of_the_root_writes_nothing_there() {
    let bytes = format!("<office:document xmlns:office=\"{OFFICE}\"/>");
    let wants = Housekeeping::default();
    assert!(housekeeping(bytes.as_bytes(), &wants, &Limits::default(), &mut WriteWork::default()).unwrap().is_none());
    // The copy of the document is the document, and the memory for it is asked for first.
    assert_eq!(copy_of(bytes.as_bytes()).unwrap(), bytes.as_bytes());
    assert_eq!(copy_of(b"").unwrap(), b"");
}
