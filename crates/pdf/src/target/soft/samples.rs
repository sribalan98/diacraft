//! A picture of samples: grey or RGB, with or without a soft mask of its own.

use std::sync::Arc;

use craft_pdf::write::backend as krilla;
use krilla::image::{BitsPerComponent, CustomImage, ImageColorspace};

/// A picture of samples: grey or RGB, with or without a soft mask of its own.
#[derive(Clone, Hash)]
pub(super) struct Samples {
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) grey: bool,
    pub(super) color: Arc<Vec<u8>>,
    pub(super) alpha: Option<Arc<Vec<u8>>>,
}

impl CustomImage for Samples {
    fn color_channel(&self) -> &[u8] {
        &self.color
    }

    fn alpha_channel(&self) -> Option<&[u8]> {
        self.alpha.as_ref().map(|a| a.as_slice())
    }

    fn bits_per_component(&self) -> BitsPerComponent {
        BitsPerComponent::Eight
    }

    fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    fn icc_profile(&self) -> Option<&[u8]> {
        None
    }

    fn color_space(&self) -> ImageColorspace {
        if self.grey { ImageColorspace::Luma } else { ImageColorspace::Rgb }
    }
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/pdf/src/target/soft/samples/kani_proofs.rs"]
mod kani_proofs;
