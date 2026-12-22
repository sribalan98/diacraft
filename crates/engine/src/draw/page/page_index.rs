//! What a drop asks of the shapes of a page, kept chunk by chunk: the highest `ID` and the count of the shapes (the new shape's `ID` and the page's
//! limit), where a shape is, whether a shape may be a container it falls into, and whether a name is taken (`names.rs`). Without it each
//! question is a walk of the whole list, and a drop costs more on every shape the page holds.
//!
//! [`PageIndex`] keeps, for each chunk of a shape list ([`diacraft_doc::SharedVec`], 64 shapes) that was asked about, figures read off that chunk
//! alone, so nothing here is a second truth, and a figure that is not kept is read again. The first question about a list reads every shape of it; a
//! question after an edit reads the chunks the edit replaced (a drop replaces the last of the page's) and looks the others up. The session keeps one
//! and enters it ([`InUse`]) for the time of an edit, and for the questions it asks of a page outside one (`Session::id_floor`,
//! `Session::page_stats`); a call with no index in use reads the whole list.

mod charge;
mod entry;
mod facts;
mod in_use;
mod kept_page_index;

use charge::Charge;
use entry::Entry;
use facts::Facts;
pub(crate) use in_use::InUse;
pub(crate) use kept_page_index::KeptPageIndex;

use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};
use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};
use std::sync::{Arc, Mutex, PoisonError};

use diacraft_doc::{CHUNK, Document, MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, Owner, ShapeList, ShapeRef, Sheet};

use crate::memory::Hold;

/// The fewest entries at which the entries of chunks that are gone are looked for.
const LOOK_AT: usize = 1_024;

thread_local! {
    /// The index of the session that is editing on this thread, while it is.
    static CURRENT: RefCell<Option<Arc<Mutex<PageIndex>>>> = const { RefCell::new(None) };
}

/// The facts of the chunks read, by the address of the chunk.
///
/// **It cannot be stale.** It holds a `Weak` to each chunk it read. A list writes a chunk through `Arc::make_mut`, which gives a chunk that a `Weak`
/// watches (or that another copy of the document shares) a new allocation and never changes it in place, and nothing else reaches the shapes of a
/// chunk; while the `Weak` lives no other chunk is given its allocation. So nothing is told of an edit: an undo, a redo, a command that is put back
/// or a file opened over the drawing leave the chunks it knows as they were, and the others are read.
///
/// **Depth.** The walks of the model stop at [`MAX_SHAPE_DEPTH`] levels, and one chunk can stand at several depths (an ungroup, an undo, a list two
/// documents share): what was read of a chunk is used at another depth only when nothing in it was left unread and all of it is within the bound
/// there. A chunk that reaches the bound is read again at each other depth.
///
/// The entries of chunks that are gone are let go once there are twice as many entries as the last such look left ([`LOOK_AT`] at the least). A
/// session's index charges its table and the chunks it holds to the process read budget as it fills, outside edits too.
#[derive(Debug)]
pub(crate) struct PageIndex {
    chunks: HashMap<usize, Entry>,
    /// An index kept between questions publishes as each chunk is added. A temporary index has no hold.
    charge: Option<Charge>,
    /// The entries at which those of chunks that are gone are looked for next.
    look_at: usize,
}

impl PageIndex {
    fn kept() -> Self {
        Self { charge: Some(Charge { hold: Hold::new(0), entries: 0, table: 0 }), ..Self::default() }
    }

