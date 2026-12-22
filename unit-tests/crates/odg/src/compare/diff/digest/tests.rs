use super::super::*;
use std::hash::Hasher;

#[test]
fn a_digest_holds_both_of_its_halves() {
    // The two SipHash states, started differently and fed the same, are the high and the low 64 bits: a digest is as strong as both.
    let mut d = Digest::new();
    d.put("draw:custom-shape");
    let (high, low) = (u128::from(d.0.finish()), u128::from(d.1.finish()));
    assert_ne!(high, low, "the two states were started differently");
    assert_eq!(d.finish() >> 64, high);
    assert_eq!(d.finish() & u128::from(u64::MAX), low);
}
