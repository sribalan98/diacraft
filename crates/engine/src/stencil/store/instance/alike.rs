//! What a new instance holds like the instance of its master before it is one allocation, held by both.
//!
//! [`localise_geometry`](crate::draw::localise_geometry) gives each member of an instance a copy of its master shape's geometry, every mark that is hidden among them, and the copies of two
//! instances of one size are equal. The drawing holds them once, as it does when it is opened from a file, and an edit of either instance copies what it writes.

use std::sync::Arc;

use diacraft_doc::{Document, ShapeRef};
use diacraft_sheetxml::model::SharedUnits;

use crate::draw::page_mut;

/// How many of the shapes before a new instance are looked at for one of its master: a drop is no walk of the page. An instance with none among them holds what it was given, and the next one finds it.
const MOST_LOOKED_AT: usize = 256;

/// Gives the new instance `at` of `page` and its members the sheets and sections of the last instance of the same master before it, in the place of equal ones of their own.
pub(crate) fn share_with_the_last(doc: &mut Document, page: u32, at: &ShapeRef) {
    let Some(slot) = at.path.first().and_then(|slot| usize::try_from(*slot).ok()) else { return };
    let Some(shapes) = doc.page(page).map(|page| &page.shapes) else { return };
    let Some(new) = shapes.get(slot).filter(|new| new.has_members()) else { return };
    let before = (0..slot).rev().take(MOST_LOOKED_AT).filter_map(|at| shapes.get(at));
    let Some(last) = before.filter(|shape| shape.has_members()).find(|shape| shape.master == new.master) else { return };
    let (mut last, mut new) = (Arc::clone(last), Arc::clone(new));
    // The units of the last instance are met first, so that the new one is given them.
    let mut units = SharedUnits::default();
    units.share(&mut last);
    units.share(&mut new);
    if let Some(place) = page_mut(doc, page).and_then(|page| page.shapes.get_mut(slot)) {
        *place = new;
    }
}
