use super::super::super::package::convert::*;

#[test]
fn base64_is_rfc_4648_padded_in_lines_of_72() {
    for (plain, coded) in
        [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foob", "Zm9vYg=="), ("fooba", "Zm9vYmE="), ("foobar", "Zm9vYmFy")]
    {
        assert_eq!(base64_lines(plain.as_bytes()).unwrap(), coded, "{plain}");
    }
    assert_eq!(base64_lines(&[0xFB, 0xFF, 0xBE]).unwrap(), "+/++", "the last two characters of the alphabet");
    // 54 bytes make 72 characters: exactly one line, no line feed; one byte more starts the next.
    assert_eq!(base64_lines(&[7u8; 54]).unwrap().len(), 72);
    assert!(!base64_lines(&[7u8; 54]).unwrap().contains('\n'));
    let two = base64_lines(&[7u8; 55]).unwrap();
    assert_eq!(two.split('\n').map(str::len).collect::<Vec<_>>(), [72, 4]);
    // The memory asked for is the length made, to the byte, whatever the length (no growth, no waste).
    for n in [0usize, 1, 2, 3, 53, 54, 55, 56, 107, 108, 109, 1000, 5000] {
        let made = base64_lines(&vec![9u8; n]).unwrap();
        assert_eq!(made.capacity(), made.len(), "{n}");
        assert_eq!(made.len(), n.div_ceil(3) * 4 + (n.div_ceil(3) * 4).saturating_sub(1) / 72, "{n}");
    }
    let many = base64_lines(&[1u8; 1000]).unwrap();
    let lines: Vec<&str> = many.split('\n').collect();
    assert!(lines.iter().rev().skip(1).all(|l| l.len() == 72) && lines.last().is_some_and(|l| l.len() <= 72 && !l.is_empty()));
}

#[test]
fn a_picture_is_told_by_its_own_bytes() {
    assert_eq!(signature_media(&[0x89, b'P', b'N', b'G', 1]), "image/png");
    assert_eq!(signature_media(&[0xFF, 0xD8, 0]), "image/jpeg");
    assert_eq!(signature_media(b"GIF89a"), "image/gif");
    assert_eq!(signature_media(b"BM\0\0"), "image/bmp");
    let mut emf = vec![0u8; 44];
    emf.get_mut(40..44).unwrap().copy_from_slice(b" EMF");
    assert_eq!(signature_media(&emf), "image/emf");
    assert_eq!(signature_media(b"plain"), "application/octet-stream");
    assert_eq!(signature_media(&[]), "application/octet-stream");
}

#[test]
fn what_a_flat_document_has_no_place_for_is_left_out_by_name() {
    for name in [
        "mimetype",
        "META-INF/manifest.xml",
        "manifest.rdf",
        "Thumbnails/thumbnail.png",
        "Configurations2/",
        "Configurations2/accelerator/current.xml",
    ] {
        assert!(left_out(name), "{name}");
    }
    for name in ["content.xml", "Pictures/a.png", "Thumbnails/other.png", "META-INF/documentsignatures.xml", "Basic/x.xml"] {
        assert!(!left_out(name), "{name}");
    }
}

#[test]
fn a_part_is_looked_through_once_for_its_root_children_images_and_references() {
    let part = format!(
        "<office:document-content xmlns:office=\"{OFFICE}\" xmlns:draw=\"{DRAW}\" xmlns:xlink=\"{XLINK}\" office:version=\"1.3\"><office:scripts/><office:body><draw:image xlink:href=\"a.png\"/><x:other xmlns:x=\"urn:x\" xlink:href=\"b\"/></office:body></office:document-content>"
    );
    let found = look(part.as_bytes(), &Limits::default(), &mut WriteWork::default()).unwrap();
    assert_eq!(found.version.as_deref(), Some("1.3"));
    assert_eq!(found.decls.len(), 3);
    let kids: Vec<(&str, &str, bool)> = found.children.iter().map(|c| (c.uri.as_str(), c.local.as_str(), c.empty)).collect();
    assert_eq!(kids, [(OFFICE, "scripts", true), (OFFICE, "body", false)]);
    assert_eq!(found.images.len(), 1);
    assert_eq!(found.hrefs, ["a.png", "b"]);
    let body = &found.children[1];
    assert_eq!(&part[body.start..body.open_end], "<office:body>");
    assert_eq!(&part[body.close_start..body.end], "</office:body>");
    assert_eq!(&part[body.open_end..body.close_start], inner_of(part.as_bytes(), body));
    assert_eq!(text_of(part.as_bytes(), body), &part[body.start..body.end]);
    assert_eq!(inner_of(part.as_bytes(), &found.children[0]), "", "an empty element holds nothing");
    // A part that is no XML is a fault of the package.
    assert!(look(b"<a><b></a>", &Limits::default(), &mut WriteWork::default()).is_err());
}

/// Bytes that are not text, or a span outside the part, are a fault of the conversion's reading and never an empty name taken for none.
#[test]
fn an_attribute_name_that_cannot_be_read_is_a_fault_and_not_an_empty_name() {
    let bytes = b"<a xlink:href=\"x\" \xFF=\"y\"/>";
    assert_eq!(text_at(bytes, (3, 13)).unwrap(), "xlink:href");
    assert_eq!(text_at(bytes, (3, 3)).unwrap(), "", "an empty span is an empty name");
    assert!(matches!(text_at(bytes, (18, 19)), Err(WriteError::Mismatch(_))), "a byte that is not UTF-8");
    assert!(matches!(text_at(bytes, (3, 500)), Err(WriteError::Mismatch(_))), "a span past the part");
    assert!(matches!(text_at(bytes, (9, 3)), Err(WriteError::Mismatch(_))), "a span that runs backwards");
    let attrs = |text: &[u8]| {
        let mut out = Vec::new();
        tag_attributes(text, 0, text.len(), &mut out).expect("a tag");
        out
    };
    let good = b"<draw:image xlink:href=\"x\" draw:mime-type=\"y\"/>";
    assert_eq!(has_local(good, &attrs(good), "href").ok(), Some(true));
    assert_eq!(has_local(good, &attrs(good), "mime-type").ok(), Some(true));
    assert_eq!(has_local(good, &attrs(good), "name").ok(), Some(false));
    assert_eq!(has_local(good, &attrs(good), "").ok(), Some(false), "a local part is not empty");
    let bare = b"<draw:image href=\"x\"/>";
    assert_eq!(has_local(bare, &attrs(bare), "href").ok(), Some(false), "a name with no prefix has no local part");
    let broken = b"<draw:image \xFF:href=\"x\"/>";
    assert!(matches!(has_local(broken, &attrs(broken), "href"), Err(WriteError::Mismatch(_))), "an attribute that cannot be read is no answer");
}

/// A root's children are placed when each is an office element of the part's own kind, once; its attributes when they are declarations and
/// the office version.
#[test]
fn a_root_is_placed_when_its_children_are_the_parts_own_once_and_it_has_no_other_attribute() {
    let root = |open: &str| {
        let part = format!("<office:document-styles xmlns:office=\"{OFFICE}\" xmlns:x=\"urn:x\" {open}>");
        look(format!("{part}</office:document-styles>").as_bytes(), &Limits::default(), &mut WriteWork::default()).unwrap()
    };
    assert_eq!((root("").root_attrs, root("office:version=\"1.3\"").root_attrs), (0, 0), "declarations and the version are placed");
    assert_eq!(root("office:version=\"1.3\" x:a=\"1\" office:b=\"2\" xml:space=\"preserve\"").root_attrs, 3);
    // The version is the office namespace's, whichever order and whatever else of that local name the root has: the other is an attribute with no place.
    for open in ["x:version=\"9\" office:version=\"1.3\"", "office:version=\"1.3\" x:version=\"9\""] {
        let found = root(open);
        assert_eq!((found.version.as_deref(), found.root_attrs), (Some("1.3"), 1), "{open}");
    }
    let body = |kids: &str| {
        let part = format!("<office:document-styles xmlns:office=\"{OFFICE}\" xmlns:x=\"urn:x\">{kids}</office:document-styles>");
        look(part.as_bytes(), &Limits::default(), &mut WriteWork::default()).unwrap()
    };
    let words = |kids: &str, placed: &[&str]| match root_is_placed(&body(kids), placed) {
        Ok(()) => "placed".to_owned(),
        Err(WriteError::Unsupported(words)) => words.to_owned(),
        Err(other) => panic!("{other}"),
    };
    let own = ["styles", "automatic-styles"];
    assert_eq!(words("", &own), "placed");
    assert_eq!(words("<office:styles/><office:automatic-styles></office:automatic-styles>", &own), "placed");
    assert_eq!(words("<office:styles/><office:styles/>", &own), WORDS_ROOT_REPEAT);
    assert_eq!(words("<office:styles/><office:automatic-styles/><office:styles/>", &own), WORDS_ROOT_REPEAT, "not next to each other");
    assert_eq!(words("<office:master-styles/>", &own), WORDS_ROOT_CHILD, "an office element of another part's kind");
    assert_eq!(words("<x:styles/>", &own), WORDS_ROOT_CHILD, "a foreign element of the same local name");
    assert_eq!(words("<styles/>", &own), WORDS_ROOT_CHILD, "no namespace is no office element");
    // Each class has its own words, the attribute first.
    let attr = look(
        format!("<office:document-styles xmlns:office=\"{OFFICE}\" x:a=\"1\" xmlns:x=\"urn:x\"><x:y/><office:styles/><office:styles/></office:document-styles>")
            .as_bytes(),
        &Limits::default(),
        &mut WriteWork::default(),
    )
    .unwrap();
    assert!(matches!(root_is_placed(&attr, &own), Err(WriteError::Unsupported(w)) if w == WORDS_ROOT_ATTRIBUTE));
    // The four lists are the children the composition takes, one each from its own part.
    assert_eq!(CONTENT_CHILDREN, ["scripts", "font-face-decls", "automatic-styles", "body"]);
    assert_eq!(STYLES_CHILDREN, ["font-face-decls", "styles", "automatic-styles", "master-styles"]);
    assert_eq!((META_CHILDREN, SETTINGS_CHILDREN), (["meta"], ["settings"]));
    // A hostile part of many children stops at the first it cannot place (the work is not the part's).
    let many = "<office:styles/><x:late/>";
    assert_eq!(words(many, &own), WORDS_ROOT_CHILD);
    let repeated = "<office:styles/>".repeat(50_000);
    assert_eq!(words(&repeated, &own), WORDS_ROOT_REPEAT);
}

/// An image has data of its own when an `office:binary-data` is its child, and not when it is a child of its child or of a sibling.
#[test]
fn an_image_knows_whether_it_holds_data_of_its_own() {
    let part = |inside: &str| {
        format!(
            "<office:document-content xmlns:office=\"{OFFICE}\" xmlns:draw=\"{DRAW}\" xmlns:xlink=\"{XLINK}\" xmlns:text=\"urn:t\"><office:body>{inside}</office:body></office:document-content>"
        )
    };
    let data = |inside: &str| {
        let found = look(part(inside).as_bytes(), &Limits::default(), &mut WriteWork::default()).unwrap();
        found.images.iter().map(|i| (i.has_data, i.fill)).collect::<Vec<_>>()
    };
    assert_eq!(data(r#"<draw:image xlink:href="a"><office:binary-data>AA</office:binary-data></draw:image>"#), [(true, false)]);
    assert_eq!(data(r#"<draw:image xlink:href="a"><office:binary-data/></draw:image>"#), [(true, false)]);
    assert_eq!(data(r#"<draw:fill-image xlink:href="a"><office:binary-data>AA</office:binary-data></draw:fill-image>"#), [(true, true)]);
    assert_eq!(data(r#"<draw:image xlink:href="a"/>"#), [(false, false)]);
    assert_eq!(data(r#"<draw:image xlink:href="a"></draw:image>"#), [(false, false)]);
    // Further down is not a child; a sibling's data is not the image's; the next image is its own.
    assert_eq!(data(r#"<draw:image xlink:href="a"><text:p><office:binary-data>AA</office:binary-data></text:p></draw:image>"#), [(false, false)]);
    assert_eq!(data(r#"<draw:image xlink:href="a"/><office:binary-data>AA</office:binary-data>"#), [(false, false)]);
    assert_eq!(
        data(
            r#"<draw:image xlink:href="a"></draw:image><draw:image xlink:href="b"><office:binary-data>AA</office:binary-data></draw:image><draw:image xlink:href="c"/>"#
        ),
        [(false, false), (true, false), (false, false)]
    );
    // An image nested in an image: the data belongs to the one it is a child of.
    assert_eq!(
        data(r#"<draw:image xlink:href="a"><draw:image xlink:href="b"><office:binary-data>AA</office:binary-data></draw:image></draw:image>"#),
        [(false, false), (true, false)]
    );
    assert_eq!(
        data(r#"<draw:image xlink:href="a"><draw:image xlink:href="b"/><office:binary-data>AA</office:binary-data></draw:image>"#),
        [(true, false), (false, false)],
        "data after a nested image is the outer image's"
    );
    // An element of the image that is closed before its data (an end tag at the depth of the data, not at the image's own) does not close the image.
    assert_eq!(
        data(r#"<draw:image xlink:href="a"><text:p></text:p><office:binary-data>AA</office:binary-data></draw:image>"#),
        [(true, false)],
        "a closed child before the data"
    );
    assert_eq!(
        data(r#"<draw:image xlink:href="a"><draw:image xlink:href="b"></draw:image><office:binary-data>AA</office:binary-data></draw:image>"#),
        [(true, false), (false, false)],
        "a nested image closed before the data closes itself and not the outer one"
    );
    // Another namespace's `binary-data` is none, and an image with no href is not an image the conversion keeps.
    assert_eq!(data(r#"<draw:image xlink:href="a"><text:binary-data>AA</text:binary-data></draw:image>"#), [(false, false)]);
    assert_eq!(data(r#"<draw:image><office:binary-data>AA</office:binary-data></draw:image>"#), Vec::<(bool, bool)>::new());
}

#[test]
fn two_children_of_one_name_are_joined_under_the_first_start_tag() {
    let a = "<office:automatic-styles><s1/></office:automatic-styles>";
    let b = "<office:automatic-styles/>";
    let c = "<office:automatic-styles><s3/></office:automatic-styles>";
    let held = |text: &str| Held {
        uri: OFFICE.into(),
        local: "automatic-styles".into(),
        start: 0,
        open_end: text.find('>').map_or(0, |i| i + 1),
        close_start: text.rfind("</").unwrap_or(text.len()),
        end: text.len(),
        empty: text.ends_with("/>"),
    };
    let parts: Vec<(&[u8], Held)> = vec![(a.as_bytes(), held(a)), (b.as_bytes(), held(b)), (c.as_bytes(), held(c))];
    let joined = |parts: &[(&[u8], Held)]| join(parts, "office", "automatic-styles").unwrap().map(Cow::into_owned);
    assert_eq!(joined(&parts).as_deref(), Some("<office:automatic-styles><s1/><s3/></office:automatic-styles>"));
    assert!(matches!(join(&parts[..1], "office", "automatic-styles"), Ok(Some(Cow::Borrowed(t))) if t == a), "one is itself, and not copied");
    assert_eq!(joined(&[]), None);
    // The first one written empty is opened for the others' contents.
    let parts: Vec<(&[u8], Held)> = vec![(b.as_bytes(), held(b)), (c.as_bytes(), held(c))];
    assert_eq!(joined(&parts).as_deref(), Some("<office:automatic-styles><s3/></office:automatic-styles>"));
    // The end tag is the first one's name, in whatever prefix it is written.
    let other = "<o:automatic-styles><s5/></o:automatic-styles>";
    let parts: Vec<(&[u8], Held)> = vec![(other.as_bytes(), held(other)), (a.as_bytes(), held(a))];
    assert_eq!(joined(&parts).as_deref(), Some("<o:automatic-styles><s5/><s1/></o:automatic-styles>"));
    // A later one with attributes of its own is refused, and the first may have some.
    let with = "<office:automatic-styles xmlns:foo=\"urn:foo\"><s4/></office:automatic-styles>";
    let parts: Vec<(&[u8], Held)> = vec![(a.as_bytes(), held(a)), (with.as_bytes(), held(with))];
    assert!(matches!(join(&parts, "office", "automatic-styles"), Err(WriteError::Unsupported(_))));
    let parts: Vec<(&[u8], Held)> = vec![(with.as_bytes(), held(with)), (a.as_bytes(), held(a))];
    assert_eq!(joined(&parts).as_deref(), Some("<office:automatic-styles xmlns:foo=\"urn:foo\"><s4/><s1/></office:automatic-styles>"));
}
