//! What shapes share, in both parts: sections that are the same for many shapes, and each picture part's bytes.

use crate::read::elements::shapes::MOST_SHARED;

use diacraft_doc::{Media, Passthrough, RawAttrs, Section};

use std::collections::HashMap;

use std::sync::Arc;

/// The most bytes a list of attributes or a name has to be shared by the pointer behind it.
pub(in crate::read) const MOST_INTERNED_BYTES: usize = 256;

/// What shapes share, in both parts: sections that are the same for many shapes, and each picture part's bytes.
#[derive(Default)]
pub(crate) struct Shared {
    pub(super) rectangle: Option<Arc<Section>>,
    pub(super) connections: HashMap<SizeKey, Arc<Section>>,
    /// Each picture part a frame has named, by its name: its media, made once and shared by every frame that names it, or `None` when it
    /// did not fit the media budget (the budget only shrinks, so a later frame would not fit it either).
    pub(super) pictures: HashMap<String, Option<Arc<Media>>>,
    /// The PNG that stands for each SVG or WebP picture a frame shows: the picture and its replacement.
    pub(super) stand_ins: Vec<(Arc<Media>, Arc<Media>)>,
    /// Short lists of attributes that a held value repeats (a layer's name on every shape), by their text: one list behind a pointer for every shape that holds it.
    attr_lists: HashMap<String, RawAttrs>,
    /// The names of the automatic styles shapes named, shared.
    style_names: HashMap<String, Arc<str>>,
    /// Short kept elements of a plain shape's outline, by their text, shared.
    kept_lists: HashMap<String, Passthrough>,
}

/// The size of a shape's frame and the units of its `Width` and `Height`: the key its connection rows are shared by.
type SizeKey = (u64, u64, Option<&'static str>, Option<&'static str>);

impl Shared {
    pub(in crate::read) fn attr_lists(&self) -> &HashMap<String, RawAttrs> {
        &self.attr_lists
    }

    /// Keeps an interned list, while there is room for it (the most [`MOST_SHARED`]).
    pub(in crate::read) fn keep_attr_list(&mut self, key: String, list: &RawAttrs) {
        if self.attr_lists.len() < MOST_SHARED {
            self.attr_lists.insert(key, list.clone());
        }
    }

    pub(in crate::read) fn kept_list(&self, key: &str) -> Option<Passthrough> {
        self.kept_lists.get(key).cloned()
    }

    pub(in crate::read) fn keep_kept_list(&mut self, key: String, list: &Passthrough) {
        if self.kept_lists.len() < MOST_SHARED {
            self.kept_lists.insert(key, list.clone());
        }
    }

    pub(in crate::read) fn style_name(&self, name: &str) -> Option<Arc<str>> {
        self.style_names.get(name).cloned()
    }

    pub(in crate::read) fn keep_style_name(&mut self, name: &Arc<str>) {
        if self.style_names.len() < MOST_SHARED && name.len() <= MOST_INTERNED_BYTES {
            self.style_names.insert(name.to_string(), Arc::clone(name));
        }
    }
}

impl Shared {
    /// The stand-ins met, taken out.
    pub(in crate::read) fn take_stand_ins(&mut self) -> Vec<(Arc<Media>, Arc<Media>)> {
        std::mem::take(&mut self.stand_ins)
    }

    /// The names of the package entries a frame's picture was made of: the entries the model holds as pictures, and so not as parts of the package.
    pub(in crate::read) fn picture_entries(&self) -> impl Iterator<Item = &str> {
        self.pictures.iter().filter(|(_, made)| made.is_some()).map(|(name, _)| name.as_str())
    }
}
