//! **What a model holds in memory, counted by one walk three ways**: the bytes of the allocations the documents of a session hold between them, each allocation once.
//!
//! [`held_bytes_of`] counts documents together, so a drawing and its undo steps, which share nearly everything, count what they share once. [`grown`] counts what an edit **added** by
//! a walk of what the edit copied and not of the drawing: what the two documents share is the same pointer in both, and the walk stops at the first, so an edit of one shape of a
//! million costs a chunk of them. [`Released`] counts what **dropping** documents frees, without changing them. The three charge an allocation **the same price** (the open's
//! [`element_bytes`], a map of cells by its nodes, each string's characters once, kept attributes and nodes once), so a count kept by adding [`grown`] and taking away [`Released`]
//! stays [`held_bytes_of`] while [`grown`] meets every allocation the edits make. It is a count at the least: extension slots are left to a gauge's walk (`slots`). A file says equal
//! units once, so [`floor_of`], the floor of an open's charge, counts them once.

mod by_part;
mod released;
mod slots;

pub use by_part::{HeldByPart, held_by_part};
pub use released::{Freed, Released};

use std::cell::Cell as Counter;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{
    Cells, Connects, Document, FormulaSlot, Master, Page, Passthrough, RawAttrs, RawNode, Section, Shape, ShapeList, SharedVec, Sheet, Style, Text,
    TextPart,
};

use super::FORMULA_NODE_BYTES;
use super::byvalue::{section_key, sheet_floor_key};
use super::cost::{ATTR_PAIR_BYTES, LIST_HEADER_BYTES, PLACED_BYTES, RAW_NODE_BYTES, cells_bytes, element_bytes, tree_text_bytes, vec_bytes};
use super::encode::is_default_sheet;
use super::gauge::{CELLS_MOST, Gauge, ROWS_MOST, SECTIONS_MOST};
use super::vocab::el;

thread_local! {
    static WALKS: Counter<u64> = const { Counter::new(0) };
    static TOUCHED: Counter<u64> = const { Counter::new(0) };
}

/// A list of this many attributes, or a text of this many parts, that a walk of a drawing whole meets again is counted as it was counted, and not walked again.
const LONG_LIST: usize = 64;

/// The address of the allocation behind a pointer to it: what a count by address looks a thing up by.
trait Addr {
    fn addr(&self) -> usize;
}

/// A kind of unit a file says once ([`floor_of`]).
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Said {
    Sheet,
    Section,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Way {
    Held,
    Grown,
    Released,
    /// What a file says of a drawing ([`super::gauge`]): every place an object is said in, with a sheet and a section once in a part.
    Saved,
}

/// The price of each kind of allocation, looked up once and not for each of the millions a walk may meet.
struct Prices {
    sheet: u64,
    section: u64,
    row: u64,
    cell: u64,
    shape: u64,
    text: u64,
    connect: u64,
    extra: u64,
    page: u64,
    master: u64,
    style: u64,
}

pub(super) struct Weigh {
    way: Way,
    price: Prices,
    total: u64,
    /// How much of `total` is **characters** (the strings of the cells and the texts, and the names of the cells): the rest is structure, the elements and the nodes of the maps.
    chars: u64,
    most: u64,
    /// What has been counted (`Held`, `Grown`), by address: only an allocation that more than one place holds is put in, for one that has a single holder cannot be met twice.
    seen: HashSet<(u32, usize)>,
    /// The part of the file the walk is in, for a gauge's growth: **the document's own is 0, and each page and master of the new document is another**. What the walk has counted, and
    /// what the edit moved, are counted by part, for the file says an object in each part that holds it. No other walk tells parts apart.
    part: u32,
    /// What a release has met, by address, with the references to it that are still held (`Released`).
    left: HashMap<usize, usize>,
    /// Whether an allocation that another place holds was counted as new (`Grown`): it may be one that was counted already (what a copy of a cell shares with a cell elsewhere, a
    /// sheet that a new shape shares with one that is held), so that the count is then a figure that may be more than the model holds.
    doubtful: bool,
    /// How many of the bytes counted were in what was **doubtful** (the outermost allocation that another place holds, with all that was counted under it): the most by which the
    /// count may be more than what the model holds.
    doubt_bytes: u64,
    /// How deep inside a doubtful allocation the walk is: its bytes are added once, at the outermost.
    doubt_open: u32,
    /// What the documents the edit started from hold **at the places it changed** (`Grown`): the addresses of the allocations of the chunks of a list that are not the chunks the new
    /// list has in the same place. A shape that an edit put in another place (a z-order change, a delete that shifted the others, a group that took some) is among them and is **not
    /// new**: the document the edit started from holds it, and nothing of it is walked.
    moved: HashMap<usize, u32>,
    /// The units counted, by kind and key, when equal ones are counted once ([`floor_of`]); `None` for the counts of memory.
    said: Option<HashSet<(Said, u64)>>,
    /// What the walk counts of the file besides its price ([`super::gauge`]); `None` for the counts of memory.
    gauge: Option<Box<Gauge>>,
    /// The objects of the chunks of the new lists that are not the chunks the old lists have in the same place (a gauge's growth): with [`Weigh::moved`], what tells an object that
    /// is still in the drawing from one the edit put another in the place of.
    arrived: HashSet<usize>,
}

/// What an edit added to the model: its bytes, and whether some of what it counted may have been counted already.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Added {
    /// The bytes of the allocations of `next` that are not the ones `before` holds in the same places, each once, stopped at the first count past the figure asked for.
    pub bytes: u64,
    /// How many of those bytes are characters (the strings of the cells and the texts, and the names of the cells); the rest are structure.
    pub chars: u64,
    /// Whether an allocation that another place holds was counted as new: a shape that moved to another place of its list, or a string that a cell shares with a cell elsewhere.
    /// The bytes are then a figure that may be more than the model holds, and a count kept from them is made again when it passes the figure it is held to.
    pub doubtful: bool,
    /// How many of the bytes were of what is doubtful: the most that the bytes are more than what the model holds more.
    pub doubt_bytes: u64,
}

