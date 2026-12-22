//! Kani proof harness for the charge of a part made on a thread (`expected_bytes`). Run with `cargo xtask kani` (`docs/proofs.md`, "Run them").

use super::expected_bytes;

/// `save::expected_bytes` (what a part made on a thread is charged and held to) for **every** count of shapes at its top: 4 KiB a shape, and never less than 256 KiB;
/// the largest number where the product passes it.
#[kani::proof]
fn a_part_made_on_a_thread_is_charged_four_kibibytes_a_shape_and_at_least_a_quarter_mebibyte() {
    let shapes: usize = kani::any();
    let got = u128::from(expected_bytes(shapes));
    let product = (shapes as u128 * 4096).min(u128::from(u64::MAX));
    assert!(got == product.max(256 * 1024));
    kani::cover!(got == 256 * 1024, "a part of few shapes");
    kani::cover!(got == u128::from(u64::MAX), "a product past the largest number");
}
