//! The fuzz target `paste_data` of `crates/engine/fuzz` run here: the law of its library (`fuzz/src/lib.rs`, included below) held to hand-made hostile inputs
//! and to random ones: an input is accepted or refused, and nextest's 120-second limit ends a hang.

#[path = "../../../../../../crates/engine/fuzz/src/lib.rs"]
pub mod law;

use diacraft_engine::external::{self, Kind, MAX_MARKUP_BYTES, Read};
use proptest::prelude::*;

/// The law over `input`, which ends soon whatever it holds.
fn bounded(input: &[u8]) {
    law::paste_data(input);
}

/// The kind's number in the law's table.
fn pick(kind: Kind) -> u8 {
    u8::try_from(law::KINDS.iter().position(|k| *k == kind).unwrap()).unwrap()
}

#[test]
#[expect(clippy::cast_possible_truncation, reason = "the law's kind table holds fewer than 256 kinds")]
fn crafted_data_of_every_kind_holds_the_law() {
    let heads: [(Kind, &[u8]); 9] = [
        (Kind::CfHtml, b"Version:0.9\r\nStartHTML:-1\r\nEndHTML:-1\r\nStartFragment:0000000000\r\nEndFragment:0000000099\r\n<p>x"),
        (Kind::Html, b"<img src=\"data:image/png;base64,iVBORw0KGgo=\">"),
        (Kind::Rtf, b"{\\rtf1\\ansicpg1252\\uc1 a\\u-1?\\'ff\\bin99 b}"),
        (Kind::Dib, b"\x28\0\0\0\x01\0\0\0\x01\0\0\0\x01\0\x20\0\x03\0\0\0"),
        (Kind::Tiff, b"II*\0\x08\0\0\0\x02\0\0\x01\x04\0\x01\0\0\0\xff\xff\xff\xff"),
        (Kind::Png, b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\xff\xff\0\0\xff\xff"),
        (Kind::Emf, b"\x01\0\0\0\x6c\0\0\0"),
        (Kind::Wmf, b"\xd7\xcd\xc6\x9a"),
        (Kind::Text, b"\xff\xfe\0\xd8"),
    ];
    for (kind, head) in heads {
        for cut in 0..=head.len() {
            let mut input = vec![pick(kind)];
            input.extend_from_slice(&head[..cut]);
            bounded(&input);
        }
        for fill in [0u8, 0x20, b'<', b'{', b'\\', 0xFF] {
            let mut input = vec![pick(kind)];
            input.extend_from_slice(head);
            input.extend(std::iter::repeat_n(fill, 100_000));
            bounded(&input);
        }
    }
    for list in [&b"file:///a%zz\nfile://%00/x\nfile:////server/x\n"[..], b"\x14\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x01\0\0\0a\0\0\0\0\0"] {
        for first in [law::KINDS.len() as u8, law::KINDS.len() as u8 + 1] {
            let mut input = vec![first];
            input.extend_from_slice(list);
            bounded(&input);
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 600, .. ProptestConfig::default() })]

    #[test]
    fn random_data_holds_the_law(input in proptest::collection::vec(any::<u8>(), 0..4_096)) {
        bounded(&input);
    }

    #[test]
    fn random_markup_holds_the_law(
        kind in prop_oneof![Just(Kind::Html), Just(Kind::CfHtml), Just(Kind::Rtf), Just(Kind::Text)],
        words in "(\\{\\\\rtf1|<[a-z/!]{0,6}|>|\\\\[a-z'*]{0,5}|[0-9-]{0,6}|\\{|\\}|[ \\r\\n]|img src=data:image/png;base64,|Version:|StartFragment:|[^\\x00]{0,3}){0,300}",
    ) {
        let mut input = vec![pick(kind)];
        input.extend_from_slice(words.as_bytes());
        bounded(&input);
    }
}

/// The largest data each parser takes is refused, in a debug build.
#[test]
fn the_largest_hostile_data_of_each_parser_is_refused() {
    let fill = |head: &str, unit: &str| {
        let mut out = head.as_bytes().to_vec();
        while out.len() + unit.len() <= MAX_MARKUP_BYTES {
            out.extend_from_slice(unit.as_bytes());
        }
        out
    };
    let cases: [(Kind, Vec<u8>, &str); 9] = [
        (Kind::Html, fill("", "<"), "the HTML is larger than the 4 MiB whose text is taken"),
        (Kind::Html, fill("", "<p>a"), "the HTML is larger than the 4 MiB whose text is taken"),
        (Kind::Html, fill("<img src=x>", "<div><b>"), "the HTML is larger than the 4 MiB whose text is taken"),
        (Kind::CfHtml, fill("Version:0.9\r\n", "StartHTML:1\r\n"), "the HTML on the clipboard is broken: an offset is given twice"),
        (Kind::Rtf, fill("{\\rtf1 ", "a"), "the text is more than 100000 characters, the most a shape holds"),
        (Kind::Rtf, fill("{\\rtf1 ", "\\par"), "the text is more than 100000 characters, the most a shape holds"),
        (Kind::Rtf, fill("{\\rtf1 ", "{}"), "the rich text on the clipboard is broken"),
        (Kind::Rtf, fill("{\\rtf1 {\\pict ", "0"), "the rich text on the clipboard is broken"),
        (Kind::Rtf, fill("{\\rtf1 ", "\\fonttbl\\f1\\fcharset2 "), "the rich text on the clipboard is broken"),
    ];
    for (kind, data, want) in cases {
        let read = external::read(kind, &data);
        let head = String::from_utf8_lossy(&data[..40]).into_owned();
        assert_eq!(read, Err(want.to_owned()), "{kind:?} {head}: nothing this large pastes");
    }
    let mut utf16 = vec![0xFF, 0xFE];
    utf16.resize(external::MAX_TEXT_BYTES, b'a');
    assert_eq!(
        external::read(Kind::Text, &utf16),
        Err("the text is more than 100000 characters, the most a shape holds".to_owned()),
        "the largest text is refused in words"
    );
}