impl Weigh {
    fn new(way: Way, most: u64) -> Weigh {
        Weigh {
            way,
            price: Prices {
                sheet: element_bytes(el::SHEET),
                section: element_bytes(el::SECTION),
                row: element_bytes(el::ROW),
                cell: element_bytes(el::CELL),
                shape: element_bytes(el::SHAPE),
                text: element_bytes(el::TEXT),
                connect: element_bytes(el::CONNECT),
                extra: element_bytes(el::EXTRA),
                page: element_bytes(el::PAGE),
                master: element_bytes(el::MASTER),
                style: element_bytes(el::STYLE),
            },
            total: 0,
            chars: 0,
            most,
            seen: HashSet::new(),
            part: 0,
            left: HashMap::new(),
            doubtful: false,
            doubt_bytes: 0,
            doubt_open: 0,
            moved: HashMap::new(),
            said: None,
            gauge: None,
            arrived: HashSet::new(),
        }
    }

    /// A walk of a drawing as its file says it ([`super::gauge::save_figures`]).
    pub(super) fn saved() -> Weigh {
        let mut w = Weigh::new(Way::Saved, u64::MAX);
        w.gauge = Some(Box::default());
        w
    }

    /// A walk of what an edit copied, as a file says it ([`super::gauge::save_growth`]).
    pub(super) fn growth() -> Weigh {
        let mut w = Weigh::new(Way::Grown, u64::MAX);
        w.gauge = Some(Box::default());
        w
    }

    pub(super) fn gauge(&self) -> Option<&Gauge> {
        self.gauge.as_deref()
    }

    pub(super) fn gauge_mut(&mut self) -> Option<&mut Gauge> {
        self.gauge.as_deref_mut()
    }

    /// A part begins: what the parts before it said is said again in it.
    pub(super) fn part_begins(&mut self) {
        if let Some(g) = &mut self.gauge {
            g.part_seen.clear();
        }
    }

    /// The price counted, and what the gauge did.
    pub(super) fn finish(self) -> (u64, Gauge) {
        (self.total, self.gauge.map(|g| *g).unwrap_or_default())
    }

    /// Looks at an allocation: the tests count the looks of the counts of memory, which a gauge's walk is not.
    fn looked(&self) {
        if self.gauge.is_none() {
            TOUCHED.with(|c| c.set(c.get().saturating_add(1)));
        }
    }

    /// The part of the file that what is counted is counted in: the walk's own for a gauge's, and none for the counts of memory, which hold an allocation once whatever the parts.
    fn part_key(&self) -> u32 {
        if self.gauge.is_some() { self.part } else { 0 }
    }

    /// Whether an allocation the walk did not count, which is not the one in the same place before, is said again by the file where the walk found it (a gauge's growth).
    fn again<T: ?Sized>(&self, a: &Arc<T>, old: Option<&Arc<T>>) -> bool {
        self.gauge.is_some() && self.way == Way::Grown && !old.is_some_and(|o| Arc::ptr_eq(o, a))
    }

    /// Whether a unit of this key was counted, when equal units are counted once: it is noted as counted. Never for a count of memory.
    fn said_before(&mut self, kind: Said, key: impl FnOnce() -> u64) -> bool {
        self.said.as_mut().is_some_and(|said| !said.insert((kind, key())))
    }

    fn add(&mut self, n: u64) {
        self.total = self.total.saturating_add(n);
    }

    /// Counts characters: bytes of a string that a copy of a place shares and that are held once, which an edit may make by the megabyte where it adds no element.
    fn add_chars(&mut self, n: u64) {
        self.add(n);
        self.chars = self.chars.saturating_add(n);
    }

    fn over(&self) -> bool {
        self.total > self.most
    }

    /// Whether `a` is to be counted, with what it holds: **new to the count**. `old` is the allocation in the same place of the document the edit started from (`Grown`), and is
    /// never counted again. A release (`Released`) lets go of one reference to `a`, and counts it when that was the last.
    fn take<T: ?Sized>(&mut self, a: &Arc<T>, old: Option<&Arc<T>>) -> bool {
        self.looked();
        let count = Arc::strong_count(a);
        let at = Arc::as_ptr(a).cast::<u8>().addr();
        match self.way {
            Way::Saved => true,
            Way::Released => {
                if count <= 1 {
                    return true;
                }
                let rest = self.left.entry(at).or_insert(count);
                *rest = rest.saturating_sub(1);
                *rest == 0
            }
            Way::Held | Way::Grown => {
                if old.is_some_and(|o| Arc::ptr_eq(o, a)) {
                    return false;
                }
                // What the document the edit started from holds in a place the edit changed is not new, wherever the edit put it **in that part**: the file says it again in another.
                if self.way == Way::Grown && self.moved.get(&at).is_some_and(|part| *part == self.part_key()) {
                    return false;
                }
                if count <= 1 {
                    return true;
                }
                // What a gauge's growth has counted it has counted **in this part**: the file says an allocation in each part that holds it, as the walk of a drawing whole does.
                let first = self.seen.insert((self.part_key(), at));
                if first && self.way == Way::Grown {
                    self.doubtful = true;
                }
                first
            }
        }
    }

