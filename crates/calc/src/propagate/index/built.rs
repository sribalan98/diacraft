//! A page's graph, with what it was made for.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{
    CellAddr, CellName, Document, FormulaSlot, MAX_SHAPE_DEPTH, Master, Owner, Page, Shape, ShapeList, ShapeRef, SharedVec, Sheet, SheetRef, Style,
};

use crate::eval::Evaluator;
use crate::propagate::affected::{Found, MasterCross, Reader, classify_sheet, pose_keys};
use crate::propagate::changes::{SectionFormulas, each_own_cell, each_section_cell, end_cells};
use crate::recalc::walk_page;
use crate::rules::READING_BYTES;

use super::Graph;
use super::PHASE_SHIFT;

/// A page's graph, with what it was made for.
#[derive(Debug)]
pub(super) struct Built {
    /// The page the graph describes, held, so that a pointer to it is none other's.
    page: Arc<Page>,
    /// What the graph reads of the rest of the document.
    masters: SharedVec<Arc<Master>>,
    styles: SharedVec<Arc<Style>>,
    pub(super) pages: SharedVec<Arc<Page>>,
    pub(super) graph: Graph,
}

/// A shape an edit replaced, with a sheet that is another allocation than before.
pub(crate) struct Replaced {
    pub(crate) sheet: SheetRef,
    pub(crate) was: Arc<Sheet>,
    pub(crate) now: Arc<Sheet>,
}

/// What [`local_formulas`] found: the cells that hold a formula, and the number that hold `Inh`.
struct Formulas<'a> {
    list: Vec<(CellAddr, &'a Arc<diacraft_doc::Formula>)>,
    inherit: usize,
}

impl Built {
    fn same_environment(&self, doc: &Document) -> bool {
        same_list(&self.masters, &doc.masters) && same_list(&self.styles, &doc.styles) && same_pages(&self.pages, &doc.pages)
    }

    /// The graph of `page`, made by a walk of the page. `None` when the budget ran out on the way.
    pub(super) fn make(ev: &mut Evaluator<'_, '_>, doc: &Document, page: &Arc<Page>) -> Option<Built> {
        let mut built = Built {
            page: Arc::clone(page),
            masters: doc.masters.clone(),
            styles: doc.styles.clone(),
            pages: doc.pages.clone(),
            graph: Graph::default(),
        };
        let mut memo = MasterCross::default();
        let mut formulas = SectionFormulas::default();
        walk_page(doc, page.id, &mut |sheet, data| {
            let mut found = Found::default();
            classify_sheet(ev, sheet, data, &mut memo, &mut formulas, &mut found);
            built.graph.install(sheet, found);
        });
        built.graph.install_connects(connect_entries(ev, page));
        (!ev.ctx.stats.budget_exhausted).then_some(built)
    }

    /// Classifies the sheets of the shape added at `place` of the top level of the part `owner` and of every member of it, down to the depth a walk of the page goes, a group before its members:
    /// what [`Built::make`] does for them. Each shape is a step. `false` when the steps ran out.
    fn classify_added(
        &mut self,
        ev: &mut Evaluator<'_, '_>,
        owner: Owner,
        place: u32,
        shape: &Shape,
        memo: &mut MasterCross,
        formulas: &mut SectionFormulas,
    ) -> bool {
        let mut stack: Vec<(Vec<u32>, &Shape)> = vec![(vec![place], shape)];
        while let Some((path, shape)) = stack.pop() {
            if !ev.steps(1) {
                return false;
            }
            if path.len() < MAX_SHAPE_DEPTH {
                let members: Vec<&Arc<Shape>> = shape.children.iter().collect();
                for (k, member) in members.into_iter().enumerate().rev() {
                    let Ok(k) = u32::try_from(k) else { return false };
                    let mut below = path.clone();
                    below.push(k);
                    stack.push((below, &**member));
                }
            }
            let sheet = SheetRef::Shape(ShapeRef { owner, path });
            let mut found = Found::default();
            classify_sheet(ev, &sheet, &shape.sheet, memo, formulas, &mut found);
            self.graph.install(&sheet, found);
        }
        true
    }

