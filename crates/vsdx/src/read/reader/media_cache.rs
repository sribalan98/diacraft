//! The pictures copied into the model, by the part they came from.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::Media;

/// The pictures copied into the model, by the part they came from.
#[derive(Default)]
pub(crate) struct MediaCache {
    /// A part as a picture, by folded name: loaded once however many shapes show it.
    images: HashMap<String, Option<Arc<Media>>>,
    /// The picture an unsupported target (an embedded object) falls back to, by the folded name of the target.
    fallbacks: HashMap<String, Option<Arc<Media>>>,
    /// Bytes of pictures copied so far.
    pub bytes: u64,
}

impl MediaCache {
    pub(crate) fn image(&self, folded: &str) -> Option<&Option<Arc<Media>>> {
        self.images.get(folded)
    }

    pub(crate) fn put_image(&mut self, folded: String, media: Option<Arc<Media>>) {
        self.images.insert(folded, media);
    }

    pub(crate) fn fallback(&self, folded: &str) -> Option<&Option<Arc<Media>>> {
        self.fallbacks.get(folded)
    }

    pub(crate) fn put_fallback(&mut self, folded: String, media: Option<Arc<Media>>) {
        self.fallbacks.insert(folded, media);
    }

    /// The folded names of the parts that were loaded as pictures.
    pub(crate) fn loaded(&self) -> impl Iterator<Item = &str> {
        self.images.iter().filter(|(_, media)| media.is_some()).map(|(name, _)| name.as_str())
    }

    /// How many entries the table of pictures has, for pricing a walk of it.
    pub(crate) fn entries(&self) -> usize {
        self.images.len()
    }
}