    /// Runs `f` as the walk of an allocation that another place holds (`shared`), and counts what it added as doubtful when it is the outermost.
    fn doubting(&mut self, shared: bool, f: impl FnOnce(&mut Weigh)) {
        if shared && self.way == Way::Grown && self.doubt_open == 0 {
            let before = self.total;
            self.doubt_open = 1;
            f(self);
            self.doubt_open = 0;
            self.doubt_bytes = self.doubt_bytes.saturating_add(self.total.saturating_sub(before));
        } else {
            f(self);
        }
    }

    /// The characters of a string allocation, once.
    fn string(&mut self, s: &Arc<str>, old: Option<&Arc<str>>) {
        let new = self.take(s, old);
        if new {
            self.add_chars(len(s));
            if self.way == Way::Grown && self.doubt_open == 0 && Arc::strong_count(s) > 1 {
                self.doubt_bytes = self.doubt_bytes.saturating_add(len(s));
            }
        }
        let again = !new && self.again(s, old);
        if let Some(g) = &mut self.gauge {
            if new {
                g.text(s);
            } else if again {
                g.unpriced(s);
            }
        }
    }

    /// The attributes an object keeps without a field (`RawAttrs`): the list, once, and the characters of each name and value. A copy of an object holds the same list, and an edit
    /// of one attribute copies it; the list is the unit, as a sheet is. (The save's floor counts what an open charges for them at the least: the room of the list and the characters.)
    fn raw(&mut self, raw: &RawAttrs, old: Option<&RawAttrs>) {
        let Some(list) = raw.shared_list() else { return };
        let old_list = old.and_then(RawAttrs::shared_list);
        let new = self.take(list, old_list);
        if !new && !self.again(list, old_list) {
            return;
        }
        // A list the file says again at another place is counted there as at the first, whatever stood in that place before.
        let old_list = if new { old_list } else { None };
        let at = Arc::as_ptr(list).cast::<u8>().addr();
        let long = list.len() > LONG_LIST;
        if long && (!new || self.way == Way::Saved) && self.say_kept_again(at) {
            return;
        }
        let before = self.counted();
        if let Some(g) = &mut self.gauge {
            // Each is an `attr` element of a name and a value.
            g.elements(u64::try_from(list.len()).unwrap_or(u64::MAX), 2);
        }
        self.add(vec_bytes(list.len(), ATTR_PAIR_BYTES).saturating_add(LIST_HEADER_BYTES));
        for (i, (name, value)) in list.iter().enumerate() {
            let was = old_list.and_then(|o| o.get(i));
            self.string(name, was.map(|p| &p.0));
            self.string(value, was.map(|p| &p.1));
        }
        // A walk that passed what the place held before did not count the whole list, so that it is not what another place says.
        if long && old_list.is_none() {
            self.remember_kept(at, before);
        }
    }

    /// The nodes an object keeps without a field (`Passthrough`, kept content): the list once, and each node with what it holds, by a stack of its own (an element may hold elements,
    /// to the depth the codec keeps, and nothing here recurses on it).
    fn passthrough(&mut self, kept: &Passthrough, old: Option<&Passthrough>) {
        let Some(list) = kept.shared_list() else { return };
        let old_list = old.and_then(Passthrough::shared_list);
        let at = Arc::as_ptr(list).cast::<u8>().addr();
        if !self.take(list, old_list) {
            if self.again(list, old_list) {
                self.say_kept_again(at);
            }
            return;
        }
        // A walk of a drawing whole walks a list that many objects hold once, and counts what it counted of it for each (a gauge's walk takes every place of it).
        if self.way == Way::Saved && self.say_kept_again(at) {
            return;
        }
        let before = self.counted();
        self.add(vec_bytes(list.len(), PLACED_BYTES).saturating_add(LIST_HEADER_BYTES));
        if let Some(g) = &mut self.gauge {
            // The `kept` element that holds each node of the list, with the place it followed.
            g.elements(u64::try_from(list.len()).unwrap_or(u64::MAX), 1);
        }
        self.kept_nodes(list.iter().map(|placed| &placed.node).collect());
        if self.over() {
            return;
        }
        self.remember_kept(at, before);
    }

    /// The nodes of `stack`, each with what it holds, by a stack of their own.
    fn kept_nodes(&mut self, mut stack: Vec<&RawNode>) {
        while let Some(node) = stack.pop() {
            if self.over() {
                return;
            }
            if let Some(g) = &mut self.gauge {
                // A kept element is an `el` with its name, and each of its attributes an `attr` element ([`Weigh::raw`]); a text, a comment or an instruction is an element with its
                // content.
                g.element(match node {
                    RawNode::Element(_) => 1,
                    RawNode::Text(_) | RawNode::Comment(_) => 2,
                    RawNode::Pi { .. } => 3,
                });
            }
            match node {
                RawNode::Text(s) | RawNode::Comment(s) => self.string(s, None),
                RawNode::Pi { target, data } => {
                    self.string(target, None);
                    self.string(data, None);
                }
                RawNode::Element(e) => {
                    self.string(&e.name, None);
                    self.raw(&e.attrs, None);
                    self.add(vec_bytes(e.children.len(), RAW_NODE_BYTES));
                    stack.extend(e.children.iter());
                }
            }
        }
    }