    /// Brings the graph up to date with `page`. `false` when it is to be made again: a change it does not follow, or the budget ran out (what was done to
    /// the graph is then of no use, and it is let go of by the caller).
    pub(super) fn bring_up_to_date(&mut self, ev: &mut Evaluator<'_, '_>, doc: &Document, page: &Arc<Page>) -> bool {
        if Arc::ptr_eq(&self.page, page) && self.same_environment(doc) {
            crate::tally::same_page();
            return true;
        }
        if !self.same_environment(doc) || page.connects != self.page.connects {
            return false;
        }
        let owner = Owner::Page(page.id);
        let Some((replaced, appended)) = self.replaced_shapes(ev, owner, page) else { return false };
        // **Shapes added at the end of the page** (a drop, a paste) come after every shape the graph was made for in a walk of the page, so a reference that found a sheet finds the
        // same one (`Sheet.<id>` and a name find the first in the walk's order); one that found none may find one of them, and so may a `Connect` row that named no shape of the page. The sheets
        // with such a reference are classified again below, and for such a row the graph is made again whole.
        let Some(added) = self.added_shapes(ev, page, appended) else { return false };
        if added.iter().any(|id| self.graph.connects_unfound.contains(id)) {
            return false;
        }
        // The sheets whose entries are made again, once each.
        let mut again: Vec<SheetRef> = Vec::new();
        let mut known: HashSet<SheetRef> = HashSet::new();
        self.note_appended(&added, appended, &mut again, &mut known);
        if !self.note_replaced(ev, &replaced, &mut again, &mut known) {
            return false;
        }
        self.reclassify(ev, &again);
        // The shapes added, each with every member: their entries go after the others', where a walk of the page lists them.
        if !self.classify_appended(ev, owner, page, appended) {
            return false;
        }
        self.remember(page, doc);
        !ev.ctx.stats.budget_exhausted
    }

    fn replaced_shapes(&self, ev: &mut Evaluator<'_, '_>, owner: Owner, page: &Arc<Page>) -> Option<(Vec<Replaced>, usize)> {
        let mut replaced: Vec<Replaced> = Vec::new();
        if !Arc::ptr_eq(&self.page.sheet, &page.sheet) {
            replaced.push(Replaced { sheet: SheetRef::Page(page.id), was: Arc::clone(&self.page.sheet), now: Arc::clone(&page.sheet) });
        }
        let appended = replaced_or_appended(&self.page.shapes, &page.shapes, owner, &mut replaced, ev)?;
        Some((replaced, appended))
    }

    fn added_shapes(&self, ev: &mut Evaluator<'_, '_>, page: &Arc<Page>, appended: usize) -> Option<HashSet<u32>> {
        if appended == 0 {
            return Some(HashSet::new());
        }
        added_ids(&page.shapes, page.shapes.len().saturating_sub(appended), ev)
    }

    fn note_appended(&self, added: &HashSet<u32>, appended: usize, again: &mut Vec<SheetRef>, known: &mut HashSet<SheetRef>) {
        if appended > 0 {
            crate::tally::appended();
            // A plain `Sheet.<id>` of the page finds a shape added only if it has that `ID` (`affected::plain_sheet_id`), and one read for an instance looks among the instance's
            // members alone; any other spelling may find one by its name or its place.
            let unfound: Vec<SheetRef> = self
                .graph
                .dangling
                .iter()
                .filter(|e| !e.members_only && e.named.is_none_or(|id| added.contains(&id)))
                .map(|e| e.reader.0.clone())
                .collect();
            for sheet in unfound {
                note_again(sheet, known, again);
            }
        }
    }

    fn note_replaced(&mut self, ev: &mut Evaluator<'_, '_>, replaced: &[Replaced], again: &mut Vec<SheetRef>, known: &mut HashSet<SheetRef>) -> bool {
        for r in replaced {
            if !same_rows(&r.was, &r.now) {
                crate::tally::rows_changed();
                for reader in self.graph.readers_into(&r.sheet) {
                    note_again(reader, known, again);
                }
            }
            match same_formulas(ev, &r.was, &r.now) {
                Some(true) => {
                    crate::tally::values_only();
                }
                Some(false) => note_again(r.sheet.clone(), known, again),
                None => return false,
            }
        }
        true
    }

    fn reclassify(&mut self, ev: &mut Evaluator<'_, '_>, again: &[SheetRef]) {
        let mut memo = MasterCross::default();
        let mut formulas = SectionFormulas::default();
        for sheet in again {
            crate::tally::reclassified();
            let released = self.graph.remove(sheet);
            ev.ctx.release_bytes(released);
            let Some(data) = ev.res.sheet(sheet) else { continue };
            let mut found = Found::default();
            classify_sheet(ev, sheet, data, &mut memo, &mut formulas, &mut found);
            self.graph.install(sheet, found);
        }
    }

