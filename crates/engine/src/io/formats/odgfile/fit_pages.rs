//! The pages of a drawing as an `.odg` can hold them: [`fit_pages`] hands both saves a copy in which every page has a size, every `BackPage` names a background page and one page at least is no
//! background (`docs/commands/file.md`).
//!
//! A file may hold pages an `.odg` has no form for: a page without a width or a height, which is drawn on no paper; a `BackPage` that names nothing, which draws nothing;
//! and background pages alone. None of them is a reason to refuse the drawing. **What is written in place of each is told among the warnings of every save**, and the drawing in hand
//! stays as it is. **The copy follows from the drawing alone**, so each save of one drawing is given one copy, and a save with no edit stays one.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, MAX_PAGES, Page, RawAttrs, SheetRef, Value};

use crate::draw::{Reader, units_per_inch};

/// The paper of a page that says none, in inches: US Letter, held upright.
const PAPER: [(&str, f64); 2] = [("PageWidth", 8.5), ("PageHeight", 11.0)];

/// The other cells a page layout holds: a page that says none has none.
const MARGINS_AND_ORIENTATION: [&str; 5] = ["PageLeftMargin", "PageRightMargin", "PageTopMargin", "PageBottomMargin", "PrintPageOrientation"];

/// The cells of a background page that the page put on it is made with: its size, its scale and how it prints.
const LAYOUT: [&str; 11] = [
    "PageWidth",
    "PageHeight",
    "PageScale",
    "DrawingScale",
    "DrawingSizeType",
    "DrawingScaleType",
    "PageLeftMargin",
    "PageRightMargin",
    "PageTopMargin",
    "PageBottomMargin",
    "PrintPageOrientation",
];

/// A drawing whose pages an `.odg` can hold.
pub(crate) struct FitPages {
    pub(crate) doc: Document,
    /// What the file says in place of what the drawing holds, in words for the warnings of the save.
    pub(crate) words: Vec<String>,
}

