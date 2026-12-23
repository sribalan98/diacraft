//! Adding a master to a list of masters: a blank one, one made of shapes, and where a master stands in the list.
//!
//! A blank master has no shapes, and a page sheet that holds the size and the scale of the list's own page (the first page that is not a background). The shapes
//! a master is made of are pasted on a page of a document of their own, so that the lower-left corner of their joint box is at the origin, and made plain there (a master's shapes take from
//! no other master); the master's page is that box's size, and the styles, colours and faces they use are brought into the list's document, with the parts of the themes they use and the
//! layers they are on: the master's page sheet selects the page's theme and lists those layers by name, as a copy between drawings brings them. The page the shapes came from is not touched.
//! A copy that holds only instances of masters, each with nothing of its own but its place, is a copy of those masters. A move keeps the order of the masters
//! it moves. A new master has a `UniqueID` and a `BaseID` of its own.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{CellAddr, Comments, Document, FormulaSlot, Master, RawAttrs, Section, SectionKey, Shape, ShapeList, SharedVec, Sheet, Value};

use crate::draw::{Clipboard, PasteRoute, Placement, Problem, carry_layers, paste_shapes};
use crate::master_window::{WINDOW_PAGE, plain_window};
use crate::stencil::bring::unique_id_for;
use crate::stencil::{bring_shapes, guid_key, unique};
use crate::text::shown;
use crate::theme::{SELECTORS, carry_parts};

/// The most masters a stencil holds.
pub(crate) const MAX_STENCIL_MASTERS: usize = 4_096;

/// The cells of a page sheet that a master's page sheet holds: its size and its scale.
const PAGE_CELLS: [&str; 8] =
    ["PageWidth", "PageHeight", "ShdwOffsetX", "ShdwOffsetY", "PageScale", "DrawingScale", "DrawingSizeType", "DrawingScaleType"];

/// The cells an instance may hold and still be nothing but its place: where it is, and the scale it was dropped at.
const PLACE_CELLS: [&str; 3] = ["PinX", "PinY", "DropOnPageScale"];

/// The cells a member of an instance may hold and still be as a drop makes it: its place in the group, and its size where the drop followed the page's scale.
const MEMBER_PLACE_CELLS: [&str; 9] = ["PinX", "PinY", "BeginX", "BeginY", "EndX", "EndY", "Width", "Height", "DropOnPageScale"];

/// The most characters of a name in the words of a refusal.
const MOST_SHOWN: usize = 64;

// ---------------------------------------------------------------------------------------------------------------------------------- shapes

/// Shapes pasted on a page of a document of their own, at the origin, as the shapes of a master are made from them.
pub(crate) struct Scratch {
    doc: Document,
    /// The width and the height of the joint box of the shapes, in the drawing units of the page they came from.
    size: (f64, f64),
    /// The sheet of the page the shapes came from, for the size and the scale of the master.
    reference: Option<Arc<Sheet>>,
}

impl Scratch {
    /// The shapes at the top of the pasted page.
    fn tops(&self) -> Vec<Arc<Shape>> {
        self.doc.page(WINDOW_PAGE).map(|page| page.shapes.iter().filter(|shape| !shape.del).cloned().collect()).unwrap_or_default()
    }

    /// The name of the master the first shape stood for, when it stood for one.
    pub(crate) fn first_master_name(&self) -> Option<String> {
        let master = self.tops().first().and_then(|shape| shape.master).and_then(|id| self.doc.master(id).cloned())?;
        [master.name.as_deref(), master.name_u.as_deref()]
            .into_iter()
            .flatten()
            .map(str::trim)
            .find(|name| !name.is_empty())
            .map(|name| shown(name, MOST_SHOWN))
    }

    /// The places, in the document of the shapes, of the masters the copy is made of when it holds nothing but instances that hold nothing but their place, one for each master and in order:
    /// `master.paste` then adds copies of those masters. `None` when any shape is more than that, and for a copy of no shape.
    pub(crate) fn plain_masters(&self) -> Option<Vec<usize>> {
        let tops = self.tops();
        let mut places_by_id: HashMap<u32, usize> = HashMap::new();
        for (at, master) in self.doc.masters.iter().enumerate() {
            places_by_id.entry(master.id).or_insert(at);
        }
        let mut places: Vec<usize> = Vec::with_capacity(tops.len());
        for shape in &tops {
            let id = shape.master?;
            let at = *places_by_id.get(&id)?;
            if !self.doc.masters.get(at).is_some_and(|master| holds_only_its_place(shape, master)) {
                return None;
            }
            if !places.contains(&at) {
                places.push(at);
            }
        }
        (!places.is_empty()).then_some(places)
    }

