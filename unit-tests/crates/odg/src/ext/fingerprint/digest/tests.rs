use super::super::*;
use crate::ext::fingerprint::fixtures::fnv1a;
use crate::ext::fingerprint::tests::cell;
use crate::ext::fingerprint::tests::custom;
use diacraft_doc::Value;

/// The published test vectors of FNV-1a over 64 bits (the algorithm the file's bytes mean).
#[test]
fn the_hash_is_fnv_1a_over_64_bits_with_its_published_vectors() {
    assert_eq!(fnv1a(b""), 0xcbf2_9ce4_8422_2325);
    assert_eq!(fnv1a(b"a"), 0xaf63_dc4c_8601_ec8c);
    assert_eq!(fnv1a(b"b"), 0xaf63_df4c_8601_f1a5);
    assert_eq!(fnv1a(b"foobar"), 0x8594_4171_f739_67e8);
    // A digest is that hash over its fields, each its length as eight bytes and then its bytes, and the name of the thing is the first field.
    assert_eq!(Digest::new("x").finish().0, fnv1a(b"\x01\0\0\0\0\0\0\0x"));
    // The same fields in another order, or cut in another place, are another fingerprint.
    let ab = Digest::new("x").text("a").text("b").finish();
    assert_ne!(ab, Digest::new("x").text("b").text("a").finish());
    assert_ne!(ab, Digest::new("x").text("ab").finish());
    assert_ne!(Digest::new("x").text("a").finish(), Digest::new("y").text("a").finish());
    // Fingerprints are pinned, as an independent implementation of the field structure makes them (a build that changed them would read every file as stale).
    assert_eq!(text_fp("Hello").text(), "f6b7d5cf1978af2d");
    assert_eq!(name_fp(None).text(), "841bcdc9b1ed3ef4");
    assert_eq!(name_fp(Some("Box A")).text(), "5f16ef6f7707cc6f");
    let four = Cell::constant(diacraft_doc::Value::from_number(4.0).unwrap());
    assert_eq!(cell_fp("EndArrow", Some(&four)).text(), "7e74b1720ac25fd9");
    assert_eq!(cell_fp("EndArrow", None).text(), "c971f2b4f3f6eae0");
    // The outline and its parts (pinned by an independent implementation of the field structure).
    let parts = outline_parts(&custom("M 0 0 Z N"));
    assert_eq!(parts.whole.text(), "d09615d74b9acb68");
    assert_eq!(parts.path.text(), "8cd71a145bd18c61");
    assert_eq!(parts.modifiers.text(), "61f19b63023aae17");
    assert_eq!(parts.rest.text(), "8015358bcd654326");
    assert_eq!(outline_fp(&custom("M 0 0 Z N")), parts.whole);
}

/// A cell is hashed by what a LibreOffice save keeps of it: a whole number is its integer, a colour is lower case, a formula is its text, and none is none.
#[test]
fn a_cell_is_hashed_as_a_whole_number_a_lower_case_text_a_formula_or_none() {
    let four = cell(Value::from_number(4.0).unwrap());
    assert_ne!(
        cell_fp("EndArrow", Some(&four)),
        cell_fp("EndArrow", Some(&cell(Value::from_number(4.5).unwrap()))),
        "a fraction is not a whole number"
    );
    assert_ne!(cell_fp("EndArrow", Some(&four)), cell_fp("EndArrow", None), "present against absent");
    assert_ne!(cell_fp("EndArrow", Some(&four)), cell_fp("BeginArrow", Some(&four)), "the name is part of it");
    assert_ne!(cell_fp("EndArrow", Some(&four)), cell_fp("EndArrow", Some(&cell(Value::from_number(5.0).unwrap()))));
    assert_eq!(cell_fp("FillForegnd", Some(&cell(Value::from_text("#FF0000")))), cell_fp("FillForegnd", Some(&cell(Value::from_text("#ff0000")))));
    assert_ne!(cell_fp("FillForegnd", Some(&cell(Value::from_text("#ff0000")))), cell_fp("FillForegnd", Some(&cell(Value::from_text("#ff0001")))));
    let formula = Cell::with_formula("THEMEVAL(\"AccentColor1\")", Some(Value::from_text("#4472c4")));
    assert_ne!(cell_fp("FillForegnd", Some(&formula)), cell_fp("FillForegnd", None));
    // A whole number is its integer up to a quadrillion (one under it, whole), and a number at it or past it is a decimal: the two are told apart by the digest.
    let integer = |n: f64| Digest::new("cell").text("X").text("integer").text(&format!("{n:.0}")).finish();
    let decimal = |n: f64| Digest::new("cell").text("X").text("number").text(&format!("{n:.6}")).finish();
    assert_eq!(cell_fp("X", Some(&cell(Value::from_number(999_999_999_999_999.0).unwrap()))), integer(999_999_999_999_999.0));
    assert_eq!(cell_fp("X", Some(&cell(Value::from_number(1e15).unwrap()))), decimal(1e15));
    assert_eq!(cell_fp("X", Some(&cell(Value::from_number(-1e15).unwrap()))), decimal(-1e15));
    assert_eq!(cell_fp("X", Some(&cell(Value::from_number(0.5).unwrap()))), decimal(0.5));
    // The unit is no part of it (it says how a value shows), and a whole number holds in any form.
    let mut inches = cell(Value::from_number(4.0).unwrap());
    inches.unit = Some("IN".into());
    assert_eq!(cell_fp("EndArrow", Some(&inches)), cell_fp("EndArrow", Some(&four)));
}
