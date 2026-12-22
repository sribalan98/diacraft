use super::super::tests::media;
use super::*;

#[test]
fn a_webp_is_a_riff_of_the_webp_form() {
    assert!(is_webp(b"RIFF\x16\0\0\0WEBPVP8X"));
    for none in [&b""[..], b"RIFF", b"RIFF\0\0\0\0WAVE", b"riff\0\0\0\0WEBP", b"RIFF\0\0\0\0WEB"] {
        assert!(!is_webp(none), "{none:?}");
    }
}

#[test]
fn an_svg_is_a_root_element_svg_in_svgs_namespace_or_in_none() {
    let svg = [
        r#"<svg xmlns="http://www.w3.org/2000/svg"/>"#,
        r#"<svg xmlns="">"#,
        "<svg></svg>",
        "<svg\n width='1'/>",
        "\u{feff}<?xml version=\"1.0\"?>\n<!-- a > b --><!DOCTYPE svg PUBLIC \"-//W3C//DTD SVG 1.1//EN\" \"x.dtd\">\n<svg xmlns=\"http://www.w3.org/2000/svg\">",
        "<!DOCTYPE svg [<!ENTITY a \"b\">]><svg>",
        r#"<s:svg xmlns:s="http://www.w3.org/2000/svg">"#,
        r#"<svg a="b>c" xmlns="http://www.w3.org/2000/svg">"#,
    ];
    for text in svg {
        assert!(is_svg(text.as_bytes()), "{text}");
    }
    let other = [
        "",
        "svg",
        "<svg",
        "<svgx>",
        "<picture>",
        "<html><svg/></html>",
        r#"<svg xmlns="urn:other"/>"#,
        r#"<x:svg/>"#,
        r#"<x:svg xmlns:x="urn:other"/>"#,
        "<!-- <svg> -->",
        "<svg a=b>",
    ];
    for text in other {
        assert!(!is_svg(text.as_bytes()), "{text}");
    }
    // UTF-16 with its byte order mark, and a head cut inside a character.
    let utf16: Vec<u8> = [0xFF, 0xFE].into_iter().chain("<svg/>".encode_utf16().flat_map(u16::to_le_bytes)).collect();
    assert!(is_svg(&utf16));
    let mut long = b"<svg/>".to_vec();
    long.extend_from_slice("é".repeat(ROOT_HEAD_BYTES).as_bytes());
    assert!(is_svg(&long));
    // Many declarations before the root are passed in one walk.
    let mut many = b"<!a>".repeat(ROOT_HEAD_BYTES / 8);
    many.extend_from_slice(b"<svg/>");
    assert!(is_svg(&many));
    // What stands before the root is looked through only within the head.
    let mut late = vec![b' '; ROOT_HEAD_BYTES];
    late.extend_from_slice(b"<svg/>");
    assert!(!is_svg(&late));
}

#[test]
fn a_claimed_type_makes_an_svg_of_xml_text_and_nothing_else() {
    let kind = |t: &str, b: &[u8]| Original::of_media(&media(t, b));
    assert_eq!(kind("image/svg+xml", b"<picture/>"), Some(Original::Svg));
    assert_eq!(kind("IMAGE/SVG+XML; charset=utf-8", b"  <a/>"), Some(Original::Svg));
    assert_eq!(kind("image/svg+xml", b"nothing"), None);
    assert_eq!(kind("image/png", b"<picture/>"), None);
    assert_eq!(kind("image/svg+xml", &[0x89, b'P', b'N', b'G']), None);
    assert_eq!(kind("image/png", b"RIFF\0\0\0\0WEBP"), Some(Original::Webp));
}