    fn classify_appended(&mut self, ev: &mut Evaluator<'_, '_>, owner: Owner, page: &Arc<Page>, appended: usize) -> bool {
        let mut memo = MasterCross::default();
        let mut formulas = SectionFormulas::default();
        for place in page.shapes.len().saturating_sub(appended)..page.shapes.len() {
            let (Some(shape), Ok(place)) = (page.shapes.get(place), u32::try_from(place)) else { return false };
            if !self.classify_added(ev, owner, place, shape, &mut memo, &mut formulas) {
                return false;
            }
        }
        true
    }

    fn remember(&mut self, page: &Arc<Page>, doc: &Document) {
        self.page = Arc::clone(page);
        self.masters = doc.masters.clone();
        self.styles = doc.styles.clone();
        self.pages = doc.pages.clone();
        crate::tally::put_right();
    }
}

fn note_again(sheet: SheetRef, known: &mut HashSet<SheetRef>, again: &mut Vec<SheetRef>) {
    if known.insert(sheet.clone()) {
        again.push(sheet);
    }
}

/// The place of the `seq`-th end of a `Connect` row.
pub(crate) fn connect_ord(seq: u32) -> u64 {
    (1 << PHASE_SHIFT) | u64::from(seq)
}

/// Whether two shapes are the same shape in the same place as far as what a reader of its sheet reads goes: its `ID` and names (a reference finds a sheet by
/// them), its kind, and its links to a master (the formulas it inherits).
fn same_identity(a: &Shape, b: &Shape) -> bool {
    a.id == b.id
        && a.name == b.name
        && a.name_u == b.name_u
        && a.kind == b.kind
        && a.master == b.master
        && a.master_shape == b.master_shape
        && a.del == b.del
}

/// Finds the shapes `new` holds that `old` held in the same places, as other allocations, with their sheets as other allocations: appended to `out`, in the
/// order of a walk of the page. Whole lists and whole chunks and shapes that are the same allocation are skipped, so the cost is what the edit replaced.
/// Each shape looked at is a step. `false` when the two are not the same shapes in the same places (a length that differs, an `ID`, a name or a master
/// that differs, a tree deeper than the walk goes, or the steps ran out).
pub(crate) fn replaced_in(
    old: &ShapeList,
    new: &ShapeList,
    owner: Owner,
    path: &mut Vec<u32>,
    out: &mut Vec<Replaced>,
    ev: &mut Evaluator<'_, '_>,
) -> bool {
    if old.is_same_list_as(new) {
        return true;
    }
    if old.len() != new.len() {
        return false;
    }
    chunks_replaced(old, new, owner, path, out, ev, false)
}

/// [`replaced_in`] for the top level of a page that may also have **grown at its end** (a drop, a paste, a copy: shapes pushed after the others): the shapes `old` held are compared
/// with the shapes in their places in `new` as `replaced_in` compares them, and → how many shapes `new` holds after them (`Some(0)` when none), or `None` where `replaced_in` gives `false` (a
/// list shorter than before included). A list's layout is canonical (every chunk is full but the last, `diacraft_doc::SharedVec`), so the chunks of `old` are the chunks in their places in `new`
/// but its last, which is the first part of the chunk in its place. The cost is the chunks' pointers and what the edit replaced, as `replaced_in`'s.
pub(crate) fn replaced_or_appended(
    old: &ShapeList,
    new: &ShapeList,
    owner: Owner,
    out: &mut Vec<Replaced>,
    ev: &mut Evaluator<'_, '_>,
) -> Option<usize> {
    if old.is_same_list_as(new) {
        return Some(0);
    }
    let appended = new.len().checked_sub(old.len())?;
    chunks_replaced(old, new, owner, &mut Vec::new(), out, ev, appended > 0).then_some(appended)
}

/// The walk of [`replaced_in`] over the chunks of two lists, place by place. With `grown`, the last chunk of `old` may be shorter than the chunk in its place in `new` (the shapes after it are
/// another's to look at), and the lists may hold more chunks after it.
fn chunks_replaced(
    old: &ShapeList,
    new: &ShapeList,
    owner: Owner,
    path: &mut Vec<u32>,
    out: &mut Vec<Replaced>,
    ev: &mut Evaluator<'_, '_>,
    grown: bool,
) -> bool {
    let last = old.chunk_count().saturating_sub(1);
    let mut base = 0_usize;
    for (n, (a_chunk, b_chunk)) in old.chunk_arcs().iter().zip(new.chunk_arcs()).enumerate() {
        let longer = grown && n == last && a_chunk.len() < b_chunk.len();
        if a_chunk.len() != b_chunk.len() && !longer {
            return false;
        }
        if !Arc::ptr_eq(a_chunk, b_chunk) {
            for (k, (a, b)) in a_chunk.iter().zip(b_chunk.iter()).enumerate() {
                if Arc::ptr_eq(a, b) {
                    continue;
                }
                if !ev.steps(1) || !same_identity(a, b) {
                    return false;
                }
                let Ok(place) = u32::try_from(base.saturating_add(k)) else { return false };
                path.push(place);
                if !Arc::ptr_eq(&a.sheet, &b.sheet) {
                    out.push(Replaced {
                        sheet: SheetRef::Shape(ShapeRef { owner, path: path.clone() }),
                        was: Arc::clone(&a.sheet),
                        now: Arc::clone(&b.sheet),
                    });
                }
                let within = a.children.is_same_list_as(&b.children)
                    || (path.len() < MAX_SHAPE_DEPTH && replaced_in(&a.children, &b.children, owner, path, out, ev));
                path.pop();
                if !within {
                    return false;
                }
            }
        }
        base = base.saturating_add(a_chunk.len());
    }
    true
}

