//! The order of the sections of a style sheet (item 6). The reader puts a style sheet together from two places: the sections the file's own markup says come first, in the
//! order the reader makes them, and those of the style's entry in DiaCraft's document file come after them. A drawing whose style sheet has them in another order (a root style of a VSDX file with its
//! gradient before its paragraph) says its own in the entry's `order`.

use std::collections::HashMap;

use diacraft_doc::{MAX_SECTIONS_PER_SHEET, Section, SectionKey, Sheet};
use diacraft_sort::SharedSort as _;

use super::names::Gone;
use crate::error::OdgError;
use crate::read::Reader;

fn key(section: &Section) -> SectionKey {
    SectionKey { name: section.name.clone(), ix: section.ix }
}

/// The value of `order` for a style sheet `model` whose markup gives the reader `native`: its sections in their order, each as the token that names it in `gone`. `None` where the reader puts them in
/// that order itself, and for a sheet that holds two sections of one key, which no token tells apart.
pub(super) fn said(model: &Sheet, native: &Sheet) -> Option<String> {
    let mut places: HashMap<SectionKey, usize> = HashMap::with_capacity(model.sections.len());
    for (at, section) in model.sections.iter().enumerate() {
        if places.insert(key(section), at).is_some() {
            return None;
        }
    }
    // The markup's sections that the model has stand first in the sheet read, and the rest follow in the model's own order: the two agree when the markup's are the model's first, one after another.
    let agrees = native.sections.iter().filter_map(|s| places.get(&key(s))).enumerate().all(|(nth, &at)| nth == at);
    (!agrees).then(|| model.sections.iter().map(|s| Gone::Section(key(s)).token()).collect::<Vec<_>>().join(" "))
}

/// Puts the sections of `sheet` in the order the entry says (`order`). A section it does not name (another program gave the style one) stands after those it does, a token that names no section or one the
/// sheet lacks is nothing, and the first token of a section counts. At most as many tokens are read as a sheet holds sections, and each is an item, as each section put in its place is.
pub(super) fn put(r: &mut Reader<'_>, sheet: &mut Sheet, order: Option<&str>) -> Result<(), OdgError> {
    let Some(order) = order else { return Ok(()) };
    let tokens = order.split_ascii_whitespace().take(MAX_SECTIONS_PER_SHEET);
    r.take_items(tokens.clone().count().saturating_add(sheet.sections.len()))?;
    let mut places: HashMap<SectionKey, usize> = HashMap::new();
    for (at, token) in tokens.enumerate() {
        if let Some(Gone::Section(named)) = Gone::parse(token) {
            places.entry(named).or_insert(at);
        }
    }
    sheet.sections.shared_sort_by_cached_key(|s| places.get(&key(s)).copied().unwrap_or(usize::MAX));
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/ext/docfile/section_order/tests.rs"]
mod tests;