    /// The document the masters of [`Scratch::plain_masters`] are brought from.
    pub(crate) fn document(&self) -> &Document {
        &self.doc
    }

    /// The master the shapes make for `target`, which is given the identity `seed` makes: the shapes are made plain, and the styles, colours, faces and theme parts they use are
    /// brought into `target`, which is changed. The master is not added.
    ///
    /// # Errors
    /// In words: no shape is left, or what the shapes use cannot be brought in.
    pub(crate) fn master_for(&self, target: &mut Document, seed: &str) -> Result<Master, Problem> {
        let plain = plain_window(&self.doc)?;
        let page = plain.page(WINDOW_PAGE).ok_or_else(|| Problem::failed("there are no shapes to make a master of"))?;
        if page.shapes.iter().all(|shape| shape.del) {
            return Err(Problem::failed("there are no shapes to make a master of"));
        }
        let (shapes, layers) = with_own_layers(&plain, &page.shapes)?;
        let shapes = bring_shapes(target, &plain, &shapes)
            .map_err(|why| Problem::failed(format!("the styles, colours or faces of the shapes cannot be brought in: {why}")))?;
        carry_parts(target, &plain, WINDOW_PAGE)?;
        let sheet = shapes_sheet(self.reference.as_deref(), self.size, layers)?;
        let (unique_id, raw) = identities(target, seed);
        let mut master = Master { sheet, connects: page.connects.clone(), unique_id, raw, ..Master::default() };
        master.edit_shapes(|list| *list = shapes);
        Ok(master)
    }
}

/// The sheet of the page a master made in `doc` takes its size and scale from: the first page that is not a background, else the first page.
fn reference_sheet(doc: &Document) -> Option<Arc<Sheet>> {
    doc.first_foreground_page().map(|page| Arc::clone(&page.sheet)).or_else(|| doc.pages.iter().next().map(|page| Arc::clone(&page.sheet)))
}

/// A master's page sheet: the cells of `reference` that a master's page sheet holds, and `size` as its width and height when it is given (the unit of the cells stays).
fn page_sheet(reference: Option<&Sheet>, size: Option<(f64, f64)>) -> Result<Arc<Sheet>, Problem> {
    let mut sheet = Sheet::default();
    let Some(reference) = reference else { return Ok(Arc::new(sheet)) };
    for name in PAGE_CELLS {
        if let Some(cell) = reference.cell(name) {
            sheet.set_cell(&CellAddr::direct(name), cell.clone())?;
        }
    }
    if let Some((width, height)) = size {
        for (name, length) in [("PageWidth", width), ("PageHeight", height)] {
            let mut cell = reference.cell(name).cloned().unwrap_or_default();
            cell.formula = FormulaSlot::Absent;
            cell.error = None;
            cell.value = Some(Value::from_number(length).ok_or_else(|| Problem::failed("the shapes' box has no size a page can hold"))?);
            sheet.set_cell(&CellAddr::direct(name), cell)?;
        }
    }
    Ok(Arc::new(sheet))
}

/// The page sheet of a master made of shapes: [`page_sheet`] of the box's `size`, with the cells that select a theme, as `reference` holds them, so that a shape that follows its page draws as
/// it did, and the rows of `layers`.
fn shapes_sheet(reference: Option<&Sheet>, size: (f64, f64), layers: Option<Arc<Section>>) -> Result<Arc<Sheet>, Problem> {
    let mut made = page_sheet(reference, Some(size))?;
    let sheet = Arc::make_mut(&mut made);
    for name in SELECTORS {
        if let Some(cell) = reference.and_then(|held| held.cell(name)) {
            sheet.set_cell(&CellAddr::direct(name), cell.clone())?;
        }
    }
    if let Some(layers) = layers {
        sheet.push_section(layers);
    }
    Ok(made)
}

