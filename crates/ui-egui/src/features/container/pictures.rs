//! The pictures of the tiles of the designs, by design.

use crate::tile_pictures::TilePictures;

/// The pictures of the tiles of the designs, by design.
#[derive(Default)]
pub(super) struct Pictures {
    pub(super) kept: TilePictures<&'static str>,
}

impl std::fmt::Debug for Pictures {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Pictures").field("kept", &self.kept.len()).finish()
    }
}
