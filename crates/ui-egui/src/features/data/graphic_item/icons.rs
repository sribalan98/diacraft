//! The pictures of the icons of the sets, made as they are first drawn, by style and number (1 to 5).

use std::collections::HashMap;
use std::fmt;

use diacraft_engine::draw::data_graphic::own_icon_page;
use diacraft_engine::stencil::store::{LoadState, file_of, load_state};
use egui::{Context, TextureHandle, TextureOptions};

use super::{icon_image, slug};

/// The pictures of the icons of the sets, made as they are first drawn, by style and number (1 to 5).
#[derive(Clone, Default)]
pub(super) struct Icons(pub(super) HashMap<(String, usize), Option<TextureHandle>>);

impl Icons {
    /// The picture of icon `number` of the set `style`, `pixels` across before it is cut, or `None` where there is none. While the file of the
    /// stencil it needs has not come, nothing is kept; and nothing is tried while the file is on its way or could not be had, so that it is not
    /// asked for again.
    pub(super) fn picture(&mut self, ctx: &Context, style: &str, number: usize, pixels: u32) -> Option<TextureHandle> {
        if let Some(kept) = self.0.get(&(style.to_owned(), number)) {
            return kept.clone();
        }
        let state = || file_of(&format!("icon-sets.{}", slug(style))).map(load_state);
        let waited = || matches!(state(), Some(LoadState::Loading | LoadState::Failed(_))) && own_icon_page(style, number).is_none();
        if waited() {
            return None;
        }
        let picture = icon_image(style, number, pixels)
            .map(|image| ctx.load_texture(format!("data-graphic-icon-{}-{number}", slug(style)), image, TextureOptions::LINEAR));
        if picture.is_some() || matches!(state(), None | Some(LoadState::Ready)) {
            self.0.insert((style.to_owned(), number), picture.clone());
        }
        picture
    }
}

impl fmt::Debug for Icons {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Icons").field(&self.0.len()).finish()
    }
}