    /// The price, the XML, the items and the price the gauge holds apart, as counted so far.
    fn counted(&self) -> [u64; 4] {
        self.gauge.as_ref().map_or([0; 4], |g| [self.total, g.xml, g.items, g.extra])
    }

    /// Keeps what the walk of the list of kept nodes at `at` counted, from what was counted `before` it (a gauge only).
    fn remember_kept(&mut self, at: usize, before: [u64; 4]) {
        let now = self.counted();
        if let Some(g) = &mut self.gauge {
            let mut counted = [0; 4];
            for (slot, (now, before)) in counted.iter_mut().zip(now.iter().zip(&before)) {
                *slot = now.saturating_sub(*before);
            }
            g.kept.insert(at, counted);
        }
    }

    /// Counts the list of kept nodes at `at` once more, as it was counted when it was walked, and says whether it had been.
    fn say_kept_again(&mut self, at: usize) -> bool {
        let Some(g) = &mut self.gauge else { return false };
        let Some([price, xml, items, extra]) = g.kept.get(&at).copied() else { return false };
        g.xml = g.xml.saturating_add(xml);
        g.items = g.items.saturating_add(items);
        g.extra = g.extra.saturating_add(extra).saturating_add(price);
        true
    }

    /// The connects of a page or a master: the list once, a connect at what an open charges its element, and the characters of the cell names it holds and its attributes.
    fn connects(&mut self, connects: &Connects, old: Option<&Connects>) {
        let Some(list) = connects.shared_list() else { return };
        let old_list = old.and_then(Connects::shared_list);
        if !self.take(list, old_list) {
            return;
        }
        self.add(LIST_HEADER_BYTES);
        for (i, connect) in list.iter().enumerate() {
            let was = old_list.and_then(|o| o.get(i));
            self.add(self.price.connect);
            // The save makes each connect a child of the root of the part: a gauge holds the items of the largest of them, and not of the list.
            self.child_of_the_root(|w| {
                if let Some(g) = &mut w.gauge {
                    g.element(8);
                }
                if let Some(cell) = &connect.from_cell {
                    w.string(cell, was.and_then(|c| c.from_cell.as_ref()));
                }
                if let Some(cell) = &connect.to_cell {
                    w.string(cell, was.and_then(|c| c.to_cell.as_ref()));
                }
                w.raw(&connect.raw, was.map(|c| &c.raw));
                w.kept_slot(&connect.ext, was.map(|c| &c.ext));
            });
            if self.over() {
                return;
            }
        }
    }

    /// The cells of a map: its nodes, each cell's own bytes, and the characters of each name and of what it holds.
    fn cells(&mut self, cells: &Cells, old: Option<&Cells>) {
        self.add(cells_bytes(cells.len()));
        self.add(u64::try_from(cells.len()).unwrap_or(u64::MAX).saturating_mul(self.price.cell));
        if let Some(g) = &mut self.gauge {
            g.within(cells.len(), CELLS_MOST.0, CELLS_MOST.1);
        }
        for (name, cell) in cells {
            self.add_chars(len(name.as_str()));
            if let Some(g) = &mut self.gauge {
                let said = [cell.value.is_some(), !matches!(cell.formula, FormulaSlot::Absent), cell.unit.is_some(), cell.error.is_some()];
                g.element(1 + said.iter().map(|s| u64::from(*s)).sum::<u64>());
                g.name(name.as_str());
                g.text(name.as_str());
            }
            let same = old.and_then(|o| o.get(name));
            if let Some(v) = &cell.value {
                self.string(v.shared_text(), same.and_then(|o| o.value.as_ref()).map(diacraft_doc::Value::shared_text));
            }
            if let Some(unit) = &cell.unit {
                self.string(unit, same.and_then(|o| o.unit.as_ref()));
            }
            if let Some(error) = &cell.error {
                self.string(error, same.and_then(|o| o.error.as_ref()));
            }
            if let FormulaSlot::Local(f) = &cell.formula {
                let was = match same.map(|o| &o.formula) {
                    Some(FormulaSlot::Local(was)) => Some(was),
                    _ => None,
                };
                let new = self.take(f, was);
                if new {
                    self.add_chars(len(&f.source));
                    // The model holds the tree of a formula that parsed beside its text, and an open of the file is charged for it (`FORMULA_NODE_BYTES` a node, and the strings it
                    // copies). A gauge's walk counts the nodes apart ([`Gauge::formula`]), and the floor of an open's charge is of what no reader is charged more than.
                    if self.gauge.is_none() && self.said.is_none() {
                        self.add(formula_tree_bytes(f));
                    }
                }
                let again = !new && self.again(f, was);
                if (new || again)
                    && let Some(g) = &mut self.gauge
                {
                    if new {
                        g.text(&f.source);
                    } else {
                        g.unpriced(&f.source);
                    }
                    g.formula(f);
                }
            }
            self.raw(&cell.raw, same.map(|o| &o.raw));
            if let Some(extra) = &cell.extra {
                let was = same.and_then(|o| o.extra.as_ref());
                let new = self.take(extra, was);
                if new || self.again(extra, was) {
                    let was = if new { was } else { None };
                    self.add(self.price.extra);
                    if let Some(g) = &mut self.gauge {
                        g.element(0);
                    }
                    if let Some(text) = &extra.text {
                        self.string(text, was.and_then(|o| o.text.as_ref()));
                    }
                    self.passthrough(&extra.passthrough, was.map(|o| &o.passthrough));
                    self.kept_slot(&extra.ext, was.map(|o| &o.ext));
                }
            }
            if self.over() {
                return;
            }
        }
    }

