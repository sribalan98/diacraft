//! A probe as the window keeps it.

use egui::{Context, TextureHandle, TextureOptions};

use super::Probe;

/// A probe as the window keeps it.
#[derive(Clone)]
pub(super) enum Made {
    Picture(TextureHandle),
    NoPicture,
    Nothing,
}

impl Made {
    pub(super) fn of(ctx: &Context, name: String, probe: Probe) -> Made {
        match probe {
            Probe::Image(image) => Made::Picture(ctx.load_texture(name, image, TextureOptions::LINEAR)),
            Probe::NoPicture => Made::NoPicture,
            Probe::Nothing => Made::Nothing,
        }
    }

    pub(super) fn picture(&self) -> Option<TextureHandle> {
        match self {
            Made::Picture(texture) => Some(texture.clone()),
            Made::NoPicture | Made::Nothing => None,
        }
    }
}
