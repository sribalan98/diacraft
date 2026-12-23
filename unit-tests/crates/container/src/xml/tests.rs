use super::*;

/// The growth of the address space of a parse of a tag of `n` attributes under a cap of 1,000 items, which refuses it.
#[test]
#[ignore = "run by the test below in a process of its own"]
fn tag_of_many_attributes_child() {
    let n: usize = std::env::var("XML_TAG_ATTRS").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    let tag: String = (0..n).map(|i| format!(" a{i}=\"1\"")).collect();
    let doc = format!("<r{tag}/>");
    drop(tag);
    let peak = |key: &str| -> u64 {
        let text = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
        text.lines()
            .find_map(|l| l.strip_prefix(key))
            .and_then(|r| r.trim_start_matches(':').split_whitespace().next().and_then(|x| x.parse().ok()))
            .unwrap_or(0)
    };
    let before = peak("VmPeak");
    let out = parse_with(doc.as_bytes(), &XmlLimits { max_nodes: 1_000, ..XmlLimits::default() });
    assert!(matches!(out, Err(XmlError::TooManyNodes { limit: 1_000 })), "{out:?}");
    println!("XMLTAG grew {} KiB", peak("VmPeak").saturating_sub(before));
}

#[test]
#[cfg(target_os = "linux")]
fn a_tag_of_millions_of_attributes_is_refused_without_a_list_made_for_all_of_them() {
    // Three million attributes are 144 MB of list if the room is the count of the attributes and 48 KB if it is no more than the items the tree may still take.
    let exe = std::env::current_exe().unwrap();
    let out = std::process::Command::new(exe)
        .args(["--exact", "xml::tests::tag_of_many_attributes_child", "--ignored", "--nocapture", "--test-threads=1"])
        .env("XML_TAG_ATTRS", "3000000")
        .output()
        .unwrap();
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success(), "{text}");
    let grew: u64 = text.split("XMLTAG grew ").nth(1).and_then(|r| r.split_whitespace().next()).and_then(|v| v.parse().ok()).expect(&text);
    assert!(grew < 20_000, "the parse of a tag past the cap grew the address space by {grew} KiB");
}

#[test]
fn a_tag_of_stray_quotes_makes_a_list_of_the_attributes_it_has_and_not_of_the_quotes_it_holds() {
    // A value of a million single quotes in a double-quoted attribute: a scan that counted quotes would reserve half a million places for one attribute.
    let value = "'".repeat(500_000);
    let tree = parse_with(format!("<r a=\"{value}\"/>").as_bytes(), &XmlLimits::default()).unwrap();
    assert_eq!((tree.attrs.len(), tree.attrs.capacity()), (1, 1));
}

#[test]
fn text_references_and_cdata_that_follow_one_another_are_a_run_and_a_node_each_where_the_parser_says() {
    // Text and the references in it are one run; a CDATA section is a node of its own, and what follows it is a new run.
    let tree = parse_with(b"<a>x&amp;y&#65;z<![CDATA[c]]>w<!--k-->v</a>", &XmlLimits::default()).unwrap();
    assert_eq!(
        tree.children,
        vec![
            Node::Text("x&yAz".to_owned()),
            Node::CData("c".to_owned()),
            Node::Text("w".to_owned()),
            Node::Comment("k".to_owned()),
            Node::Text("v".to_owned()),
        ]
    );
    // A reference that stands first is a run of its own, and the same text follows it.
    let tree = parse_with(b"<a>&lt;b&gt;</a>", &XmlLimits::default()).unwrap();
    assert_eq!(tree.children, vec![Node::Text("<b>".to_owned())]);
}

#[test]
fn an_element_holds_no_room_beyond_what_it_needs_by_more_than_one_place_when_it_is_done() {
    let limits = XmlLimits::default();
    let attrs: String = (0..100).map(|i| format!(" a{i}=\"1\"")).collect();
    let body: String = (0..5).map(|_| "<b/>").collect();
    let tree = parse_with(format!("<r{attrs}><one><b/></one><three><b/><b/><b/></three><five>{body}</five></r>").as_bytes(), &limits).unwrap();
    // The attributes are made to their count, once.
    assert_eq!((tree.attrs.len(), tree.attrs.capacity()), (100, 100));
    let kids: Vec<&El> = tree.elements().collect();
    for (child, entries) in kids.iter().zip([1usize, 3, 5]) {
        assert_eq!(child.children.len(), entries);
        assert!(child.children.capacity() < entries + 2, "{} children in room for {}", entries, child.children.capacity());
    }
    // An element of attributes that a tag does not hold twice is as it was: one place for one attribute.
    let one = parse_with(b"<a b=\"1\"/>", &limits).unwrap();
    assert_eq!((one.attrs.len(), one.attrs.capacity()), (1, 1));
    // The room of the attributes is no more than the items the tree may still take: a tag of many attributes past the limit is refused before a list is made of them.
    let many: String = (0..1000).map(|i| format!(" a{i}=\"1\"")).collect();
    let refused = parse_with(format!("<r{many}/>").as_bytes(), &XmlLimits { max_nodes: 50, ..XmlLimits::default() });
    assert!(matches!(refused, Err(XmlError::TooManyNodes { limit: 50 })), "{refused:?}");
}

#[test]
fn utf16_is_decoded_into_a_string_that_has_room_for_what_it_holds_and_no_more() {
    let units =
        |text: &str, little: bool| -> Vec<u8> { text.encode_utf16().flat_map(|u| if little { u.to_le_bytes() } else { u.to_be_bytes() }).collect() };
    // One byte, two, three and four bytes of UTF-8 (a surrogate pair is four in each), in both orders: the capacity is the length, never more.
    for text in ["", "abc", "caf\u{e9}", "\u{4E00}\u{4E01}x", "\u{1F600}\u{1F601}", "a\u{e9}\u{4E00}\u{1F600}"] {
        for little in [true, false] {
            let decoded = decode_utf16(&units(text, little), little).unwrap();
            assert_eq!((decoded.as_str(), decoded.capacity()), (text, text.len()), "{text:?} little={little}");
        }
    }
    // A large text of three-byte characters is the case the doubling of a growing string was dearest in: 3 bytes for 2, never more than that held.
    let text = "\u{4E00}".repeat(100_000);
    let decoded = decode_utf16(&units(&text, true), true).unwrap();
    assert_eq!(decoded.capacity(), 300_000);
    // The refusals are the same: half a unit, and a surrogate with no partner (first, last and alone).
    assert!(decode_utf16(&[0x61, 0x00, 0x62], true).is_err());
    assert!(decode_utf16(&[0x00, 0xD8], true).is_err());
    assert!(decode_utf16(&[0x61, 0x00, 0x00, 0xDC], true).is_err());
    assert!(decode_utf16(&[0x00, 0xD8, 0x61, 0x00], true).is_err());
}
