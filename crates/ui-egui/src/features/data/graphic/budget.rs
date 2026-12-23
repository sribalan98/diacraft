//! How the pictures of the gallery's tiles are made: a few in a frame, so that the menu is drawn at once and the rest of the tiles get theirs in the
//! frames that follow. A tile is kept once it is made.

use std::collections::HashMap;
use std::hash::Hash;

use egui::{Context, TextureHandle};

use super::{Made, Probe};

/// The most pictures made in one frame.
const PICTURES_A_FRAME: usize = 3;

/// The count of the pictures made in a frame.
#[derive(Default)]
pub(super) struct Budget {
    /// The pass the count is for.
    pass: u64,
    /// The pictures made in that pass.
    made: usize,
    /// The last pass a picture was left for a later one in.
    pub(super) left: Option<u64>,
    /// The designs that could not be drawn, each with the drawing it was tried for.
    failed: HashMap<(&'static str, u32), (u64, u64)>,
}

impl Budget {
    /// Whether another picture may be made in this frame. Where not, another frame is asked for.
    pub(super) fn take(&mut self, ctx: &Context) -> bool {
        let pass = ctx.cumulative_pass_nr();
        if self.pass != pass {
            (self.pass, self.made) = (pass, 0);
        }
        if self.made >= PICTURES_A_FRAME {
            self.left = Some(pass);
            ctx.request_repaint();
            return false;
        }
        self.made += 1;
        crate::work::count(|w| w.tile_pictures_made += 1);
        true
    }

    /// The picture of a design kept under `key`; else the one `draw` makes, kept, when this frame has room for it. A design that could not be drawn is tried
    /// again only once the drawing (`drawing` names it) has changed, so that it takes no turn of the frames that follow and asks for none.
    pub(super) fn design(
        &mut self,
        kept: &mut HashMap<(&'static str, u32), TextureHandle>,
        key: (&'static str, u32),
        drawing: (u64, u64),
        ctx: &Context,
        draw: impl FnOnce() -> Option<TextureHandle>,
    ) -> Option<TextureHandle> {
        if let Some(picture) = kept.get(&key) {
            return Some(picture.clone());
        }
        if self.failed.get(&key) == Some(&drawing) || !self.take(ctx) {
            return None;
        }
        let made = draw();
        match &made {
            Some(picture) => {
                kept.insert(key, picture.clone());
            }
            None => {
                self.failed.insert(key, drawing);
            }
        }
        made
    }

    /// The tile kept under `key`; else the one `probe` finds, named `name`, and kept, when this frame has room for it. A tile that is left for a
    /// later frame looks as one whose picture is not there.
    pub(super) fn tile<K: Eq + Hash>(
        &mut self,
        kept: &mut HashMap<K, Made>,
        key: K,
        ctx: &Context,
        name: impl FnOnce() -> String,
        probe: impl FnOnce() -> Probe,
    ) -> Made {
        if let Some(made) = kept.get(&key).filter(|made| made.stands()) {
            return made.clone();
        }
        if !self.take(ctx) {
            return Made::NoPicture;
        }
        let made = Made::of(ctx, name(), probe());
        kept.insert(key, made.clone());
        made
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/features/data/graphic/budget/tests.rs"]
mod tests;