    /// The facts of the `at`-th chunk of `list`, read if they are not kept for that depth. `depth` is how deep the list is: the shapes of a list at [`MAX_SHAPE_DEPTH`] are not looked into.
    fn facts(&mut self, list: &ShapeList, at: usize, depth: usize) -> Option<Arc<Facts>> {
        let chunk = list.chunk_arcs().get(at)?;
        let address = Arc::as_ptr(chunk) as usize;
        if let Some(entry) = self.chunks.get(&address)
            && entry.chunk.as_ptr() == Arc::as_ptr(chunk)
            && entry.stands_at(depth)
        {
            return Some(Arc::clone(&entry.facts));
        }
        crate::tally::draw::shape_read(chunk.len());
        let mut facts = Facts {
            lowest: u32::MAX,
            highest: 0,
            count: 0,
            ties_or_type: false,
            typed_inside: false,
            ends: false,
            masters: Box::default(),
            levels: 1,
            cut: false,
            names: Box::default(),
            inner: Box::default(),
        };
        let mut masters = BTreeSet::new();
        let mut names = Vec::new();
        let mut named_inside = Vec::new();
        let first = at.saturating_mul(CHUNK);
        for place in first..first.saturating_add(chunk.len()) {
            let Some(shape) = list.get(place) else { break };
            // A deleted-member marker is no shape: its `ID` keeps none from a new shape, and it is not counted.
            if !shape.del {
                facts.lowest = facts.lowest.min(shape.id);
                facts.highest = facts.highest.max(shape.id);
                facts.count = facts.count.saturating_add(1);
            }
            let typed = declares_a_structure(&shape.sheet);
            facts.typed_inside |= typed;
            facts.ties_or_type |= typed || shape.sheet.cell("Relationships").is_some();
            facts.ends |= shape.sheet.cell("BeginX").is_some();
            masters.extend(shape.master);
            // A deleted member of a master (`Del`) is no shape of the page, and its name holds nothing.
            if !shape.del {
                names.extend(shape.name.as_deref().map(mark));
            }
            if depth < MAX_SHAPE_DEPTH {
                for inner in 0..shape.children.chunk_count() {
                    let Some(inside) = self.facts(&shape.children, inner, depth + 1) else { break };
                    facts.lowest = facts.lowest.min(inside.lowest);
                    facts.highest = facts.highest.max(inside.highest);
                    facts.count = facts.count.saturating_add(inside.count);
                    facts.typed_inside |= inside.typed_inside;
                    facts.levels = facts.levels.max(inside.levels.saturating_add(1));
                    facts.cut |= inside.cut;
                    if inside.names_something() && !shape.del {
                        named_inside.push(inside);
                    }
                }
            } else {
                facts.cut |= !shape.children.is_empty();
            }
        }
        facts.masters = masters.into_iter().collect();
        names.sort_unstable();
        names.dedup();
        facts.names = names.into_boxed_slice();
        facts.inner = named_inside.into_boxed_slice();
        let facts = Arc::new(facts);
        self.let_go();
        let entry = Entry { chunk: Arc::downgrade(chunk), depth, facts: Arc::clone(&facts) };
        let bytes = entry.allocation_bytes();
        let old = self.chunks.insert(address, entry);
        if let Some(charge) = &mut self.charge {
            let total = charge.inserted(old.as_ref().map_or(0, Entry::allocation_bytes), bytes, self.chunks.capacity());
            charge.hold.set(total);
        }
        Some(facts)
    }

    /// Lets go of the entries of chunks that are gone, once there are enough of them to be worth a look.
    fn let_go(&mut self) {
        if self.chunks.len() < self.look_at {
            return;
        }
        self.chunks.retain(|_, entry| entry.retain_for(self.charge.as_mut()));
        self.look_at = self.chunks.len().saturating_mul(2).max(LOOK_AT);
    }

    /// The highest `ID` among the shapes of `list` and those inside them (0 for none), and how many there are.
    pub(crate) fn stats(&mut self, list: &ShapeList) -> (u32, usize) {
        (0..list.chunk_count())
            .filter_map(|at| self.facts(list, at, 1))
            .fold((0, 0), |(highest, count), f| (highest.max(f.highest), count.saturating_add(f.count)))
    }

    /// The path of the first shape of `list` (document order, a group before its members) with the `ID` `id`, as `Document::find_shape` gives it.
    pub(crate) fn find(&mut self, list: &ShapeList, id: u32) -> Option<Vec<u32>> {
        self.find_at(list, id, 1)
    }

    fn find_at(&mut self, list: &ShapeList, id: u32, depth: usize) -> Option<Vec<u32>> {
        for at in 0..list.chunk_count() {
            let facts = self.facts(list, at, depth)?;
            if id < facts.lowest || id > facts.highest {
                continue;
            }
            let first = at.saturating_mul(CHUNK);
            for place in first..first.saturating_add(CHUNK) {
                let Some(shape) = list.get(place) else { break };
                let step = u32::try_from(place).ok()?;
                if shape.id == id && !shape.del {
                    return Some(vec![step]);
                }
                if depth < MAX_SHAPE_DEPTH
                    && let Some(mut rest) = self.find_at(&shape.children, id, depth + 1)
                {
                    rest.insert(0, step);
                    return Some(rest);
                }
            }
        }
        None
    }

    /// Whether a shape of `list` or inside one has exactly the `Name` `name`, the shape with the `ID` `except` and what is in it apart.
    /// Only the shapes of a chunk whose marks hold the name's are read.
    pub(crate) fn holds_name(&mut self, list: &ShapeList, name: &str, except: Option<u32>) -> bool {
        self.holds_name_at(list, name, mark(name), except, 1)
    }

    fn holds_name_at(&mut self, list: &ShapeList, name: &str, marked: u64, except: Option<u32>, depth: usize) -> bool {
        for at in 0..list.chunk_count() {
            let Some(facts) = self.facts(list, at, depth) else { break };
            if !facts.may_name(marked) {
                continue;
            }
            let first = at.saturating_mul(CHUNK);
            for place in first..first.saturating_add(CHUNK) {
                let Some(shape) = list.get(place) else { break };
                if shape.del || except == Some(shape.id) {
                    continue;
                }
                if shape.name.as_deref() == Some(name)
                    || (depth < MAX_SHAPE_DEPTH && self.holds_name_at(&shape.children, name, marked, except, depth + 1))
                {
                    return true;
                }
            }
        }
        false
    }

