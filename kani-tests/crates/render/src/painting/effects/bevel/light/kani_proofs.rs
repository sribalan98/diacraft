//! Kani proof of the veil that stands for a bevel's light over a picture (`veil`), for **every** [`Light`], NaN and the infinities included: none
//! exactly when its alpha rounds to 0, else black for a share below 1 and white above it. `bevel/kani_proofs.rs` proves the light itself.

use diacraft_color::Rgba;

use super::*;
use crate::painting::effects::bevel::veil;

/// `veil` for **every** light, NaN and the infinities included: no veil exactly when the share is NaN or its alpha rounds to 0 (the share within half a step of 255 of 1);
/// a veil is never clear, and it is black for a share below 1 and white above it; a share of 0 or less is opaque black, and one of 2 or more opaque white.
#[kani::proof]
fn a_pictures_veil_is_none_exactly_when_its_alpha_rounds_to_0() {
    let light = Light { share: kani::any(), gloss: kani::any() };
    let got = veil(light);
    let off = (light.share - 1.0).abs();
    assert!(got.is_none() == (light.share.is_nan() || off * 255.0 < 0.5));
    if let Some(colour) = got {
        assert!(colour.a > 0);
        let side = if light.share < 1.0 { Rgba::BLACK } else { Rgba::WHITE };
        assert!(colour == Rgba { a: colour.a, ..side });
        if light.share <= 0.0 {
            assert!(colour == Rgba::BLACK);
        }
        if light.share >= 2.0 {
            assert!(colour == Rgba::WHITE);
        }
    }
    kani::cover!(light.share.is_nan(), "a share that is no number");
    kani::cover!((light.share != 1.0) & got.is_none(), "a share too near 1 to veil");
    kani::cover!(got.is_some_and(|c| (c.a > 0) & (c.a < 255) & (c.r == 255)), "a faint white veil");
}