    fn sheet(&mut self, s: &Arc<Sheet>, old: Option<&Arc<Sheet>>) {
        let shared = Arc::strong_count(s) > 1;
        self.doubting(shared, |w| w.sheet_walk(s, old));
    }

    fn sheet_walk(&mut self, s: &Arc<Sheet>, old: Option<&Arc<Sheet>>) {
        if !self.take(s, old) {
            self.said_by_name(s, old);
            return;
        }
        // The floor of an open's charge (`said`): the empty sheet has no element in a file, so the open is charged nothing for it, and a sheet that equals one counted is said by a `same`.
        // The counts of memory count both: each is an allocation that is held.
        if self.said.is_some() && (is_default_sheet(s) || self.said_before(Said::Sheet, || sheet_floor_key(s))) {
            return;
        }
        if self.part_has_said(s.addr()) {
            return;
        }
        if let Some(g) = &mut self.gauge {
            g.within(s.sections.len(), SECTIONS_MOST.0, SECTIONS_MOST.1);
            g.element(5);
        }
        self.add(self.price.sheet);
        self.cells(&s.cells, old.map(|o| &o.cells));
        self.raw(&s.raw, old.map(|o| &o.raw));
        self.passthrough(&s.passthrough, old.map(|o| &o.passthrough));
        self.kept_slot(&s.ext, old.map(|o| &o.ext));
        for (i, section) in s.sections.iter().enumerate() {
            let old_section = old.and_then(|o| o.sections.get(i));
            // A section that another place holds (the group and the shapes of an `.odg` that share one) is the doubt of the count when it is met as new, as a sheet is.
            let shared = Arc::strong_count(section) > 1;
            self.doubting(shared, |w| w.section_walk(section, old_section));
            if self.over() {
                return;
            }
        }
    }

    fn section_walk(&mut self, section: &Arc<Section>, old_section: Option<&Arc<Section>>) {
        if !self.take(section, old_section) {
            self.said_by_name(section, old_section);
            return;
        }
        if self.said_before(Said::Section, || section_key(section)) || self.part_has_said(section.addr()) {
            return;
        }
        if let Some(g) = &mut self.gauge {
            g.within(section.rows.len(), ROWS_MOST.0, ROWS_MOST.1);
            g.element(4);
            g.name(section.name.as_str());
            g.text(section.name.as_str());
        }
        self.add(self.price.section);
        self.cells(&section.cells, old_section.map(|o| &o.cells));
        self.raw(&section.raw, old_section.map(|o| &o.raw));
        self.passthrough(&section.passthrough, old_section.map(|o| &o.passthrough));
        self.kept_slot(&section.ext, old_section.map(|o| &o.ext));
        for (j, row) in section.rows.iter().enumerate() {
            let old_row = old_section.and_then(|o| o.rows.get(j));
            let shared = Arc::strong_count(row) > 1;
            self.doubting(shared, |w| {
                // A row another section holds that the walk of an edit has met is said again in each section, and is counted again.
                if w.take(row, old_row) || w.again(row, old_row) {
                    w.add(w.price.row);
                    if let Some(g) = &mut w.gauge {
                        g.element(5);
                        if let Some(name) = &row.name {
                            g.name(name);
                        }
                        for said in [&row.name, &row.local_name, &row.row_type].into_iter().flatten() {
                            g.unpriced(said);
                        }
                    }
                    w.cells(&row.cells, old_row.map(|o| &o.cells));
                    w.raw(&row.raw, old_row.map(|o| &o.raw));
                    w.passthrough(&row.passthrough, old_row.map(|o| &o.passthrough));
                    w.row_slot(&row.ext, old_row.map(|o| &o.ext));
                }
            });
            if self.over() {
                return;
            }
        }
    }

    fn text(&mut self, t: &Arc<Text>, old: Option<&Arc<Text>>) {
        let shared = Arc::strong_count(t) > 1;
        self.doubting(shared, |w| w.text_walk(t, old));
    }

    /// What a gauge counts of a text besides the strings the walk counts: its elements and its markers, and **all of it** when the walk has met it before and the file says it
    /// again (`again`).
    fn text_said(&mut self, t: &Text, again: bool) {
        let (price, marker) = (self.price.text, element_bytes(el::CP));
        let Some(g) = &mut self.gauge else { return };
        g.element(1);
        if again {
            g.extra = g.extra.saturating_add(price);
        }
        let mut kept: Vec<&RawNode> = Vec::new();
        for part in &t.parts {
            g.element(1);
            match part {
                TextPart::Chars(s) | TextPart::Fld { text: s, .. } => {
                    if again {
                        g.unpriced(s);
                    }
                }
                TextPart::Cp(_) | TextPart::Pp(_) | TextPart::Tp(_) => g.extra = g.extra.saturating_add(marker),
                TextPart::Raw(node) => kept.push(node),
                TextPart::OdfRaw(node) | TextPart::NativeRaw(node) => kept.push(node),
            }
        }
        // The nodes a text keeps among its parts, with what they hold, and what its slot keeps.
        self.kept_nodes(kept);
        self.text_slot(&t.ext);
    }