/// The shapes of page [`WINDOW_PAGE`] of `from` on layers of their own, numbered from 0, and the rows that list those layers, as a copy between drawings brings the layers its shapes are on:
/// each by name, with its settings. No rows when the shapes are on no layer.
fn with_own_layers(from: &Document, shapes: &ShapeList) -> Result<(ShapeList, Option<Arc<Section>>), Problem> {
    let mut bare = from.clone();
    bare.pages = SharedVec::from_vec(vec![Arc::new(diacraft_doc::Page::new(WINDOW_PAGE, "Master"))]);
    let mut notes = Vec::new();
    let carried = carry_layers(&mut bare, WINDOW_PAGE, from, WINDOW_PAGE, shapes.iter().cloned().collect(), &mut notes)?;
    let rows = bare.page(WINDOW_PAGE).and_then(|page| page.sheet.section(&SectionKey::new("Layer", None)).cloned());
    Ok((ShapeList::from_vec(carried), rows))
}

/// The `UniqueID` and the attributes (`BaseID`) of a new master of `doc`: each is a GUID made from `seed`, and none that another master of `doc` holds.
fn identities(doc: &Document, seed: &str) -> (Option<Arc<str>>, RawAttrs) {
    let unique = unique_id_for(doc, Some(&unique::renewed(&format!("unique|{seed}"), 0)));
    let held: HashSet<String> = doc.masters.iter().filter_map(|m| m.raw.get("BaseID")).map(guid_key).collect();
    // The tries are as many as there are masters and a few more, so that a hostile document cannot hold the loop.
    let tries = u64::try_from(held.len()).unwrap_or(u64::MAX).saturating_add(64);
    let base = (0..=tries).map(|n| unique::renewed(&format!("base|{seed}"), n)).find(|guid| !held.contains(&guid_key(guid)));
    let raw = RawAttrs::from_pairs(base.into_iter().map(|guid| ("BaseID".to_owned(), guid)));
    (unique, raw)
}

/// A master of `doc` with no shapes, no name and no attribute but its identity: the page sheet is the size and the scale of the document's own page.
///
/// # Errors
/// In words: the page sheet could not be made.
pub(crate) fn blank(doc: &Document, seed: &str) -> Result<Master, Problem> {
    let sheet = page_sheet(reference_sheet(doc).as_deref(), None)?;
    let (unique_id, raw) = identities(doc, seed);
    Ok(Master { sheet, unique_id, raw, ..Master::default() })
}

/// Adds `master` last, with the next `ID`, and puts it at place `at` of the list when one is given (clamped to the end). → its `ID`.
///
/// # Errors
/// In words: the document holds the most masters it may, or no `ID` is left.
pub(crate) fn add(doc: &mut Document, master: Master, at: Option<usize>) -> Result<u32, Problem> {
    let id = doc
        .masters
        .iter()
        .map(|m| m.id)
        .max()
        .map_or(Some(1), |highest| highest.checked_add(1))
        .ok_or_else(|| Problem::failed("no master ids are left"))?
        .max(1);
    doc.add_master(Master { id, ..master })?;
    if let Some(at) = at {
        put_at(doc, id, at);
    }
    Ok(id)
}

/// Puts the master `id` at place `at` of the list, which is the end when `at` is past it.
pub(crate) fn put_at(doc: &mut Document, id: u32, at: usize) {
    let Some(from) = doc.masters.iter().position(|m| m.id == id) else { return };
    let to = at.min(doc.masters.len().saturating_sub(1));
    if from == to {
        return;
    }
    if let Some(master) = doc.masters.remove(from) {
        // `to` is within the list that is one shorter, so the insert cannot be out of range.
        let _ = doc.masters.insert(to, master);
    }
}

/// The order a list of `len` masters is in once the masters at `picked` are moved to place `to` among the others: the old place of each master, first to last. The moved
/// masters keep their order in the list, whatever order `picked` is in, and `to` past the others puts them last. A place that is not in the list is left out.
pub(crate) fn order_after_move(len: usize, picked: &[usize], to: usize) -> Vec<usize> {
    let moved: BTreeSet<usize> = picked.iter().copied().filter(|place| *place < len).collect();
    let mut order: Vec<usize> = (0..len).filter(|place| !moved.contains(place)).collect();
    let tail = order.split_off(to.min(order.len()));
    order.extend(moved);
    order.extend(tail);
    order
}

