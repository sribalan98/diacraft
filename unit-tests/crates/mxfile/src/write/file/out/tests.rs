use super::*;

/// RFC 4648 §10's vectors and the padding cases.
#[test]
fn base64_is_the_standards() {
    for (bytes, text) in base64_inputs() {
        assert_eq!(base64::engine::general_purpose::STANDARD.encode(&bytes), text, "{} bytes", bytes.len());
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