    fn text_walk(&mut self, t: &Arc<Text>, old: Option<&Arc<Text>>) {
        let new = self.take(t, old);
        if !new && !self.again(t, old) {
            return;
        }
        let at = Arc::as_ptr(t).cast::<u8>().addr();
        // A long text, and one that keeps nodes (which may hold any number of others), is walked once however many places hold it.
        let long = t.parts.len() > LONG_LIST
            || !t.ext.is_empty()
            || t.parts.iter().any(|p| matches!(p, TextPart::Raw(_) | TextPart::OdfRaw(_) | TextPart::NativeRaw(_)));
        if long && (!new || self.way == Way::Saved) && self.say_kept_again(at) {
            return;
        }
        let before = self.counted();
        if !new {
            self.text_said(t, true);
            if long {
                self.remember_kept(at, before);
            }
            return;
        }
        self.text_said(t, false);
        self.add(self.price.text);
        for (i, part) in t.parts.iter().enumerate() {
            if let TextPart::Chars(s) | TextPart::Fld { text: s, .. } = part {
                let was = match old.and_then(|o| o.parts.get(i)) {
                    Some(TextPart::Chars(was) | TextPart::Fld { text: was, .. }) => Some(was),
                    _ => None,
                };
                self.string(s, was);
            }
        }
        // As in [`Weigh::raw`]: only a walk that passed nothing the place held before counted the whole text.
        if long && old.is_none() {
            self.remember_kept(at, before);
        }
    }

    /// A list of shared chunks: the pointer a clone of the list shares, the chunks, then each element with the element in the same place of `old`. A list, a chunk or an
    /// element that is the one `old` has in the same place, or that was counted, is passed.
    fn list<'a, T, F>(&mut self, list: &'a SharedVec<T>, old: Option<&'a SharedVec<T>>, mut each: F)
    where
        T: Addr,
        F: FnMut(&mut Weigh, &'a T, Option<&'a T>),
    {
        let Some(top) = list.top_arc() else { return };
        let old_top = old.and_then(SharedVec::top_arc);
        if !self.take(top, old_top) {
            return;
        }
        if self.way == Way::Grown
            && let Some(old_top) = old_top
        {
            // What the list held in the places the edit changed (the chunks that are not the ones the new list has there, and those past its end): an allocation of it that the edit
            // put somewhere else is not new.
            for (ci, old_chunk) in old_top.iter().enumerate() {
                if top.get(ci).is_some_and(|c| Arc::ptr_eq(c, old_chunk)) {
                    continue;
                }
                for item in old_chunk.iter() {
                    self.looked();
                    self.moved.insert(item.addr(), self.part_key());
                }
            }
            if self.gauge.is_some() {
                for (ci, chunk) in top.iter().enumerate() {
                    if !old_top.get(ci).is_some_and(|c| Arc::ptr_eq(c, chunk)) {
                        self.arrived.extend(chunk.iter().map(Addr::addr));
                    }
                }
            }
        }
        for (ci, chunk) in top.iter().enumerate() {
            let old_chunk = old_top.and_then(|t| t.get(ci));
            if !self.take(chunk, old_chunk) {
                continue;
            }
            for (si, item) in chunk.iter().enumerate() {
                if self.over() {
                    return;
                }
                // A gauge's growth compares an object with the one in its place only when that one is gone: one that is still in the drawing, elsewhere, is said where it is, and the
                // object here is said besides it.
                let was = old_chunk.and_then(|c| c.get(si)).filter(|o| !self.still_said(o.addr()));
                each(self, item, was);
            }
        }
    }

    /// What a gauge counts of a sheet or a section the walk of an edit has met before: the file says it again by its name.
    fn said_by_name<T: ?Sized>(&mut self, a: &Arc<T>, old: Option<&Arc<T>>) {
        if self.again(a, old)
            && let Some(g) = &mut self.gauge
        {
            g.element(2);
        }
    }

    /// Whether the object at `at` of the drawing before is in the new one as well (a gauge's growth only).
    fn still_said(&self, at: usize) -> bool {
        self.gauge.is_some() && self.moved.contains_key(&at) && self.arrived.contains(&at)
    }

    /// Whether the part in hand has said the sheet or section at `at` already (a gauge's walk of a drawing whole): it is said again by its name.
    fn part_has_said(&mut self, at: usize) -> bool {
        if self.way != Way::Saved {
            return false;
        }
        let Some(g) = &mut self.gauge else { return false };
        if g.part_seen.insert(at) {
            return false;
        }
        g.element(2);
        true
    }

    fn style_body(&mut self, style: &Style, was: Option<&Style>) {
        self.add(self.price.style);
        if let Some(g) = &mut self.gauge {
            g.element(4);
            for said in [&style.name, &style.name_u].into_iter().flatten() {
                g.unpriced(said);
            }
        }
        self.sheet(&style.sheet, was.map(|s| &s.sheet));
        self.raw(&style.raw, was.map(|s| &s.raw));
        self.passthrough(&style.passthrough, was.map(|s| &s.passthrough));
    }

