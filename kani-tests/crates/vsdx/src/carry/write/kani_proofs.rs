//! Kani proofs of the cap of a part of DiaCraft's that the carrier writes (`too_large`). Run with `cargo xtask kani` (`docs/proofs.md`, "Run them").

use super::too_large;

/// `too_large`: a part of DiaCraft's of any length is past the package's cap exactly when it is longer than `MAX_PART_BYTES`; **one byte over is over**.
#[kani::proof]
fn a_carried_part_is_too_large_exactly_when_it_is_past_the_packages_cap() {
    let len: usize = kani::any();
    let cap = diacraft_container::limits::MAX_PART_BYTES;
    assert!(too_large(len) == (len as u64 > cap));
    assert!(!too_large(cap as usize) && too_large(cap as usize + 1));
}
