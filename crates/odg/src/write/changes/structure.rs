//! The pages of the drawing as a save finds them against the file: which page of the model is which page of the file, and which pages the model
//! added, took away, moved or renamed.
//!
//! A page of the model is a page of the file by its `ID`, which the index records for each entry ([`crate::PageShapes::page_id`]): the engine adds a
//! page under the highest `ID` plus one and keeps the others' `ID`s. When the model's `ID`s are the index's, in its order, nothing structural
//! happened and the pages match by place. Otherwise each page is looked up by `ID` ([`by_id`]): one the index lacks is new, an entry no page has is
//! taken away, and an `ID` held twice cannot be matched, so a save whose pages changed is refused in words. The writer works in the file's order
//! ([`file_order`]: the pages, then the background pages, as `read::pages::assemble` reads them). A page taken away is taken out with its shapes and
//! the styles and package files only they named (its master page and layout stay, a project rule against R13), a new page is written with new shapes,
//! a moved page is moved with the edits inside it, and a renamed page gets its `draw:name` ([`Structure`]).

mod steps;

use std::collections::{HashMap, HashSet};

use std::sync::Arc;

use diacraft_doc::{Document, Page, Sheet};

use super::compare::PageDiff;
use crate::index::{PageShapes, PageSource, ShapeIndex};
use crate::limits::Limits;
use crate::read::values::names::Ns;
use crate::write::elements::frame::Editor;
use crate::write::markup::scan::{PartKind, ScanPage};
use crate::write::splice::attrs::TagEdit;
use crate::write::{PageOutputs, PartCtx, WriteError, WriteWork};
use crate::write::{markup::emit::Pfx, splice};

/// The words of a refusal of a change of the pages in a flat drawing, which has no page of its own to put one in (a later task writes it).
pub(crate) const FLAT_PAGES: &str =
    "a page added to the drawing, taken from it, put in another place or renamed in a flat drawing (a package is saved with such a change)";

/// The words of a refusal of pages that cannot be told apart.
const SAME_ID: &str = "pages of one ID (the model's or the file's) in a drawing whose pages were added, taken away or put in another place: the pages cannot be told apart";

/// The words of a refusal of a page that is not a background put after a background page.
const AFTER_BACKGROUND: &str = "a page that is not a background put after a background page, or background pages in another order than the file has them (a file reads its pages first and its background pages after them)";

/// The words of a refusal of a new page that holds what a new element of this writer cannot.
const NEW_PAGE_FIELDS: &str = "a new page that holds the markup of a file's page element (a page read from a file and put back by an undo after a save took it away is one: a new element is not written with it) or holds a relationship of another format's";

/// The words of a refusal of a drawing left with no page that is not a background.
const NO_PAGE: &str = "a drawing with no page that is not a background (the file would hold no page: a drawing keeps one)";

/// The words of a refusal of two pages under one name.
const SAME_NAME: &str =
    "two pages under one name, one of them written by this save (`draw:name` is unique among a drawing's pages: rename one of them)";

/// A `draw:page` of the file as the save leaves it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Slot {
    /// The element that stands at this place among the pages of the file now (from 0).
    Old(usize),
    /// A new element, for the page of the model at this place.
    New(usize),
}

/// What the model did to the pages.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Structure {
    /// For each page of the model, in its order: the place of its entry in the index the caller holds, or `None` for a page the file lacks.
    pub matched: Vec<Option<usize>>,
    /// The `draw:page` elements of the file as the save leaves them, in order: the pages of the model that are not backgrounds.
    pub order: Vec<Slot>,
    /// The places among the file's `draw:page` elements of those the model no longer has, ascending.
    pub deleted: Vec<usize>,
    /// The place of the entry in the index of each of them, in the same order.
    pub deleted_held: Vec<usize>,
    /// How many `draw:page` elements the file has.
    pub elements: usize,
    /// The places of the pages of the model (in the model) whose name is not the one the file has for them: the name the file would read the page
    /// under, its own `draw:name` or, when it has none, `Page-` and its place from 1. So a page without a name that moves is given the name it had.
    pub renamed: Vec<usize>,
    /// The elements stand in another order than the file's, with the model's new pages and the pages it took away left out.
    pub reordered: bool,
    /// The `ID`s of the model's pages were not the index's in its order: the pages were matched by `ID`.
    pub by_id: bool,
    /// When the model added a page: the sheet each page of the file has, by the place of its entry in the index (what the master pages and layouts say of the page's
    /// size, which a new page's size is compared with to say what its own layout differs by). Empty otherwise.
    pub base_sheets: Vec<Arc<Sheet>>,
    /// The place of the entry of the first page of the file (not a background): what the document file's native markup of a page the model added is made from.
    pub template: Option<usize>,
}

