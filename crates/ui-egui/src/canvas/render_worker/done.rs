//! The answer to a [`Job`](crate::canvas::render_worker::Job).

use std::time::Duration;

use diacraft_render::Rendered;
use egui::ColorImage;

pub struct Done {
    pub serial: u64,
    /// How long drawing took.
    pub took: Duration,
    /// The picture, or the message of the panic that stopped it. The pixels were taken out ([`Done::image`]), so `rgba_premul` is empty;
    /// the size and what was left out are here.
    pub result: Result<Rendered, String>,
    /// The picture as an egui image, made on the worker's thread. `None` for a frame that was stopped, refused or failed.
    pub image: Option<ColorImage>,
    /// How many pixels of the picture are not clear (counted on the worker's thread).
    pub lit: usize,
}

impl Done {
    /// An answer that is a failure or has no picture.
    pub(super) fn bare(serial: u64, took: Duration, result: Result<Rendered, String>) -> Done {
        Done { serial, took, result, image: None, lit: 0 }
    }
}