    /// A page but for its shapes.
    pub(super) fn page_head(&mut self, page: &Page, was: Option<&Page>) {
        self.add(self.price.page);
        if let Some(g) = &mut self.gauge {
            g.element(10);
            g.unpriced(&page.name);
            if let Some(name) = &page.name_u {
                g.unpriced(name);
            }
        }
        self.child_of_the_root(|w| w.sheet(&page.sheet, was.map(|p| &p.sheet)));
        self.raw(&page.raw, was.map(|p| &p.raw));
        self.child_of_the_root(|w| w.passthrough(&page.passthrough, was.map(|p| &p.passthrough)));
        self.child_of_the_root(|w| w.page_slot(&page.ext, was.map(|p| &p.ext)));
        self.connects(&page.connects, was.map(|p| &p.connects));
    }

    /// A master but for its shapes.
    pub(super) fn master_head(&mut self, master: &Master, was: Option<&Master>) {
        self.add(self.price.master);
        if let Some(g) = &mut self.gauge {
            g.element(10);
            for said in [&master.name, &master.name_u, &master.unique_id, &master.icon].into_iter().flatten() {
                g.unpriced(said);
            }
        }
        self.child_of_the_root(|w| w.sheet(&master.sheet, was.map(|m| &m.sheet)));
        self.raw(&master.raw, was.map(|m| &m.raw));
        self.child_of_the_root(|w| w.passthrough(&master.passthrough, was.map(|m| &m.passthrough)));
        self.child_of_the_root(|w| w.kept_slot(&master.ext, was.map(|m| &m.ext)));
        self.connects(&master.connects, was.map(|m| &m.connects));
    }

    /// Runs `f`, which walks a child of the root of a page or master part that is no shape (its sheet, what it keeps, a connect): a gauge holds the items of the largest such child.
    fn child_of_the_root(&mut self, f: impl FnOnce(&mut Weigh)) {
        let before = self.gauge.as_ref().map_or(0, |g| g.items);
        f(self);
        if let Some(g) = &mut self.gauge {
            g.head_child = g.head_child.max(g.items.saturating_sub(before));
        }
    }

    /// A shape but for its members.
    pub(super) fn shape_body(&mut self, shape: &Shape, was: Option<&Shape>) {
        self.add(self.price.shape);
        self.shape_said(shape, was);
        self.sheet(&shape.sheet, was.map(|s| &s.sheet));
        if let Some(text) = &shape.text {
            self.text(text, was.and_then(|s| s.text.as_ref()));
        }
        self.raw(&shape.raw, was.map(|s| &s.raw));
        self.passthrough(&shape.passthrough, was.map(|s| &s.passthrough));
    }

    /// What a gauge counts of a shape that the counts of memory have no price for: its names, what its slot holds, and the picture or object it shows.
    fn shape_said(&mut self, shape: &Shape, was: Option<&Shape>) {
        self.shape_names(shape, was);
        self.shape_slot(&shape.ext, was.map(|s| &s.ext));
        // What a foreign object keeps without a field, by the walks of the attributes and the kept nodes: a gauge's walk only, since a count of memory does not weigh it.
        if self.gauge.is_some()
            && let Some(foreign) = &shape.foreign
        {
            let had = was.and_then(|s| s.foreign.as_ref());
            self.raw(&foreign.attrs, had.map(|f| &f.attrs));
            self.passthrough(&foreign.passthrough, had.map(|f| &f.passthrough));
            self.kept_slot(&foreign.ext, had.map(|f| &f.ext));
        }
    }

    fn shape_names(&mut self, shape: &Shape, was: Option<&Shape>) {
        let Some(g) = &mut self.gauge else { return };
        g.element(12);
        for said in [&shape.name, &shape.name_u, &shape.data1, &shape.data2, &shape.data3].into_iter().flatten() {
            g.unpriced(said);
        }
        let Some(foreign) = &shape.foreign else { return };
        g.element(6);
        for said in [&foreign.rel_id, &foreign.text].into_iter().flatten() {
            g.unpriced(said);
        }
        if let Some(media) = &foreign.picture {
            let had = was.and_then(|s| s.foreign.as_ref()).and_then(|f| f.picture.as_ref());
            if !had.is_some_and(|o| Arc::ptr_eq(&o.bytes, &media.bytes)) {
                g.unpriced(&media.part);
                g.unpriced(&media.content_type);
                g.blob(&media.bytes);
            }
        }
    }

    /// The sheet of the document and its styles: what the document part says of the model besides its lists.
    pub(super) fn document_head(&mut self, doc: &Document) {
        self.sheet(&doc.sheet, None);
        for style in doc.styles.iter() {
            self.style_body(style, None);
        }
    }