/// The arguments of [`new_page`].
struct NewPage<'a, 'e, 'w, 'c> {
    ed: &'a mut Editor<'e, 'w>,
    out: &'a mut PageOutputs,
    drawing_scope: Option<u32>,
    ctx: &'a PartCtx<'c>,
    ord_map: &'a [usize],
    added: &'a HashMap<usize, &'a PageDiff>,
    indent: &'a str,
    to: usize,
    at: usize,
    model: &'a Page,
}

impl Structure {
    /// Whether the model changed the pages of the drawing: added, took away, moved or renamed one.
    pub(crate) fn any(&self) -> bool {
        !self.deleted.is_empty() || self.reordered || !self.renamed.is_empty() || self.order.iter().any(|s| matches!(s, Slot::New(_)))
    }
}

impl Editor<'_, '_> {
    /// Writes `name` as the `draw:name` of the page whose element is `page`: in its place when it is there, added when it is not.
    fn set_page_name(&mut self, page: &ScanPage, name: &str) -> Result<(), WriteError> {
        let mut tag = TagEdit::untracked(self.bytes, page.open, page.scope, self.work)?;
        self.work.charge_attribute(self.limits)?;
        match tag.find(&mut self.scopes, Ns::Draw, "name", self.work) {
            Some(at) => tag.set(&mut self.splicer, at, name),
            None => tag.add(&mut self.splicer, &mut self.scopes, self.work, Ns::Draw, "name", name),
        }
    }
}

fn refuse(words: &'static str) -> WriteError {
    WriteError::Unsupported(words)
}

/// The most pages a save writes: the most the reader reads (`Limits::max_pages`, and never more than `diacraft_doc::MAX_PAGES`), so that a file this writer makes is always one the
/// reader reads back.
pub(crate) fn most_pages(limits: &Limits) -> usize {
    limits.max_pages.min(diacraft_doc::MAX_PAGES)
}

/// The refusal of a model of more pages than a drawing holds.
pub(crate) fn too_many(limits: &Limits) -> WriteError {
    WriteError::Limit { what: "pages in the drawing", max: most_pages(limits) as u64 }
}

