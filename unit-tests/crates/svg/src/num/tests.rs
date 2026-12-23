use base64::Engine as _;

use super::*;

#[test]
fn numbers_are_short_and_never_negative_zero() {
    assert_eq!(num(1.5, 3), "1.5");
    assert_eq!(num(2.0, 3), "2");
    assert_eq!(num(-0.0001, 3), "0");
    assert_eq!(num(1234.56789, 3), "1234.568");
    assert_eq!(num(f64::NAN, 3), "0");
    assert_eq!(num(f64::INFINITY, 3), "0");
    assert_eq!(num(100.0, 0), "100");
}

#[test]
fn base64_matches_the_standard_vectors() {
    for (bytes, coded) in base64_inputs() {
        assert_eq!(base64::engine::general_purpose::STANDARD.encode(&bytes), coded, "{} bytes", bytes.len());
    }
}

fn base64_inputs() -> Vec<(Vec<u8>, String)> {
    let mut cases: Vec<(Vec<u8>, String)> =
        [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foob", "Zm9vYg=="), ("fooba", "Zm9vYmE="), ("foobar", "Zm9vYmFy")]
            .into_iter()
            .map(|(plain, coded)| (plain.as_bytes().to_vec(), coded.to_owned()))
            .collect();
    cases.extend([(vec![0xFF], "/w==".to_owned()), (vec![0xFB, 0xFF], "+/8=".to_owned()), (vec![0xFB, 0xEF, 0xFF], "++//".to_owned())]);
    let large = b"abc".repeat(1000);
    cases.push((large.clone(), "YWJj".repeat(1000)));
    let mut padded = large;
    padded.push(b'a');
    cases.push((padded, format!("{}YQ==", "YWJj".repeat(1000))));
    cases
}

#[test]
fn text_is_escaped_and_forbidden_characters_become_spaces() {
    assert_eq!(escape("a<b & \"c\" 'd' >"), "a&lt;b &amp; &quot;c&quot; &apos;d&apos; &gt;");
    assert_eq!(escape("x\u{0}y\u{1B}z\u{FFFE}"), "x y z ");
    assert_eq!(escape("tab\there"), "tab\there");
}
