//! What shapes share, in both parts: sections that are the same for many shapes, and each picture part's bytes.
//!
//! What is kept here outlives the shape it was made for, so each keeper says what it holds ([`Reader::holds_for_later`]), by what the reader charges for such a thing.

pub(super) mod picture_kinds;

use crate::read::elements::shapes::MOST_SHARED;
use crate::read::kept::stamps::TextStamps;
use crate::read::values::cells::FORMULA_NODE_BYTES;
use crate::read::{ITEM_BYTES, ITEMS_PER_CELL, Reader, cost};

use diacraft_doc::{Cells, FormulaSlot, Media, Passthrough, RawAttrs, Section};

use std::collections::HashMap;

use std::sync::Arc;

use picture_kinds::PictureKinds;

/// The most bytes a list of attributes or a name has to be shared by the pointer behind it.
pub(in crate::read) const MOST_INTERNED_BYTES: usize = 256;

/// The items the place of a thing kept here takes in its table, with the counts in front of it and the key's own allocation.
const PLACE: usize = 2;

/// The items of a picture's record: its name, its content type and the pointer to its bytes, behind a pointer of its own.
const PICTURE: usize = 4;

/// What shapes share, in both parts: sections that are the same for many shapes, and each picture part's bytes.
#[derive(Default)]
pub(crate) struct Shared {
    pub(super) rectangle: Option<Arc<Section>>,
    pub(super) connections: HashMap<SizeKey, Arc<Section>>,
    /// Each picture part a frame has named, by its name: its media, made once and shared by every frame that names it, or `None` when it
    /// did not fit the media budget (the budget only shrinks, so a later frame would not fit it either).
    pub(super) pictures: HashMap<String, Option<Arc<Media>>>,
    /// What the first bytes of each picture part say it is.
    pub(super) kinds: PictureKinds,
    /// The stamps of the text rows made so far.
    pub(in crate::read) text_stamps: TextStamps,
    /// The PNG that stands for each SVG or WebP picture a frame shows: the picture and its replacement.
    stand_ins: Vec<(Arc<Media>, Arc<Media>)>,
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
    pub(in crate::read) fn keep_attr_list(&mut self, r: &mut Reader, key: String, list: &RawAttrs) {
        if self.attr_lists.len() < MOST_SHARED {
            r.holds_for_later(PLACE.saturating_add(list.len().saturating_mul(2)).saturating_add(twice(key.len())));
            self.attr_lists.insert(key, list.clone());
        }
    }

    pub(in crate::read) fn kept_list(&self, key: &str) -> Option<Passthrough> {
        self.kept_lists.get(key).cloned()
    }

    pub(in crate::read) fn keep_kept_list(&mut self, r: &mut Reader, key: String, list: &Passthrough) {
        if self.kept_lists.len() < MOST_SHARED {
            // Each name and each value of an attribute follows a zero in the key; the element and the one child it may hold are the seven items beside them.
            let pieces = key.matches('\u{0}').count();
            r.holds_for_later(PLACE.saturating_add(7).saturating_add(pieces).saturating_add(twice(key.len())));
            self.kept_lists.insert(key, list.clone());
        }
    }

    pub(in crate::read) fn style_name(&self, name: &str) -> Option<Arc<str>> {
        self.style_names.get(name).cloned()
    }

    pub(in crate::read) fn keep_style_name(&mut self, r: &mut Reader, name: &Arc<str>) {
        if self.style_names.len() < MOST_SHARED && name.len() <= MOST_INTERNED_BYTES {
            r.holds_for_later(PLACE.saturating_add(twice(name.len())));
            self.style_names.insert(name.to_string(), Arc::clone(name));
        }
    }

    /// Keeps the geometry of a rectangle, the same for all of them.
    pub(super) fn keep_rectangle(&mut self, r: &mut Reader, section: &Arc<Section>) {
        r.holds_for_later(section_items(section));
        self.rectangle = Some(Arc::clone(section));
    }

    /// Keeps the connection rows of a size, while there is room for them (the most [`MOST_SHARED`] sizes).
    pub(super) fn keep_connections(&mut self, r: &mut Reader, key: SizeKey, section: &Arc<Section>) {
        if self.connections.len() < MOST_SHARED {
            r.holds_for_later(PLACE.saturating_add(section_items(section)));
            self.connections.insert(key, Arc::clone(section));
        }
    }

    /// Keeps the media of a picture part, or that it did not fit the budget. The bytes are the package's own, so what is held here is the name and the record.
    pub(super) fn keep_picture(&mut self, r: &mut Reader, name: String, made: Option<Arc<Media>>) {
        r.holds_for_later(PLACE.saturating_add(PICTURE).saturating_add(twice(name.len())));
        self.pictures.insert(name, made);
    }

    /// Keeps the PNG that stands for a picture, for the document to show it by: a read that keeps no shapes shows none.
    pub(super) fn keep_stand_in(&mut self, r: &mut Reader, original: &Arc<Media>, png: Media) {
        if r.keeps_shapes() {
            r.holds_for_later(PLACE.saturating_add(PICTURE).saturating_add(twice(png.part.len())));
            self.stand_ins.push((Arc::clone(original), Arc::new(png)));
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

/// The items of a text of `n` bytes held twice: by the thing itself and by the key it is found by.
fn twice(n: usize) -> usize {
    cost::text(n.saturating_mul(2)).div_ceil(ITEM_BYTES)
}

/// The items a section costs, by the prices of the reader: itself, its rows and their cells, and the trees of the formulas in them.
fn section_items(section: &Section) -> usize {
    let own = cost::SECTION.saturating_add(cost::SECTION_CELLS).saturating_add(cells_items(&section.cells));
    section.rows.iter().fold(own, |sum, row| sum.saturating_add(cost::ROW).saturating_add(cells_items(&row.cells)))
}

/// The items a map of cells costs beside the row or section that holds it.
fn cells_items(cells: &Cells) -> usize {
    let trees = cells.values().filter_map(|cell| match &cell.formula {
        FormulaSlot::Local(formula) => {
            let nodes = formula.node_count().saturating_mul(FORMULA_NODE_BYTES);
            Some(nodes.saturating_add(cost::text(formula.source.len())).div_ceil(ITEM_BYTES))
        }
        _ => None,
    });
    trees.fold(cells.len().saturating_mul(ITEMS_PER_CELL), usize::saturating_add)
}
