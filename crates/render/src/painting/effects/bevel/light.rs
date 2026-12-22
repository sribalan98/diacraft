//! How much light a face takes: the share of its colour it shows and the highlight added to it.

/// How much light a face takes: the share of its colour it shows and the highlight added to it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Light {
    pub share: f64,
    pub gloss: f64,
}

impl Light {
    /// A face that shows its colour as it is.
    pub(super) const FULL: Light = Light { share: 1.0, gloss: 0.0 };

    /// The light halfway among `lights`: what is laid under faces of different light.
    pub(crate) fn mean(lights: &[Light]) -> Light {
        let count = lights.len().max(1) as f64;
        Light { share: lights.iter().map(|l| l.share).sum::<f64>() / count, gloss: lights.iter().map(|l| l.gloss).sum::<f64>() / count }
    }
}

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/render/src/painting/effects/bevel/light/kani_proofs.rs"]
mod kani_proofs;
