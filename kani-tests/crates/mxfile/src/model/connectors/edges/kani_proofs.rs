//! Kani proof harness for the admission of a connector label's saved anchor (`Anchor::from_components`, `model/connectors/edges.rs`): the four `User` cells are
//! taken together or not at all. Run with `cargo xtask kani` (`docs/proofs.md`, "Run them").

use crate::report::Anchor;

/// Every bit pattern can reach the admission check: zero of either sign is a valid fraction, and
/// the first positive subnormal is already a nonzero offset. Admit or reject the tuple as a whole.
#[kani::proof]
fn saved_anchor_admits_exactly_valid_components() {
    let [t, d, x, y] = kani::any::<[u64; 4]>().map(f64::from_bits);
    let anchor = Anchor::from_components(t, d, (x, y));
    let valid_distances = d.is_finite() && x.is_finite() && y.is_finite();
    if let Some(anchor) = anchor {
        assert!(t.is_finite() && t >= 0.0 && t <= 1.0 && valid_distances);
        assert_eq!([anchor.t.to_bits(), anchor.d.to_bits(), anchor.offset.0.to_bits(), anchor.offset.1.to_bits()], [t, d, x, y].map(f64::to_bits));
        kani::cover!(t.to_bits() == (-0.0_f64).to_bits(), "a negative-zero fraction");
        kani::cover!(t.to_bits() == 0 && x.to_bits() == 1, "positive zero with a subnormal offset");
        kani::cover!(t == 1.0 && d < 0.0, "the endpoint with a signed side distance");
        kani::cover!(t > 0.0 && t < 1.0 && y < 0.0, "an interior fraction with a negative page offset");
    } else {
        assert!(t.is_nan() || t < 0.0 || t > 1.0 || !valid_distances);
        kani::cover!(valid_distances && t.is_nan(), "NaN fraction alone");
        kani::cover!(valid_distances && t < 0.0, "fraction below zero alone");
        kani::cover!(valid_distances && t > 1.0, "fraction above one alone");
        kani::cover!((t == 0.5) & d.is_nan() & x.is_finite() & y.is_finite(), "NaN side distance alone");
        kani::cover!((t == 0.5) & d.is_finite() & (x == f64::INFINITY) & y.is_finite(), "positive infinite x offset alone");
        kani::cover!((t == 0.5) & d.is_finite() & x.is_finite() & (y == f64::NEG_INFINITY), "negative infinite y offset alone");
    }
}
