use super::*;

use super::super::unshared_tests::text_of;

#[test]
fn a_text_is_priced_a_part_at_a_time_each_part_whole() {
    let part = size_of::<TextPart>() as u64;
    assert_eq!(text_bytes(&text_of(Vec::new())), ARC);
    assert_eq!(text_bytes(&text_of(vec![TextPart::Chars(Arc::from("abc"))])), ARC + part + ARC + 3, "a run: the part, and its text behind an Arc");
    assert_eq!(text_bytes(&text_of(vec![TextPart::Fld { ix: 1, text: Arc::from("12") }])), ARC + part + ARC + 2, "a field: the same");
    assert_eq!(
        text_bytes(&text_of(vec![TextPart::Cp(0), TextPart::Pp(1), TextPart::Tp(2)])),
        ARC + 3 * part,
        "a marker is the part and nothing more"
    );
    let node = || diacraft_doc::RawNode::Text(Arc::from("kept"));
    assert_eq!(
        text_bytes(&text_of(vec![TextPart::Raw(node()), TextPart::OdfRaw(Box::new(node())), TextPart::NativeRaw(Box::new(node()))])),
        ARC + 3 * (part + NODE_BYTES),
        "a kept node is the part and an allocation of its own"
    );
    let adjacent: Vec<TextPart> = (0..1_000).map(|_| TextPart::Chars(Arc::from("a"))).collect();
    assert_eq!(
        text_bytes(&text_of(adjacent)),
        ARC + 1_000 * (part + ARC + 1),
        "a thousand one-letter runs are a thousand parts, not a thousand bytes"
    );
}