    /// One document, against the one `old` it was made from, if any.
    pub(super) fn document<'a>(&mut self, doc: &'a Document, old: Option<&'a Document>) {
        // The document's own part, which says its sheet and its styles; each page and master that is walked is a part of its own (the file says what two of them hold in each).
        self.part = 0;
        self.sheet(&doc.sheet, old.map(|o| &o.sheet));
        self.list(&doc.styles, old.map(|o| &o.styles), |w, style, was| {
            if w.take(style, was) {
                w.style_body(style, was.map(|s| &**s));
            }
        });
        // The shapes of every page and master, and of every group in them: a stack of lists, so that nothing recurses on the depth of a drawing.
        let mut stack: Vec<(&'a ShapeList, Option<&'a ShapeList>, u32)> = Vec::new();
        let mut parts = 0u32;
        self.list(&doc.pages, old.map(|o| &o.pages), |w, page, was| {
            if w.take(page, was) {
                parts = parts.saturating_add(1);
                w.part = parts;
                w.page_head(page, was.map(|p| &**p));
                w.part = 0;
                stack.push((&page.shapes, was.map(|p| &p.shapes), parts));
            }
        });
        self.list(&doc.masters, old.map(|o| &o.masters), |w, master, was| {
            if w.take(master, was) {
                parts = parts.saturating_add(1);
                w.part = parts;
                w.master_head(master, was.map(|m| &**m));
                w.part = 0;
                stack.push((&master.shapes, was.map(|m| &m.shapes), parts));
            }
        });
        while let Some((shapes, was, part)) = stack.pop() {
            if self.over() {
                return;
            }
            self.part = part;
            self.list(shapes, was, |w, shape: &'a Arc<Shape>, was: Option<&'a Arc<Shape>>| {
                if !w.take(shape, was) {
                    return;
                }
                let shared = Arc::strong_count(shape) > 1;
                w.doubting(shared, |w| w.shape_body(shape, was.map(|s| &**s)));
                if !shape.children.is_empty() {
                    stack.push((&shape.children, was.map(|s| &s.children), part));
                }
            });
        }
    }
}

impl<X: ?Sized> Addr for Arc<X> {
    fn addr(&self) -> usize {
        Arc::as_ptr(self).cast::<u8>().addr()
    }
}

/// How many allocations the calling thread's walks have looked at, of every kind ([`held_bytes_of`], [`grown`] and [`Released::release`]): the tests hold the work of an edit to a count of
/// this (what it changed, and not the drawing), as they hold it to [`whole_walks`] for the count made whole. A release that walks a model that shares nothing with the edit moves it by
/// the model.
#[must_use]
pub fn allocations_walked() -> u64 {
    TOUCHED.with(Counter::get)
}

/// How many times the calling thread has counted documents **whole** ([`held_bytes_of`]): the tests hold the work an edit does to a count of this, which a time does not
/// tell from the load of the machine. An edit that keeps the count it had ([`grown`], [`Released`]) walks what it changed and does not move this.
#[must_use]
pub fn whole_walks() -> u64 {
    WALKS.with(Counter::get)
}

fn len(s: &str) -> u64 {
    u64::try_from(s.len()).unwrap_or(u64::MAX)
}

/// What the tree of a formula that parsed holds beyond its text, as an open of a `.diacraft` file is charged for it: [`FORMULA_NODE_BYTES`] a node and the strings the tree copies
/// ([`tree_text_bytes`]). None for a formula that did not parse.
fn formula_tree_bytes(formula: &diacraft_formula::Formula) -> u64 {
    let nodes = u64::try_from(formula.node_count()).unwrap_or(u64::MAX);
    nodes.saturating_mul(FORMULA_NODE_BYTES).saturating_add(u64::try_from(tree_text_bytes(formula)).unwrap_or(u64::MAX))
}

/// The bytes the `docs` hold **between them**, each allocation once, and **stopped at the first count past `most`** (the count is then more than `most` and not the whole). The same
/// document given twice is counted once. This walks all of what is not shared with an earlier one: it is the count a ledger starts from and is made again from, and it is counted
/// in [`whole_walks`].
pub fn held_bytes_of<'a>(docs: impl IntoIterator<Item = &'a Document>, most: u64) -> u64 {
    WALKS.with(|c| c.set(c.get().saturating_add(1)));
    let mut w = Weigh::new(Way::Held, most);
    let mut done: HashSet<usize> = HashSet::new();
    for doc in docs {
        if !done.insert(std::ptr::from_ref(doc).addr()) {
            continue;
        }
        w.document(doc, None);
        if w.over() {
            break;
        }
    }
    w.total
}

/// The floor of what an open is charged for the file of `doc` ([`super::held_bytes`]): the count of [`held_bytes_of`] for the one document, with **each class of equal
/// sheets and sections counted once** and **the empty sheets, which no file writes, not at all**. Units are told apart by key and not compared: equal units have equal keys, so that no unit the file says once is counted twice, and
/// units that only look alike to the key are counted once too, which makes the floor less and never more.
pub(super) fn floor_of(doc: &Document) -> u64 {
    let mut w = Weigh::new(Way::Held, u64::MAX);
    w.said = Some(HashSet::new());
    w.document(doc, None);
    w.total
}

/// What the edit that made `next` of `before` **added** to the model, at the least and as a figure that never counts a free ([`Added`]), stopped at the first count past
/// `most`. A walk of what the edit copied and not of the drawing (see the `weigh` module).
pub fn grown(before: &Document, next: &Document, most: u64) -> Added {
    let mut w = Weigh::new(Way::Grown, most);
    w.document(next, Some(before));
    Added { bytes: w.total, chars: w.chars, doubtful: w.doubtful, doubt_bytes: w.doubt_bytes }
}
