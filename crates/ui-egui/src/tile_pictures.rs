//! The pictures of the tiles of the galleries: a sample drawing drawn by the renderer at the pixels of a tile, as a texture, and the cache that keeps such pictures.

use std::collections::HashMap;
use std::hash::Hash;

use diacraft_engine::doc::Document;
use diacraft_render::{Renderer, View};
use egui::{ColorImage, Context, TextureHandle, TextureOptions};

/// The pictures of a gallery's tiles, by what each shows, all drawn at one width in pixels. A zoom or a screen of another scale asks for another width: the pictures of the
/// width before are then let go, so that a gallery holds one set.
pub(crate) struct TilePictures<K, V = TextureHandle> {
    width: u32,
    kept: HashMap<K, V>,
}

impl<K: Hash + Eq, V> TilePictures<K, V> {
    /// The picture kept under `key`, when it was drawn `width` pixels wide.
    pub(crate) fn get(&self, width: u32, key: &K) -> Option<&V> {
        if self.width == width { self.kept.get(key) } else { None }
    }

    /// Keeps `picture`, drawn `width` pixels wide, under `key`.
    pub(crate) fn keep(&mut self, width: u32, key: K, picture: V) {
        if self.width != width {
            self.kept.clear();
            self.width = width;
        }
        self.kept.insert(key, picture);
    }

    /// The picture kept under `key` at `width`, or else the one `draw` makes, which is then kept. One that cannot be drawn is not kept, and is drawn again when asked again.
    pub(crate) fn kept_or(&mut self, width: u32, key: K, draw: impl FnOnce() -> Option<V>) -> Option<V>
    where
        V: Clone,
    {
        if let Some(kept) = self.get(width, &key) {
            return Some(kept.clone());
        }
        let made = draw()?;
        self.keep(width, key, made.clone());
        Some(made)
    }

    /// How many pictures are kept.
    pub(crate) fn len(&self) -> usize {
        self.kept.len()
    }
}

impl<K, V> Default for TilePictures<K, V> {
    fn default() -> Self {
        Self { width: 0, kept: HashMap::new() }
    }
}

/// The first page of `doc` that is no background, drawn at the pixels to the inch that `zoom` gives for it, as a texture called `name`. → `None` when it cannot be drawn:
/// there is no such page, no zoom for it, or the renderer gives no whole picture.
pub(crate) fn tile_picture(
    ctx: &Context,
    renderer: &mut Renderer,
    doc: &Document,
    zoom: impl FnOnce(u32) -> Option<f64>,
    name: String,
) -> Option<TextureHandle> {
    let page = doc.first_foreground_page()?.id;
    let view = View::fit_page(doc, page, zoom(page)?)?;
    let rendered = renderer.render(doc, page, &view);
    let size = [usize::try_from(rendered.width).ok()?, usize::try_from(rendered.height).ok()?];
    if size[0] == 0 || size[1] == 0 || rendered.rgba_premul.len() != size[0].checked_mul(size[1])?.checked_mul(4)? {
        return None;
    }
    Some(ctx.load_texture(name, ColorImage::from_rgba_premultiplied(size, &rendered.rgba_premul), TextureOptions::LINEAR))
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/ui-egui/src/tile_pictures/tests.rs"]
mod tests;
