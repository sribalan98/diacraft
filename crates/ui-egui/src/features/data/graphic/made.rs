//! A probe as the window keeps it.

use diacraft_engine::stencil::store::{LoadState, load_state};
use egui::{Context, TextureHandle, TextureOptions};

use super::Probe;

/// A probe as the window keeps it.
#[derive(Clone)]
pub(super) enum Made {
    Picture(TextureHandle),
    NoPicture,
    Nothing,
    /// It needs the file of this stencil, which has not come: the probe is made again once it has.
    Waits(String),
}

impl Made {
    pub(super) fn of(ctx: &Context, name: String, probe: Probe) -> Made {
        match probe {
            Probe::Image(image) => Made::Picture(ctx.load_texture(name, image, TextureOptions::LINEAR)),
            Probe::NoPicture => Made::NoPicture,
            Probe::Nothing => Made::Nothing,
            Probe::NotLoaded(stencil) => {
                // The engine noted the stencil as wanted: the next frame tells the host.
                ctx.request_repaint();
                Made::Waits(stencil)
            }
        }
    }

    /// Whether it is still what a probe would find.
    pub(super) fn stands(&self) -> bool {
        match self {
            Made::Waits(stencil) => load_state(stencil) != LoadState::Ready,
            Made::Picture(_) | Made::NoPicture | Made::Nothing => true,
        }
    }

    pub(super) fn picture(&self) -> Option<TextureHandle> {
        match self {
            Made::Picture(texture) => Some(texture.clone()),
            Made::NoPicture | Made::Nothing | Made::Waits(_) => None,
        }
    }
}
