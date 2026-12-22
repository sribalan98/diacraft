//! The visibility of a page's layers, read once for a call: the hidden (a shape that lists layers is hidden when every one it lists is).

use std::collections::HashMap;

use diacraft_doc::{Document, Owner, Shape, SheetRef};

use crate::draw::layers::{self, Layer};
use crate::draw::read::Reader;

/// The visibility of a page's layers, read once for a call: the hidden (a shape that lists layers is hidden when every one it lists is).
#[derive(Debug, Default)]
pub(crate) struct HiddenLayers {
    /// Each layer's `IX` and whether it is shown.
    shown: HashMap<u32, bool>,
    any_hidden: bool,
}

impl HiddenLayers {
    /// The layers of a page (a master's, a page that is not there and a table of more than [`layers::MAX_LAYERS`] rows have none: they hide nothing).
    pub(crate) fn of(doc: &Document, owner: Owner) -> HiddenLayers {
        let Owner::Page(page) = owner else { return HiddenLayers::default() };
        let table: Vec<Layer> = layers::read_layers(doc, page).unwrap_or_default();
        HiddenLayers { any_hidden: table.iter().any(|l| !l.visible), shown: table.iter().map(|l| (l.ix, l.visible)).collect() }
    }

    /// Whether the layers the shape at `at` is on (its own `LayerMember`) are all hidden. A list that is a formula and no saved value is what the formula works
    /// out to, through `reader`; a list over the most one may be is on no layer.
    pub(crate) fn hides(&self, reader: &Reader<'_>, at: &SheetRef, shape: &Shape) -> bool {
        if !self.any_hidden {
            return false;
        }
        let mut on_one = false;
        let list = layers::shape_layers_worked(reader.worked(), || at.clone(), shape, &mut layers::MemberBudget::default());
        for ix in list.unwrap_or_default() {
            match self.shown.get(&ix) {
                Some(true) => return false,
                Some(false) => on_one = true,
                // A list that names no row of the table names no layer.
                None => {}
            }
        }
        on_one
    }
}
