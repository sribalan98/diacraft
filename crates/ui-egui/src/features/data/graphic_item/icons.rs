//! The pictures of the icons of the sets, made as they are first drawn, by style and number (1 to 5).

use std::collections::HashMap;
use std::fmt;

use egui::TextureHandle;

/// The pictures of the icons of the sets, made as they are first drawn, by style and number (1 to 5).
#[derive(Clone, Default)]
pub(super) struct Icons(pub(super) HashMap<(String, usize), Option<TextureHandle>>);

impl fmt::Debug for Icons {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Icons").field(&self.0.len()).finish()
    }
}