    /// Whether a shape of page `page` of `doc` may be a container: it says yes for every page that `container::Page::read` finds one on, and may say yes for a page that holds none. A
    /// shape can be a container only by a `Relationships` cell of its own, or by a `User.msvStructureType` that it, its master or the root style holds. It says yes for a page that is not
    /// there and for one of more shapes than the model allows, which that read refuses in its own words.
    pub(crate) fn may_hold_containers(&mut self, doc: &Document, page: u32) -> bool {
        let Some(p) = doc.page(page) else { return true };
        if p.shapes.len() > MAX_SHAPES_PER_PAGE || doc.style(0).is_some_and(|root| declares_a_structure(&root.sheet)) {
            return true;
        }
        let mut masters = BTreeSet::new();
        for at in 0..p.shapes.chunk_count() {
            let Some(facts) = self.facts(&p.shapes, at, 1) else { return true };
            if facts.ties_or_type {
                return true;
            }
            masters.extend(facts.masters.iter().copied());
        }
        if masters.is_empty() {
            return false;
        }
        doc.masters
            .iter()
            .filter(|m| masters.contains(&m.id))
            .any(|m| (0..m.shapes.chunk_count()).any(|at| self.facts(&m.shapes, at, 1).is_none_or(|f| f.typed_inside)))
    }
}

impl PageIndex {
    /// The chunks of the list of page `page` that may hold a one-dimensional shape of the page's own (a shape with a `BeginX` of its own): what the search for a connector under a shape
    /// dropped or moved reads (`connector_split.rs`), so that a drop on a page of boxes reads none of their shapes. `None` for a page that is not there.
    pub(crate) fn chunks_with_ends(&mut self, doc: &Document, page: u32) -> Option<Vec<usize>> {
        let p = doc.page(page)?;
        Some((0..p.shapes.chunk_count()).filter(|at| self.facts(&p.shapes, *at, 1).is_none_or(|facts| facts.ends)).collect())
    }
}

impl Default for PageIndex {
    fn default() -> Self {
        Self { chunks: HashMap::new(), charge: None, look_at: LOOK_AT }
    }
}

/// The mark of a name in [`Facts::names`].
fn mark(name: &str) -> u64 {
    BuildHasherDefault::<DefaultHasher>::default().hash_one(name)
}

/// Whether `sheet` holds a `User.msvStructureType` row of its own, deleted or not.
fn declares_a_structure(sheet: &Sheet) -> bool {
    sheet
        .sections
        .iter()
        .filter(|s| s.name.as_str() == "User")
        .any(|s| s.rows.iter().any(|r| r.name.as_deref().is_some_and(|n| n.eq_ignore_ascii_case("msvStructureType"))))
}

/// Asks the index of the session that is editing on this thread, or with none an index that lives for the question (which reads the whole list).
pub(crate) fn ask<T>(f: impl FnOnce(&mut PageIndex) -> T) -> T {
    match CURRENT.with(|current| current.borrow().clone()) {
        Some(kept) => f(&mut kept.lock().unwrap_or_else(PoisonError::into_inner)),
        None => f(&mut PageIndex::default()),
    }
}

/// Whether `new` is `old` with shapes put after the others: every shape of `old` is the very shape at the same place of `new`. The chunks the two share are told by their pointers, so
/// the cost is a look at each chunk and a read of the shapes of those that are not shared. A drop puts the new shape after the others.
pub(crate) fn grew_at_end(old: &ShapeList, new: &ShapeList) -> bool {
    if new.len() <= old.len() {
        return false;
    }
    let mut first = 0_usize;
    for (a, b) in old.chunk_arcs().iter().zip(new.chunk_arcs()) {
        let end = first.saturating_add(a.len());
        if !Arc::ptr_eq(a, b) && !(first..end).all(|at| matches!((old.get(at), new.get(at)), (Some(x), Some(y)) if Arc::ptr_eq(x, y))) {
            return false;
        }
        first = end;
    }
    true
}

/// The first shape of page `page` (document order, a group before its members) with the `ID` `id`, as `Document::find_shape` gives it, asked of the index in use.
pub(crate) fn find_shape(doc: &Document, page: u32, id: u32) -> Option<ShapeRef> {
    let top = &doc.page(page)?.shapes;
    ask(|index| index.find(top, id)).map(|path| ShapeRef { owner: Owner::Page(page), path })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/page/page_index/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/draw/page/page_index/kani_proofs.rs"]
mod kani_proofs;
