//! The file's identifier: SHA-256, against the published vectors and the block boundaries.

use diacraft_calc::Native;
use diacraft_vsdx::Limits;
use sha2::{Digest, Sha256};

use super::super::file::report;

#[test]
fn sha256_matches_the_published_vectors_and_the_block_boundaries() {
    let control = super::native_control();
    let hash = |data: &[u8]| report(data, &Limits::default(), None, &mut Native, &control).sha256;
    assert_eq!(hash(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    assert_eq!(hash(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    assert_eq!(hash(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"), "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1");
    for (n, digest) in [
        (1usize, "084fed08b978af4d7d196a7446a86b58009e636b611db16211b65a9aadff29c5"),
        (55, "e7313d333c272e639f790978283f9eb392e843d0f29b7016828bb1daa4aac70b"),
        (56, "4324d65f3c103567f5589c710bc08f8523f929a9272e3af36fc968e52abc6c27"),
        (63, "81c80242132f230c3bd41b3e63bbcff16107339549214a99614ff26664625055"),
        (64, "39e3d7b6b5d075d37d053ad89b24b41bef4f3c29760c84447cab3f3be1882241"),
        (65, "aacca6ff74fdbb296d165a45cecfa04e5127bc008770fbbdd48006f2d2fae95e"),
        (119, "9ce7368e4daf32341631b492e80359dc9f594b48453cd0dd5bf0b19279cc177e"),
        (120, "7836b787757e95e58b3ca5aec90b1b004e8deba1e50e9675af9cabf1a13a04b5"),
        (128, "d2742f1f4ac6bb7ca2b239ee18402ba8b3f9f8e652d2a72973c2b9ba11c08cf6"),
        (1000, "1e9bc38cbf860b9ec31918b065f9b52476c549a782e0e7990bed8ce3868d2371"),
    ] {
        let data: Vec<u8> = (0..n).map(|i| u8::try_from((i * 7 + 3) % 256).expect("the byte value fits a u8")).collect();
        assert_eq!(hash(&data), digest, "{n} bytes");
    }
    assert_eq!(hash(&vec![b'a'; 1_000_000]), "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0");
}

fn padding_and_bulk_inputs() -> Vec<Vec<u8>> {
    let mut inputs = vec![Vec::new()];
    for n in [1usize, 2, 3, 55, 56, 63, 64, 65] {
        inputs.push((0..n).map(|i| u8::try_from((i * 7 + 3) % 256).expect("the byte value fits a u8")).collect());
    }
    inputs.push(vec![b'a'; 1 << 20]);
    inputs
}

#[test]
fn the_oracles_sha256_agrees_with_sha2_over_the_padding_and_bulk_inputs() {
    let control = super::native_control();
    for data in padding_and_bulk_inputs() {
        let expected: String = Sha256::digest(&data).iter().map(|byte| format!("{byte:02x}")).collect();
        let r = report(&data, &Limits::default(), None, &mut Native, &control);
        assert_eq!(r.sha256, expected, "{} bytes", data.len());
    }
}