/// Whether the formulas two sheets hold are the same formulas in the same places: what the graph reads of a sheet. Each formula that is not the same
/// allocation is compared by its text, and charged by the length of it. **A section behind the same pointer in both is the same** and is not walked
/// (an edit that writes a shape's cells leaves its sections shared with the version before, and a move of ten thousand connectors walked the
/// route of each, thousands of rows of constants, twice): with as many sections in both, the cells directly under the sheets are compared, then each section
/// that is not shared with the one in its place. (Sheets that are the same part by part are the same; a difference found part by part where the whole lists
/// would agree, a formula moved between two sections of one key, only makes the sheet classified again.)
pub(crate) fn same_formulas(ev: &mut Evaluator<'_, '_>, was: &Sheet, now: &Sheet) -> Option<bool> {
    // **The links to the styles are what a sheet's inherited formulas are found by**: a sheet given another style reads what that style's formulas read.
    if was.links != now.links {
        return Some(false);
    }
    if was.sections.len() != now.sections.len() {
        return same_formula_lists(ev, local_formulas(was, None), local_formulas(now, None));
    }
    if !same_formula_lists(ev, local_formulas(was, Some(None)), local_formulas(now, Some(None)))? {
        return Some(false);
    }
    for (at, (a, b)) in was.sections.iter().zip(now.sections.iter()).enumerate() {
        if Arc::ptr_eq(a, b) {
            continue;
        }
        if !same_formula_lists(ev, local_formulas(was, Some(Some(at))), local_formulas(now, Some(Some(at))))? {
            return Some(false);
        }
    }
    Some(true)
}

/// The cells of `sheet` that hold a formula, with it, in the order a walk of the sheet meets them: all of them (`None`), or those of one part: directly under the
/// sheet (`Some(None)`), or of the section in place `n` (`Some(Some(n))`). With **how many cells hold `Inh`** (the formula they take is the chain's: the cell that turns into one, or out of
/// one, changes what the sheet reads), which costs no step.
fn local_formulas<'a>(sheet: &'a Sheet, part: Option<Option<usize>>) -> Formulas<'a> {
    let mut out: Vec<(CellAddr, &'a Arc<diacraft_doc::Formula>)> = Vec::new();
    let mut inherit = 0_usize;
    let mut take = |addr: CellAddr, cell: &'a diacraft_doc::Cell| match &cell.formula {
        FormulaSlot::Local(formula) => out.push((addr, formula)),
        FormulaSlot::Inherit => inherit = inherit.saturating_add(1),
        _ => {}
    };
    match part {
        None => {
            each_own_cell(sheet, &mut take);
            for section in &sheet.sections {
                each_section_cell(section, &mut take);
            }
        }
        Some(None) => each_own_cell(sheet, &mut take),
        Some(Some(n)) => {
            if let Some(section) = sheet.sections.get(n) {
                each_section_cell(section, &mut take);
            }
        }
    }
    Formulas { list: out, inherit }
}

/// Whether two lists of formulas, by their places, are the same: the comparison [`same_formulas`] makes, of the whole sheets or of a part of each.
fn same_formula_lists(ev: &mut Evaluator<'_, '_>, before: Formulas<'_>, after: Formulas<'_>) -> Option<bool> {
    // Each formula looked at is a step, as asking it whether it reads beyond its sheet is.
    if !ev.steps(before.list.len().saturating_add(after.list.len())) {
        return None;
    }
    if before.list.len() != after.list.len() || before.inherit != after.inherit {
        return Some(false);
    }
    for ((a_addr, a), (b_addr, b)) in before.list.iter().zip(after.list.iter()) {
        if a_addr != b_addr {
            return Some(false);
        }
        if Arc::ptr_eq(a, b) {
            continue;
        }
        if !ev.work(a.source.len()) {
            return None;
        }
        if a != b {
            return Some(false);
        }
    }
    Some(true)
}