/// The values a page is given: the cells it lacks them in, and each.
struct Size {
    /// The place of the page in the drawing.
    at: usize,
    cells: Vec<(&'static str, f64)>,
    /// Whether one of them is not what the page shows, but the paper's.
    made_up: bool,
}

/// `doc` with pages an `.odg` can hold, or `None` for a drawing whose pages it can hold as they are.
pub(crate) fn fit_pages(doc: &Document) -> Option<FitPages> {
    let sizes = missing_sizes(doc);
    let nowhere = names_no_background(doc);
    let backgrounds_alone = doc.pages.iter().all(|page| page.background);
    if sizes.is_empty() && nowhere.is_empty() && !backgrounds_alone {
        return None;
    }
    let mut fit = doc.clone();
    let mut words = Vec::new();
    for size in &sizes {
        if let Some(page) = fit.pages.get_mut(size.at) {
            give_size(Arc::make_mut(page), size);
        }
    }
    let made_up = sizes.iter().filter(|size| size.made_up).count();
    if made_up > 0 {
        words.push(size_words(made_up));
    }
    for at in &nowhere {
        if let Some(page) = fit.pages.get_mut(*at) {
            let page = Arc::make_mut(page);
            page.back_page = None;
            page.raw = RawAttrs::from_pairs(page.raw.iter().filter(|(key, _)| *key != "BackPage"));
        }
    }
    if !nowhere.is_empty() {
        words.push(background_words(nowhere.len()));
    }
    if backgrounds_alone && let Some(name) = add_page(&mut fit) {
        words.push(format!(
            "the drawing has no page that is not a background page, and an .odg file has one at least: the file holds one page more, {name}, with nothing on it but the background page it shows"
        ));
    }
    Some(FitPages { doc: fit, words })
}

/// Whether `n` is a length a page can have.
fn is_length(n: f64) -> bool {
    n.is_finite() && n > 0.0
}

/// The values of the pages whose own cells lack one a page layout holds. For a width or a height, **what the page shows** where it shows one (its root style's, or what a formula with no saved value works
/// out to), else that of [`PAPER`] at the page's scale; for a margin or the orientation, what its formula works out to.
fn missing_sizes(doc: &Document) -> Vec<Size> {
    let own = |page: &Page, name: &str| page.sheet.cell(name).and_then(|cell| cell.value.as_ref()?.number()).is_some_and(is_length);
    let unvalued = |page: &Page, name: &str| page.sheet.cell(name).is_some_and(|cell| cell.value.is_none());
    let lacking = |page: &Page| PAPER.iter().any(|(name, _)| !own(page, name)) || MARGINS_AND_ORIENTATION.iter().any(|name| unvalued(page, name));
    if !doc.pages.iter().any(|page| lacking(page)) {
        return Vec::new();
    }
    let reader = Reader::new(doc);
    let mut sizes = Vec::new();
    for (at, page) in doc.pages.iter().enumerate().filter(|(_, page)| lacking(page)) {
        let shown = |name: &str| reader.number(&SheetRef::Page(page.id), name);
        let mut size = Size { at, cells: Vec::new(), made_up: false };
        for (name, inches) in PAPER.iter().filter(|(name, _)| !own(page, name)) {
            let drawn = inches * units_per_inch(doc, page.id);
            let value = if is_length(shown(name)) {
                shown(name)
            } else {
                size.made_up = true;
                if is_length(drawn) { drawn } else { *inches }
            };
            size.cells.push((*name, value));
        }
        size.cells.extend(MARGINS_AND_ORIENTATION.iter().filter(|name| unvalued(page, name)).map(|name| (*name, shown(name))));
        sizes.push(size);
    }
    sizes
}

/// Puts the cells of `size` on the page. A cell the page has keeps its formula and its unit.
fn give_size(page: &mut Page, size: &Size) {
    let sheet = Arc::make_mut(&mut page.sheet);
    for (name, value) in &size.cells {
        match sheet.cells.get_mut(*name) {
            Some(cell) => cell.value = Some(Value::number9(*value)),
            // A sheet that has no room for the cell keeps no size, and the writer refuses the page in words.
            None => drop(sheet.set_cell(&CellAddr::direct(name), Cell::inches(*value))),
        }
    }
}

/// The places of the pages whose `BackPage` names no background page: no page of the drawing, a page that is not a background page, or the page itself.
fn names_no_background(doc: &Document) -> Vec<usize> {
    let backgrounds: HashSet<u32> = doc.pages.iter().filter(|page| page.background).map(|page| page.id).collect();
    let nowhere = |page: &Page| page.back_page.is_some_and(|back| back == page.id || !backgrounds.contains(&back));
    doc.pages.iter().enumerate().filter(|(_, page)| nowhere(page)).map(|(at, _)| at).collect()
}

/// Adds a page that is no background before the pages of the drawing: on the first background page that no other is on, of its size. → its name, or `None` when the drawing can have no more pages.
fn add_page(doc: &mut Document) -> Option<String> {
    if doc.pages.len() >= MAX_PAGES {
        return None;
    }
    let behind: HashSet<u32> = doc.pages.iter().filter_map(|page| page.back_page).collect();
    let back = doc.pages.iter().find(|page| !behind.contains(&page.id)).or_else(|| doc.pages.get(0)).cloned();
    let last = doc.pages.len();
    doc.add_page(None).ok()?;
    let mut page = Arc::unwrap_or_clone(doc.pages.remove(last)?);
    if let Some(back) = back {
        page.back_page = Some(back.id);
        let sheet = Arc::make_mut(&mut page.sheet);
        for name in LAYOUT {
            if let Some(cell) = back.sheet.cell(name) {
                let plain = Cell { value: cell.value.clone(), unit: cell.unit.clone(), ..Cell::default() };
                sheet.set_cell(&CellAddr::direct(name), plain).ok()?;
            }
        }
    }
    let name = page.name.to_string();
    doc.pages.insert(0, Arc::new(page)).ok()?;
    Some(name)
}

/// The words of `count` pages given a size.
fn size_words(count: usize) -> String {
    let (pages, have, are) = if count == 1 { ("page", "has", "it is") } else { ("pages", "have", "they are") };
    format!(
        "{count} {pages} of the drawing {have} no width or no height, which a page of an .odg file has: {are} written on US Letter paper, 8.5 by 11 inches"
    )
}

/// The words of `count` pages whose `BackPage` is left out.
fn background_words(count: usize) -> String {
    let (pages, name, it) = if count == 1 { ("page", "names", "it") } else { ("pages", "name", "them") };
    format!(
        "{count} {pages} of the drawing {name} a background page that the drawing does not have: an .odg file has no place for such a name, so it is left out, and nothing is drawn behind {it}, as before"
    )
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/odgfile/fit_pages/tests.rs"]
mod tests;
