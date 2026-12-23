//! What the document holds that the reader rebuilds from the native parts: the document's sheet, each page's id, name and sheet, and each style sheet's.

use crate::ext::docfile::LAYOUT_SIZE_CELLS;
use crate::ext::docfile::NativePage;
use crate::ext::docfile::NativeStyle;
use crate::ext::docfile::page_layout::as_it_gives;
use crate::ext::docfile::sorted_copies;
use crate::write::Structure;
use diacraft_doc::{Document, Sheet};
use std::sync::Arc;

/// What the document holds that the reader rebuilds from the native parts: the document's sheet, each page's id, name and sheet, and each style sheet's. The writer
/// compares the model with it to say what the document file holds.
#[derive(Clone, Debug, Default)]
pub(crate) struct Native {
    pub sheet: Arc<Sheet>,
    pub pages: Vec<NativePage>,
    pub styles: Vec<NativeStyle>,
    /// The `Layer` section a page that has no layer set of its own reads: the document's (`None` when it holds no row a page reads). A page the writer adds is written with no
    /// layer set, so this is the section its markup gives it, whatever the pages the file has read.
    pub new_page_layers: Option<Arc<diacraft_doc::Section>>,
    /// For each background page, by its place: the name of its master page and, where the file's entry says one, of the master page of its own background page.
    pub masters: std::collections::HashMap<usize, (String, Option<String>)>,
    /// The copies of master pages: each name and the name of the master page it is a copy of, by name.
    pub copies: Vec<(String, String)>,
}

impl Native {
    /// The native markup of the document as it will be after a save that writes the model's pages' native cells (a page's size, margins and orientation are
    /// written into the layout, so the file's markup then gives the model's values), in the order of the model's pages: each page of the model is the page of
    /// the file it was (`st`), or a page the save adds, which takes what the first page of the file has beside its layout cells. A page is read under the `ID` of its place
    /// (the pages that are not backgrounds from 0, the background pages after them) and a page that is not a background under its `draw:name` as its universal name.
    pub(crate) fn after(&self, doc: &Document, st: &Structure, entries: &crate::write::Entries) -> Native {
        let foreground = u32::try_from(doc.pages.iter().filter(|p| !p.background).count()).unwrap_or(u32::MAX);
        let (mut next_foreground, mut next_background) = (0u32, 0u32);
        let pages = doc
            .pages
            .iter()
            .enumerate()
            .map(|(at, model)| {
                let from = st.matched.get(at).copied().flatten().or(st.template).and_then(|h| self.pages.get(h));
                let id = if model.background {
                    next_background = next_background.saturating_add(1);
                    foreground.saturating_add(next_background - 1)
                } else {
                    next_foreground = next_foreground.saturating_add(1);
                    next_foreground - 1
                };
                let mut sheet = from.map(|p| Arc::clone(&p.sheet)).unwrap_or_default();
                // A page the save adds has no layer set of its own: its markup gives it the rows of the document's, and not those the first page of the file reads (which
                // are its own when it has a layer set of its own).
                if st.matched.get(at).copied().flatten().is_none() {
                    let key = diacraft_doc::SectionKey::new("Layer", None);
                    if sheet.section(&key) != self.new_page_layers.as_ref() {
                        let s = Arc::make_mut(&mut sheet);
                        s.sections.retain(|sec| !(sec.name == diacraft_doc::SectionName::new("Layer") && sec.ix.is_none()));
                        if let Some(rows) = &self.new_page_layers {
                            s.sections.push(Arc::clone(rows));
                        }
                    }
                }
                for name in crate::write::PAGE_CELL_NAMES {
                    let now = model.sheet.cells.get(name);
                    if sheet.cells.get(name) != now {
                        let s = Arc::make_mut(&mut sheet);
                        match now {
                            Some(c) => {
                                s.cells.insert(diacraft_doc::CellName::new(name), as_it_gives(c));
                            }
                            None => {
                                s.cells.remove(name);
                            }
                        }
                    }
                }
                // A page on a master page of its background page takes the margins and the orientation of that master page's layout from the markup, not its own: its own then ride in
                // its entry, and one it has none of is gone.
                if let Some(paper) = entries.papers.get(&at) {
                    let given = match *paper {
                        crate::write::Paper::Model(place) => doc.pages.get(place).map(|p| &p.sheet),
                        crate::write::Paper::Held(h) => self.pages.get(h).map(|p| &p.sheet),
                    };
                    if let Some(given) = given {
                        take_paper(&mut sheet, given);
                    }
                }
                let name_u = if model.background { from.and_then(|p| p.name_u.clone()) } else { Some(Arc::clone(&model.name)) };
                NativePage { id, name_u, sheet }
            })
            .collect();
        let styles = styles_after(&self.styles, doc);
        Native {
            sheet: Arc::clone(&self.sheet),
            pages,
            styles,
            new_page_layers: self.new_page_layers.clone(),
            masters: entries.backgrounds.clone(),
            copies: sorted_copies(&entries.copies),
        }
    }
}

