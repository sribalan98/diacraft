//! Kani proof of the marker that names one of a recovery slot's two copies ([`Checkpoint::of_byte`]), for **every** byte: only `0` and `1` name a
//! copy, each gives its byte back, and each copy's alternate is the other.

use super::Checkpoint;

/// A marker's byte names a pair only when it is `0` or `1`; the pair's own byte names it again, and its other pair is never itself and leads back to it.
#[kani::proof]
fn a_marker_byte_names_a_pair_only_when_it_is_zero_or_one() {
    let byte: u8 = kani::any();
    match Checkpoint::of_byte(byte) {
        Some(pair) => {
            assert!(byte == b'0' || byte == b'1');
            assert!(pair.byte() == byte);
            assert!(pair.alternate() != pair);
            assert!(pair.alternate().alternate() == pair);
        }
        None => {
            assert!(byte != b'0' && byte != b'1');
        }
    }
    kani::cover!(Checkpoint::of_byte(byte).is_some(), "a marker that names a pair");
}
