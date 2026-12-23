use diacraft_container::xml::{XmlLimits, parse_with};

use super::*;

/// The numbers of the blobs a part's elements name: the value of every attribute named `blob`, whatever the element, sorted and without repeats. **It reads more
/// than it must** (an unknown element of a newer version that has an attribute of that name is counted), which is the safe side: a part that is thought to name a
/// blob it does not is copied less often, and one that names a blob is never thought to name none. `None` when there are more than [`MAX_NAMED`]. **Only the tests use it now**: a part is
/// read as a stream and scanned ([`blobs_named_bytes`]), and the tests hold the scan to what a tree says.
fn blobs_named(tree: &El) -> Option<Vec<u32>> {
    let mut named: Vec<u32> = Vec::new();
    let mut stack: Vec<&El> = vec![tree];
    while let Some(el) = stack.pop() {
        for (name, value) in &el.attrs {
            if name == "blob" {
                match value.parse::<u32>() {
                    Ok(id) => named.push(id),
                    // A value that is no number names no blob the decoder would find, and the part is not one to copy as it is.
                    Err(_) => return None,
                }
            }
        }
        stack.extend(el.children.iter().filter_map(|n| if let Node::El(e) = n { Some(e) } else { None }));
        if named.len() > 4 * MAX_NAMED {
            named.sort_unstable();
            named.dedup();
            if named.len() > MAX_NAMED {
                return None;
            }
        }
    }
    named.sort_unstable();
    named.dedup();
    (named.len() <= MAX_NAMED).then_some(named)
}

/// What the scan of the bytes says of `xml`, and what the names of its tree say.
fn both(xml: &str) -> (Option<Vec<u32>>, Option<Vec<u32>>) {
    let tree = parse_with(xml.as_bytes(), &XmlLimits::default()).unwrap();
    (blobs_named_bytes(xml.as_bytes()), blobs_named(&tree))
}

#[test]
fn the_scan_of_a_parts_bytes_finds_the_blob_numbers_its_tree_names_whatever_the_quotes_and_the_blanks() {
    for xml in [
        "<a/>",
        "<a blob=\"3\"/>",
        "<a><b blob='7'/><c blob = \"2\"/><d\n blob\t=\n'9'/><e blob=\"3\"/></a>",
        "<a x=\"1\" blob=\"4294967295\"><b blob=\"0\"/></a>",
        // A name that only ends in or starts with `blob` is no attribute named it.
        "<a data-blob=\"5\" blobs=\"6\" blob2=\"7\" xblob=\"8\"/>",
        // A value that is no number: the part is not one to copy as it is, whichever way it is read.
        "<a blob=\"x\"/>",
        "<a blob=\"-1\"/>",
        "<a blob=\"\"/>",
        "<a blob=\"4294967296\"/>",
    ] {
        let (scanned, tree) = both(xml);
        assert_eq!(scanned, tree, "{xml}");
    }
}

#[test]
fn the_scan_reads_more_than_the_tree_and_never_less() {
    // A comment or a text that holds what looks like an attribute is counted, which only keeps a part from being copied; one that names nothing is not.
    assert_eq!(blobs_named_bytes(b"<a><!-- <b blob=\"4\"/> --></a>"), Some(vec![4]));
    assert_eq!(blobs_named_bytes(b"<a>x blob=\"6\" y</a>"), Some(vec![6]));
    assert_eq!(blobs_named_bytes(b"<a>blob=\"6\"</a>"), Some(Vec::new()), "no blank before the name: not an attribute");
    // An unterminated value is no part to copy.
    assert_eq!(blobs_named_bytes(b"<a blob=\"6/>"), None);
    assert_eq!(blobs_named_bytes(b"<a blob=6/>"), Some(Vec::new()), "no quote: no value");
    // Bytes that are no text name no blob.
    assert_eq!(blobs_named_bytes(&[0xFF, 0xFE, 0x00]), None);
}

#[test]
fn a_blob_named_in_a_form_the_scan_does_not_read_makes_the_part_one_that_is_never_copied() {
    // 3.1: a field is the attribute `x`, the attribute `x-b64` or an `s` child with `n="x"`, and the decoder reads a picture's `blob` in each of them.
    for xml in [
        "<a><p blob-b64=\"MA==\"/></a>",
        "<a><p><s n=\"blob\">0</s></p></a>",
        "<a><p><x:s n = 'blob' b64=\"1\">MA==</x:s></p></a>",
        "<a><p blob=\"1\"><s\nn\t=\n\"blob\">0</s></p></a>",
        // An entity can spell the name of the field.
        "<a><s n=\"b&#108;ob\">0</s></a>",
        "<a><s n='&#x62;lob'>0</s></a>",
        "<a blob=\"1\" blob-b64=\"MQ==\"/>",
    ] {
        assert_eq!(blobs_named_bytes(xml.as_bytes()), None, "{xml}");
    }
    // A long field of another name, an attribute that only ends in `n`, and a name with a prefix are no blob's.
    assert_eq!(blobs_named_bytes(b"<a><s n=\"title\">x</s><b xn=\"blob\" x:blob=\"2\" x:blob-b64=\"Mg==\"/></a>"), Some(Vec::new()));
    assert_eq!(blobs_named_bytes(b"<a><s n=\"title\">x</s><b blob=\"2\"/></a>"), Some(vec![2]));
}

#[test]
fn a_part_in_utf_16_is_scanned_as_the_text_it_is() {
    let text = "<a><b blob=\"11\"/><c blob='12'/></a>";
    let utf16: Vec<u8> = [0xFF, 0xFE].into_iter().chain(text.encode_utf16().flat_map(u16::to_le_bytes)).collect();
    assert_eq!(blobs_named_bytes(&utf16), Some(vec![11, 12]));
    let be: Vec<u8> = [0xFE, 0xFF].into_iter().chain(text.encode_utf16().flat_map(u16::to_be_bytes)).collect();
    assert_eq!(blobs_named_bytes(&be), Some(vec![11, 12]));
}

#[test]
fn more_blob_numbers_than_a_package_has_entries_name_no_blobs_the_part_could_be_copied_by() {
    let named = u32::try_from(MAX_NAMED).unwrap();
    let many: String = (0..named + 1).map(|i| format!("<b blob=\"{i}\"/>")).collect();
    assert_eq!(blobs_named_bytes(format!("<a>{many}</a>").as_bytes()), None);
    let fits: String = (0..named).map(|i| format!("<b blob=\"{i}\"/>")).collect();
    assert_eq!(blobs_named_bytes(format!("<a>{fits}</a>").as_bytes()).map(|v| v.len()), Some(MAX_NAMED));
}