/// Whether two sheets hold the same sections and rows: the same keys in the same places, none deleted or retyped that was not. (What a reference to a row of
/// the sheet is spelled as depends on them, not on the cells in them.)
fn same_rows(was: &Sheet, now: &Sheet) -> bool {
    if was.sections.len() != now.sections.len() {
        return false;
    }
    was.sections.iter().zip(now.sections.iter()).all(|(a, b)| {
        Arc::ptr_eq(a, b)
            || (a.name == b.name
                && a.ix == b.ix
                && a.del == b.del
                && a.rows.len() == b.rows.len()
                && a.rows.iter().zip(b.rows.iter()).all(|(x, y)| {
                    Arc::ptr_eq(x, y)
                        || (x.name == y.name && x.ix == y.ix && x.del == y.del && x.row_type == y.row_type && x.local_name == y.local_name)
                }))
    })
}

/// Whether two lists of one kind of part are the same list or hold the same parts.
fn same_list<T: PartialEq>(a: &SharedVec<Arc<T>>, b: &SharedVec<Arc<T>>) -> bool {
    a.is_same_list_as(b) || a == b
}

/// Whether two lists of pages hold the same pages as far as a reference to a page goes: the `ID` and the names, in the same places. The pages' content
/// is not read (the page the graph is for is held beside).
fn same_pages(a: &SharedVec<Arc<Page>>, b: &SharedVec<Arc<Page>>) -> bool {
    if a.is_same_list_as(b) {
        return true;
    }
    if a.len() != b.len() {
        return false;
    }
    a.chunk_arcs().iter().zip(b.chunk_arcs()).all(|(x, y)| {
        Arc::ptr_eq(x, y)
            || (x.len() == y.len()
                && x.iter().zip(y.iter()).all(|(p, q)| Arc::ptr_eq(p, q) || (p.id == q.id && p.name == q.name && p.name_u == q.name_u)))
    })
}

/// The `ID`s of the shapes of `list` from place `from` on and of every member of theirs, to the depth a walk of the page goes. Each shape is a step; `None` when the steps ran out.
fn added_ids(list: &ShapeList, from: usize, ev: &mut Evaluator<'_, '_>) -> Option<HashSet<u32>> {
    let mut ids: HashSet<u32> = HashSet::new();
    let mut stack: Vec<(usize, &Shape)> = Vec::new();
    for place in from..list.len() {
        stack.push((1, &**list.get(place)?));
        while let Some((depth, shape)) = stack.pop() {
            if !ev.steps(1) {
                return None;
            }
            ids.insert(shape.id);
            if depth < MAX_SHAPE_DEPTH {
                stack.extend(shape.children.iter().map(|member| (depth.saturating_add(1), &**member)));
            }
        }
    }
    Some(ids)
}

/// The entries the `Connect` rows of `page` make: the end cells of each glued connector read the pose of the shape it is glued to. With the `ID`s rows name that no shape of the page has
/// (such a row makes no entry, and a shape added with that `ID` may give it some).
fn connect_entries(ev: &mut Evaluator<'_, '_>, page: &Page) -> (Found, HashSet<u32>) {
    let mut found = Found::default();
    let mut unfound: HashSet<u32> = HashSet::new();
    let owner = Owner::Page(page.id);
    let mut seq = 0_u32;
    for connect in page.connects.iter() {
        let Some(from_cell) = connect.from_cell.as_deref() else { continue };
        if !ev.steps(1) {
            return (found, unfound);
        }
        let (from, to) = (ev.shape_by_id(owner, connect.from_sheet), ev.shape_by_id(owner, connect.to_sheet));
        for (end, id) in [(&from, connect.from_sheet), (&to, connect.to_sheet)] {
            if end.is_none() {
                unfound.insert(id);
            }
        }
        let (Some(from), Some(to)) = (from, to) else { continue };
        let to_keys = pose_keys(&SheetRef::Shape(to));
        for name in end_cells(from_cell) {
            let reader: Reader = (SheetRef::Shape(from.clone()), CellAddr { section: None, row: None, cell: CellName::new(name) });
            for key in &to_keys {
                if !found.charge(ev, READING_BYTES) {
                    return (found, unfound);
                }
                found.cross.push((key.clone(), reader.clone(), connect_ord(seq)));
            }
            seq = seq.saturating_add(1);
        }
    }
    (found, unfound)
}