// ------------------------------------------------------------------------------------------------------------------------------------- paste_diagram

/// The law of `paste_diagram` over `input`, which ends soon whatever it holds.
fn bounded_diagram(input: &[u8]) {
    law::paste_diagram(input);
}

#[test]
fn crafted_diagrams_in_every_form_hold_the_law() {
    let tails: [&[u8]; 8] = [
        br#"<mxCell id="2" value="A" vertex="1" parent="1"><mxGeometry width="10" height="10" as="geometry"/></mxCell></root></mxGraphModel>"#,
        br#"<mxCell id="2" vertex="1" parent="2"/><mxCell id="3" edge="1" parent="1" source="3" target="9"/></root></mxGraphModel>"#,
        br#"<UserObject label="&lt;b&gt;x" link="data:text/html,x" id="u"><mxCell vertex="1" parent="1" style="shape=image;image=http://a/b.png"/></UserObject></root></mxGraphModel>"#,
        b"%3CmxCell%20id%3D%222%22%20vertex%3D%221%22%20parent%3D%221%22%2F%3E%3C%2Froot%3E%3C%2FmxGraphModel%3E",
        b"%E2%82%ZZ%00%3C",
        b"&lt;/root&gt;&lt;/mxGraphModel&gt;</div>",
        b"7VjbbuIwEP0aHlshCZTyWC5tpVVVtfuw2qrSKp14NROycTo29/9fhTi4lW3Z1zqzBY=</diagram></mxfile>",
        b"\xff\xfe<\0m\0",
    ];
    let scene: &[u8] = br#"{"id":"a","type":"rectangle","x":0,"y":0,"width":10,"height":10}],"files":{}}"#;
    for (first, _) in law::DIAGRAM_HEADS.iter().enumerate() {
        for tail in tails.into_iter().chain([scene]) {
            for cut in [0, 1, tail.len() / 2, tail.len()] {
                let mut input = vec![u8::try_from(first).unwrap()];
                input.extend_from_slice(&tail[..cut]);
                bounded_diagram(&input);
            }
        }
        for fill in [&b"<a>"[..], b"%3Ca%3E", b"&lt;a&gt;", b"\"", b"[", b"{},", b"<mxCell vertex=\"1\" parent=\"1\"/>"] {
            let mut input = vec![u8::try_from(first).unwrap()];
            while input.len() < 200_000 {
                input.extend_from_slice(fill);
            }
            bounded_diagram(&input);
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 400, .. ProptestConfig::default() })]

    #[test]
    fn random_diagram_bytes_hold_the_law(input in proptest::collection::vec(any::<u8>(), 0..4_096)) {
        bounded_diagram(&input);
    }

    #[test]
    fn random_cells_hold_the_law(
        first in 0u8..9,
        words in "(<mxCell |id=\"[a-c0-9]{0,2}\" |parent=\"[a-c0-9]{0,2}\" |vertex=\"1\" |edge=\"1\" |source=\"[a-c]\" |target=\"[a-c]\" |value=\"[a-z&;<>%]{0,4}\" \
                   |style=\"[a-z=;]{0,12}\" |/>|>|</mxCell>|<mxGeometry x=\"-?[0-9]{0,3}\" width=\"[0-9e.]{0,4}\" relative=\"1\" as=\"geometry\"/>|<UserObject |</UserObject>\
                   |<mxPoint x=\"[0-9]{0,2}\"/>|<Array as=\"points\">|</Array>|%3C|%3E|%22|&lt;|&gt;|&quot;){0,120}",
    ) {
        let mut input = vec![first];
        input.extend_from_slice(words.as_bytes());
        bounded_diagram(&input);
    }
}

/// The largest diagram texts a paste takes end within seconds in a debug build, read or refused.
#[test]
fn the_largest_hostile_diagrams_are_read_or_refused() {
    let fill = |head: &str, unit: &str, tail: &str| {
        let mut out = head.as_bytes().to_vec();
        while out.len() + unit.len() + tail.len() <= external::MAX_DRAWIO_BYTES {
            out.extend_from_slice(unit.as_bytes());
        }
        out.extend_from_slice(tail.as_bytes());
        out
    };
    let model = "<mxGraphModel><root><mxCell id=\"0\"/><mxCell id=\"1\" parent=\"0\"/>";
    let cases: [(Kind, Vec<u8>, bool); 5] = [
        (Kind::Text, fill(model, "<mxCell vertex=\"1\" parent=\"1\"/>", "</root></mxGraphModel>"), false),
        (Kind::Text, fill("%3CmxGraphModel%3E%3Croot%3E", "%3Ca%3E", ""), false),
        (Kind::Text, fill(model, "<a>", ""), false),
        (Kind::Text, fill(&format!("{model}<mxCell id=\"2\" vertex=\"1\" parent=\"1\" value=\""), "x", "\"/></root></mxGraphModel>"), true),
        (Kind::Text, fill(model, "<!-- -->", "</root></mxGraphModel>"), false),
    ];
    for (kind, data, pastes) in cases {
        let read = external::read(kind, &data);
        let head = String::from_utf8_lossy(&data[data.len() - 40..]).into_owned();
        assert_eq!(matches!(read, Ok(Read::Content(_))), pastes, "{kind:?} …{head}: {read:?}");
    }
}