// A read report is compared as a value in tests; this bookkeeping is no part of what the read found.
impl PartialEq for Native {
    fn eq(&self, _: &Native) -> bool {
        true
    }
}

impl Eq for Native {}

/// A style sheet the model has that the file lacks is written as an empty common style (`write/splice/styles/newstyles.rs`): the file's markup alone gives it its links, and
/// the document file carries the rest of the sheet.
fn styles_after(styles: &[NativeStyle], doc: &Document) -> Vec<NativeStyle> {
    let mut styles = styles.to_vec();
    truncate_styles(&mut styles, doc);
    let from = styles.len();
    let mut taken = taken_style_names(&styles);
    let names = model_style_names(doc, from, &mut taken);
    let places = style_places(doc);
    for (offset, (at, style)) in doc.styles.iter().enumerate().skip(from).enumerate() {
        let name: Option<Arc<str>> = names.get(offset).map(|n| Arc::from(n.as_str()));
        // A reader shows a common style by its `style:display-name`, and by its name where it has none.
        let shown =
            name.as_deref().and_then(|n| crate::write::splice::styles::newstyles::shown_in_markup(style, n)).map(Arc::from).or_else(|| name.clone());
        let sheet = Sheet { links: crate::write::splice::styles::newstyles::markup_links(doc, at, &places), ..Sheet::default() };
        styles.push(NativeStyle { name: shown, name_u: name, sheet: Arc::new(sheet) });
    }
    styles
}

/// A style sheet of the file that the model no longer has is taken out of the file by the save (`write/splice/styles/newstyles.rs`): the markup after the save does not hold it.
fn truncate_styles(styles: &mut Vec<NativeStyle>, doc: &Document) {
    styles.truncate(doc.styles.len());
}

/// The names the new ones are written under (the model writer's, which are the name of the `NameU` where that is free and another where it is not) and the links the markup gives them: a style
/// whose links the markup can say (one style before it) has them as they are, and any other has the parent of its first link, the true ones riding in the entry.
fn taken_style_names(styles: &[NativeStyle]) -> std::collections::HashSet<String> {
    styles.iter().filter_map(|s| s.name_u.as_deref().map(str::to_owned)).collect()
}

/// (The probes were charged by the plan, which made the same names.)
fn model_style_names(doc: &Document, from: usize, taken: &mut std::collections::HashSet<String>) -> Vec<String> {
    crate::write::splice::styles::newstyles::model_names(doc, from, taken, &mut 0)
}

/// (A model whose `ID`s cannot be mapped is refused by the plan of the styles, which asks for the same map.)
fn style_places(doc: &Document) -> std::collections::HashMap<u32, usize> {
    crate::write::splice::styles::newstyles::places_of(doc).unwrap_or_default()
}

/// Puts on `sheet` the margins and the print orientation `given` holds, and takes off those it holds none of: the page cells of a page layout but its width and height.
fn take_paper(sheet: &mut Arc<Sheet>, given: &Sheet) {
    for &name in crate::write::PAGE_CELL_NAMES.iter().skip(LAYOUT_SIZE_CELLS) {
        let address = diacraft_doc::CellAddr::direct(name);
        let wanted = given.cells.get(name).map(as_it_gives);
        if sheet.cells.get(name) == wanted.as_ref() {
            continue;
        }
        match wanted {
            // A sheet of the markup holds far fewer cells than a sheet may.
            Some(cell) => {
                Arc::make_mut(sheet).set_cell(&address, cell).ok();
            }
            None => {
                Arc::make_mut(sheet).remove_cell(&address);
            }
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/ext/docfile/native/tests.rs"]
mod tests;