/// What the model's pages are against the file's. `held` is the index the caller holds and `fresh` the index reading the file again gives; `base` is the model the
/// file reads as. The caller has checked that the two indexes and `base` hold as many pages as each other.
pub(crate) fn of(
    doc: &Document,
    base: &Document,
    held: &ShapeIndex,
    fresh: &ShapeIndex,
    flat: bool,
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<Structure, WriteError> {
    if doc.pages.len() > most_pages(limits) {
        return Err(too_many(limits));
    }
    let n = doc.pages.len();
    work.page_steps = work.page_steps.saturating_add(n as u64).saturating_add(held.pages() as u64);
    work.check_steps()?;
    let (mut matched, by_place) = steps::of_matched(doc, held, flat)?;
    let replaced = steps::of_replaced(doc, base, held, &mut matched, flat);
    let slow = !by_place || replaced;
    let mut st = Structure { matched, by_id: slow, ..Structure::default() };
    let kept_places = steps::of_elements(doc, held, fresh, &mut st, slow)?;
    steps::of_deleted(held, &mut st)?;
    steps::of_reordered(&mut st, &kept_places);
    steps::of_renamed(doc, base, &mut st)?;
    steps::of_finish(base, &mut st)?;
    Ok(st)
}

/// Each page of the model, looked up among the index's entries by its `ID`.
fn by_id(doc: &Document, held: &ShapeIndex) -> Result<Vec<Option<usize>>, WriteError> {
    let mut places: HashMap<u32, usize> = HashMap::new();
    places.try_reserve(held.pages()).map_err(|_| WriteError::Limit { what: "memory for the pages of the index", max: held.pages() as u64 })?;
    for at in 0..held.pages() {
        let Some(id) = held.page(at).and_then(|e| e.page_id()) else {
            return Err(WriteError::Mismatch("the index does not say which page of the drawing each entry is"));
        };
        if places.insert(id, at).is_some() {
            return Err(refuse(SAME_ID));
        }
    }
    let mut ids: HashSet<u32> = HashSet::new();
    ids.try_reserve(doc.pages.len()).map_err(|_| WriteError::Limit { what: "memory for the pages of the drawing", max: doc.pages.len() as u64 })?;
    let mut out = Vec::new();
    out.try_reserve_exact(doc.pages.len())
        .map_err(|_| WriteError::Limit { what: "memory for the pages of the drawing", max: doc.pages.len() as u64 })?;
    for page in doc.pages.iter() {
        if !ids.insert(page.id) {
            return Err(refuse(SAME_ID));
        }
        out.push(places.get(&page.id).copied());
    }
    Ok(out)
}

/// A new page holds what a new element of this writer can: no markup.
fn check_new(page: &Page) -> Result<(), WriteError> {
    let odf_markup = page.ext.get().is_some_and(|d| !d.odf.kept.raw.is_empty() || !d.odf.kept.kept.is_empty());
    // What the VSDX file held of the page (its attributes and elements, the relationship and the part it came from) rides in DiaCraft's document file; the markup of an `.odg` page
    // is what a new page of this writer does not hold.
    if odf_markup {
        return Err(refuse(NEW_PAGE_FIELDS));
    }
    Ok(())
}

/// The drawing with its pages in the order a file reads them: the pages that are not backgrounds in the order the model has them, then the background pages in the order the model has them.
/// `None` when the model is in that order already. A drawing of a VSDX file or of a draw.io file lists its background pages first. What reads an `.odg` back and compares it with the drawing page
/// by page compares it in this order.
pub fn file_order(doc: &Document) -> Option<Document> {
    let first_background = doc.pages.iter().position(|p| p.background)?;
    if doc.pages.iter().skip(first_background).all(|p| p.background) {
        return None;
    }
    let ordered: Vec<Arc<Page>> = doc.pages.iter().filter(|p| !p.background).chain(doc.pages.iter().filter(|p| p.background)).cloned().collect();
    let mut model = doc.clone();
    model.pages = diacraft_doc::SharedVec::from_vec(ordered);
    Some(model)
}

// ------------------------------------------------------------------------------------------------------------------------------ what a save writes

/// Where each element of `content.xml` is after the save, by the place it has in the scan of the part before it (those the file has, then the pages the model added, in the
/// order the diff has them, each at the place `PageDiff::source` gives it); `usize::MAX` for a page taken away.
pub(in crate::write) fn ordinals(st: &Structure, elements: usize) -> Result<Vec<usize>, WriteError> {
    let added = st.order.iter().filter(|s| matches!(s, Slot::New(_))).count();
    let mut map: Vec<usize> = Vec::new();
    map.try_reserve_exact(elements.saturating_add(added))
        .map_err(|_| WriteError::Limit { what: "memory for the pages of the part", max: elements as u64 })?;
    map.extend(0..elements.saturating_add(added));
    if !st.any() && added == 0 {
        return Ok(map);
    }
    if st.elements != elements {
        return Err(WriteError::Mismatch("the part holds other pages than the file was read with"));
    }
    for &k in &st.deleted {
        if let Some(slot) = map.get_mut(k) {
            *slot = usize::MAX;
        }
    }
    let mut next_new = elements;
    for (place, slot) in st.order.iter().enumerate() {
        let at = match slot {
            Slot::Old(k) => *k,
            Slot::New(_) => {
                next_new += 1;
                next_new - 1
            }
        };
        match map.get_mut(at) {
            Some(m) => *m = place,
            None => return Err(WriteError::Mismatch("a page the plan names is not in the part")),
        }
    }
    Ok(map)
}

/// A `Vec` of `n` copies of `value`, an error and not an abort when the memory for it is not had.
fn filled<T: Clone>(n: usize, value: T) -> Result<Vec<T>, WriteError> {
    let mut list = Vec::new();
    list.try_reserve_exact(n).map_err(|_| WriteError::Limit { what: "memory for the plan of the pages", max: n as u64 })?;
    list.resize(n, value);
    Ok(list)
}

/// Makes the edits of `content.xml` that put the pages as the model has them (the module documentation): the pages taken away are taken out, the pages that stay in
/// another place are moved (those outside a longest run that keeps its order move), the pages the model added are written where they go, and a page is given the name
/// the model has when the file would read it under another. Every loop is counted ([`WriteWork::page_steps`]) and charged before it runs.
pub(in crate::write) fn apply(
    ed: &mut Editor<'_, '_>,
    out: &mut PageOutputs,
    scan_pages: &[ScanPage],
    drawing_scope: Option<u32>,
    ctx: &PartCtx<'_>,
    ord_map: &[usize],
) -> Result<(), WriteError> {
    let st = ctx.structure;
    let n = scan_pages.len();
    if st.elements != n {
        return Err(WriteError::Mismatch("the part holds other pages than the file was read with"));
    }
    ed.work.page_steps = ed.work.page_steps.saturating_add(st.order.len() as u64).saturating_add(st.deleted.len() as u64);
    ed.work.check_steps()?;
    steps::apply_deleted(ed, out, scan_pages, st)?;
    let (foreground, stay, front) = steps::apply_foreground(ctx, st, scan_pages)?;
    let indent = steps::apply_indent(ed, scan_pages);
    let added = steps::added_pages(ctx);
    let mut cursor: Option<usize> = None;
    let mut written: HashMap<&str, (usize, bool)> = HashMap::new();
    written.try_reserve(st.order.len()).map_err(|_| WriteError::Limit { what: "memory for the names of the pages", max: st.order.len() as u64 })?;
    for (place, (slot, model)) in st.order.iter().zip(foreground).enumerate() {
        ed.work.page_steps = ed.work.page_steps.saturating_add(1);
        let mut is_written = false;
        match *slot {
            Slot::Old(k) => {
                let page = scan_pages.get(k).ok_or(WriteError::Mismatch("a page the plan names is not in the part"))?;
                if stay.contains(&k) {
                    cursor = Some(page.end);
                } else {
                    let to = cursor.or(front).ok_or(refuse("pages put in another place in a drawing that has no page element to put them by"))?;
                    ed.splicer.move_unit((page.lead, page.end), to);
                }
                // The name the file reads this page under after the save: its own, or `Page-` and its place from 1 when it has none (the reader's rule).
                let differs = match page.name.as_deref() {
                    Some(own) => own != &*model.name,
                    None => format!("Page-{}", place.saturating_add(1)) != *model.name,
                };
                if differs {
                    ed.set_page_name(page, &model.name)?;
                    is_written = true;
                }
            }
            Slot::New(at) => {
                let to = cursor.or(front).ok_or(refuse("a page added to a drawing that has no page element to put it by"))?;
                new_page(NewPage { ed, out, drawing_scope, ctx, ord_map, added: &added, indent: &indent, to, at, model })?;
                is_written = true;
            }
        }
        let entry = written.entry(&model.name).or_insert((0, false));
        entry.0 += 1;
        entry.1 |= is_written;
    }
    if written.values().any(|(count, new)| *count > 1 && *new) {
        return Err(refuse(SAME_NAME));
    }
    Ok(())
}

/// Writes the page of the model at `at` as a new element at `to`, with its new shapes.
fn new_page(args: NewPage<'_, '_, '_, '_>) -> Result<(), WriteError> {
    let NewPage { ed, out, drawing_scope, ctx, ord_map, added, indent, to, at, model } = args;
    let diff = added.get(&at).copied().ok_or(WriteError::Mismatch("a page the plan adds has no changes"))?;
    let (_, master) = ctx.plans.new_masters.get(&at).ok_or(WriteError::Mismatch("a page the plan adds has no master page"))?;
    let scope = drawing_scope.ok_or(refuse("a page added to a part with no office:drawing"))?;
    let pfx = Pfx::of(&mut ed.scopes, scope, ed.work);
    let qname = format!("{}:page", pfx.draw);
    ed.work.charge_attribute(ed.limits)?;
    ed.work.charge_attribute(ed.limits)?;
    let tag = format!("{indent}<{qname}{}{}", pfx.attr(Ns::Draw, "name", &model.name), pfx.attr(Ns::Draw, "master-page-name", master));
    // The page has no element in the part: its shapes are put after the start tag, which is where `to` is, in the order the model has them.
    // The page is put in the first `office:drawing`, whose bindings are the ones its new shapes' kept markup is written against, and declares nothing a kept name could use.
    let scan = ScanPage { open: (to, to), scope, ns: Some(Vec::new()), ..ScanPage::default() };
    // The page's comments, written after its shapes.
    let block = match &diff.comments {
        Some(edit) => splice::shapes::comments::prepare(ed, &scan, scope, diff, edit, true)?,
        None => splice::shapes::comments::Block::default(),
    };
    let holds = !diff.new.is_empty() || !block.text.is_empty();
    if holds {
        // **Each prefix once**: the comments' block declares what the place does not bind for its own names, the page's own prefixes among them, which the tag has already.
        ed.splicer.insert(to, format!("{tag}{}>", splice::merged_declarations(&pfx.declare, &block.declare)));
    } else {
        ed.splicer.insert(to, format!("{tag}{}/>", pfx.declare));
    }
    let held = PageShapes::new(diff.source);
    let mut done = super::plan::apply_page(ed, &scan, diff, &held)?;
    if !block.text.is_empty() {
        ed.splicer.insert(to, block.text);
    }
    if let Some(edit) = &diff.comments {
        let (places, total) = splice::shapes::comments::places_after(edit);
        done.shapes.set_comments(places, total);
    }
    if holds {
        ed.splicer.insert(to, format!("</{qname}>"));
    }
    let (PageSource::Page(scan_at) | PageSource::MasterPage(scan_at)) = diff.source;
    let now_at = ord_map.get(scan_at).copied().ok_or(WriteError::Mismatch("a page the plan adds is not in the part made"))?;
    out.record(ed, PartKind::Content, diff, (scan_at, now_at), false, done);
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/changes/structure/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/changes/structure/fixtures.rs"]
mod fixtures;