/// Moves the masters at `picked` to place `to` (see [`order_after_move`]). → whether the order changed.
pub(crate) fn move_masters(doc: &mut Document, picked: &[usize], to: usize) -> bool {
    let order = order_after_move(doc.masters.len(), picked, to);
    if order.iter().enumerate().all(|(now, was)| now == *was) {
        return false;
    }
    let held: Vec<Arc<Master>> = doc.masters.iter().cloned().collect();
    doc.masters = SharedVec::from_vec(order.iter().filter_map(|was| held.get(*was).cloned()).collect());
    true
}

/// Pastes the copy `clip`, made on a page of `base` or of another document, on a page of a document of its own: the lower-left corner of the joint box of the shapes is at the
/// origin. The document holds what `base` holds beside its pages and masters, so that the shapes look as they did, and the masters the shapes name. `page` is the page the shapes were copied
/// from, when `base` holds it.
///
/// # Errors
/// In words: the shapes cannot be pasted, or their box has no size.
pub(crate) fn paste_apart(base: &Document, clip: &Clipboard, page: Option<u32>) -> Result<Scratch, Problem> {
    let (left, bottom, right, top) = clip.bounds();
    let size = (right - left, top - bottom);
    if !(left.is_finite() && bottom.is_finite() && size.0.is_finite() && size.1.is_finite()) {
        return Err(Problem::failed("the shapes' box has no size a page can hold"));
    }
    let reference = page.and_then(|id| base.page(id)).map(|held| Arc::clone(&held.sheet)).or_else(|| reference_sheet(base));
    let mut doc = base.clone();
    doc.masters = SharedVec::new();
    doc.parts = SharedVec::new();
    doc.comments = Comments::new();
    doc.vsdx = None;
    let mut one = diacraft_doc::Page::new(WINDOW_PAGE, "Master");
    if let Some(sheet) = &reference {
        one.sheet = Arc::clone(sheet);
    }
    doc.pages = SharedVec::from_vec(vec![Arc::new(one)]);
    paste_shapes(&mut doc, WINDOW_PAGE, clip, Placement::Offset(-left, -bottom), 0, PasteRoute::Paste)?;
    Ok(Scratch { doc, size, reference })
}

/// Whether the instance of `master` holds no cell but where it stands and the scale it was dropped at, and no row of its own, no text but what a drop gives it, and members as a drop
/// makes them: each standing for a shape of `master`, with no row, no cell but its place in the group, and no text but that shape's. A text typed on the instance or a member is its own.
fn holds_only_its_place(shape: &Shape, master: &Master) -> bool {
    let mut of: HashMap<u32, &Shape> = HashMap::new();
    let mut lists: Vec<&ShapeList> = vec![&master.shapes];
    while let Some(list) = lists.pop() {
        for held in list.iter().filter(|held| !held.del) {
            of.entry(held.id).or_insert(held);
            lists.push(&held.children);
        }
    }
    let live: Vec<&Shape> = master.shapes.iter().filter(|held| !held.del).map(|held| &**held).collect();
    let top = if let [one] = live.as_slice() { Some(*one) } else { None };
    if !only_its_place(shape, top, &PLACE_CELLS) {
        return false;
    }
    let mut lists: Vec<&ShapeList> = vec![&shape.children];
    while let Some(list) = lists.pop() {
        for member in list.iter() {
            let stands = member.master_shape.filter(|_| !member.del && member.master.is_none()).and_then(|id| of.get(&id).copied());
            if stands.is_none() || !only_its_place(member, stands, &MEMBER_PLACE_CELLS) {
                return false;
            }
            lists.push(&member.children);
        }
    }
    true
}

/// Whether `shape` holds no row, no cell but `cells`, no data or object of its own, and no text but that of `of`, the shape of the master it stands for.
fn only_its_place(shape: &Shape, of: Option<&Shape>, cells: &[&str]) -> bool {
    let text_is_drops = shape.text.is_none() || shape.text.as_deref() == of.and_then(|held| held.text.as_deref());
    shape.sheet.sections.is_empty()
        && shape.sheet.cells.iter().all(|(name, _)| cells.contains(&name.as_str()))
        && text_is_drops
        && shape.data1.is_none()
        && shape.data2.is_none()
        && shape.data3.is_none()
        && shape.foreign.is_none()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/store/master_add/tests.rs"]
mod tests;
