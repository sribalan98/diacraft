//! The pictures of the tiles of the designs, by design and by the pixels they were drawn at.

use std::collections::HashMap;

use egui::TextureHandle;

/// The pictures of the tiles of the designs, by design and by the pixels they were drawn at.
#[derive(Default)]
pub(super) struct Pictures {
    pub(super) kept: HashMap<(&'static str, u32), TextureHandle>,
}

impl std::fmt::Debug for Pictures {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Pictures").field("kept", &self.kept.len()).finish()
    }
}
