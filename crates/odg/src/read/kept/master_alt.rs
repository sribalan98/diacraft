//! The title and the description a shape takes from its master.
//!
//! An `.odg` has no masters, so a shape is written with the title and the description it shows, its master's where it has none of its own. A shape whose `User` section rides in
//! DiaCraft's data is read with that section and is given a row for each text of its element that the section lacks (`Alt::reconcile`): the text may be one that another program added.
//! **A row that says what the master says is taken out again**, once the masters are read: the shape shows the same text without it, and it is the shape that was saved. A text that
//! another program changed is not the master's, and its row stays. **Work**: one walk of each page that has such a shape, and what [`links`](super::links) charges for the masters.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::alt_text::SECTION;
use diacraft_doc::{Document, SectionKey};

use super::links::{ShapeMaps, find, shape_at};
use crate::error::OdgError;
use crate::index::ShapeIndex;
use crate::read::Reader;
use crate::write::splice::shapes::alt::own;

/// Takes the rows of alternative text that say what the shape's master says out of the shapes the read gave them to (see the module documentation).
pub(in crate::read) fn leave_to_master(r: &mut Reader, doc: &mut Document, index: &mut ShapeIndex) -> Result<(), OdgError> {
    let Document { masters, pages, .. } = doc;
    let mut by_id: Option<HashMap<u32, usize>> = None;
    for at in 0..index.pages() {
        let noted = index.take_given_alt(at);
        let Some(page) = pages.get_mut(at).filter(|_| !noted.is_empty()) else { continue };
        r.take_items(noted.len())?;
        if by_id.is_none() {
            r.take_items(masters.len())?;
            by_id = Some(masters.iter().enumerate().map(|(i, m)| (m.id, i)).collect());
        }
        let links = noted.iter().map(|given| (given.id, given.link)).collect();
        let rows_of: HashMap<u32, Vec<&'static str>> = noted.into_iter().map(|given| (given.id, given.rows)).collect();
        let hits = find(r, &page.shapes, &links)?;
        let mut maps = ShapeMaps::new();
        let page = Arc::make_mut(page);
        for hit in hits {
            let place = by_id.as_ref().zip(hit.master).and_then(|(by_id, id)| by_id.get(&id));
            let Some(master) = place.and_then(|i| masters.get(*i)) else { continue };
            let Some(source) = hit.source(r, master, &mut maps)? else { continue };
            let Some(shape) = shape_at(&mut page.shapes, &hit.path) else { continue };
            let given = rows_of.get(&shape.id).map_or(&[][..], Vec::as_slice);
            let same: Vec<&str> = given.iter().copied().filter(|name| own(&source.sheet, name) == own(&shape.sheet, name)).collect();
            if same.is_empty() {
                continue;
            }
            let section = Arc::make_mut(&mut shape.sheet).section_mut(&SectionKey::new(SECTION, None)).map_err(OdgError::Model)?;
            r.take_items(section.rows.len())?;
            section.retain_rows(|row| !row.name.as_deref().is_some_and(|name| same.contains(&name)));
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/read/kept/master_alt/tests.rs"]
mod tests;
