//! Reading sheets: the `Cell`, `Section`, `Row` and `Trigger` elements that every `PageSheet`, `Shape`, `StyleSheet` and `DocumentSheet` holds
//! And a cell from the attributes alone.
//!
//! A cell is read as the file gave it: `F`, `V`, `U` and `E` as strings (`FormulaSlot::read` parses `F` against the document's budget and keeps
//! its text whether or not it parses), any other attribute in `raw`, and the text and children inside it in `extra`. **Keys.** A section is
//! `Section N`, and only `Geometry` has an `IX`, an absent one being the number of `Geometry` sections before it; a row is keyed by
//! `N` or by `IX` as its section is (`doc::keying`), an absent `IX` being the number of rows before it; nothing is renumbered.
//! **Hostile sheets.** A cell with no `N`, and a second cell of one name in one place, are kept as unknown elements and warned of; a repeated
//! row or section key keeps both, in file order; a name or a count past the model's caps is refused before the item is stored. One
//! [`SheetReader`] reads a whole document, so its budgets (cells, items, formula nodes) and the report's tallies are summed over every sheet.

mod cx;
mod row;
mod section;
mod shared;
mod sheet_tally;
mod units;

pub use cx::Cx;
pub use sheet_tally::SheetTally;

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_container::xml::{El, Node};
use diacraft_doc::{
    Cell, CellExtra, CellName, Cells, FormulaSlot, INHERIT_MARKER, Keying, MAX_CELLS_PER_CONTAINER, MAX_NAME_BYTES, MAX_SECTIONS_PER_SHEET,
    NO_FORMULA_MARKER, Passthrough, RawAttrs, RawNode, Row, Section, Sheet, TEXT_VALUE_CELL, Value,
};

use crate::limits::{Caps, LimitError, LimitKind};
use crate::model::byvalue;
use crate::model::cost::push_bytes;
use crate::sheet::diag::Diagnostics;
use crate::sheet::ns::{Scope, Vocabulary};
use crate::sheet::orders::Orders;
use crate::sheet::passthrough::{element_cost, is_blank, keep, raw_element, raw_node, read_u32};
use crate::sheet::price::{self, FORMULA_BYTES, FORMULA_NODE_BYTES, POINTER_BYTES};
pub(crate) use shared::Shared;
use units::Units;

/// Most distinct strings the interner keeps. A file has a few dozen units and error words; a hostile one could have a million different `U`.
const INTERNED_MOST: usize = 4096;

/// The longest word, in bytes, that the table of repeated words takes: a unit, an error value, a type is a few bytes, and a long string is not one that repeats.
const INTERNED_LONGEST: usize = 32;

/// What an entry of the table of a sharing reader costs the model: the key, the list of units under it and the pointer to the unit.
pub const SHARING_ENTRY_BYTES: u64 = 96;

/// What a sheet element's child turned out to be.
pub enum Took {
    /// A cell or a section, now in the sheet: it counts among the element's typed children.
    Typed,
    /// Kept as an unknown element, so it does not count: a `Trigger`, or a cell or section that could not be put in the sheet.
    Kept,
    /// Not a child of a sheet: the caller's own element.
    No,
}

/// What reading the sheets of a document came to, for a report: the budgets spent and the largest figures met.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SheetStats {
    /// Cells read (a cell kept as an unknown element is counted, one that was refused is not).
    pub cells: usize,
    /// XML items taken from the document's budget.
    pub items: usize,
    /// Nodes of the formulas parsed.
    pub formula_nodes: usize,
    /// Cells that hold a formula of their own.
    pub formula_cells: usize,
    /// The most cells found directly under one sheet, section or row.
    pub max_cells_in_one_place: usize,
    /// The most sections found in one sheet.
    pub max_sections_in_a_sheet: usize,
    /// The most rows found in one section.
    pub max_rows_in_a_section: usize,
    /// Bytes of memory charged to the byte budget and still held (`SheetReader::with_bytes`; counted when there is no budget too).
    pub bytes: u64,
    /// The most bytes the byte budget was charged at any moment: what a sample-file run compares with the budget.
    pub bytes_peak: u64,
}

/// The work ahead of a read that has bytes of the budget set aside for the memory it holds ([`SheetReader::set_aside`]).
pub trait LookaheadHook: Send + Sync {
    /// **Ends the work and lets go of everything it holds**, and returns when that is done: the threads have finished what they were doing, and every tree they made and the read has not taken
    /// is dropped. Called before the bytes set aside go back to the budget, so that the budget is never paid out for memory that is still held.
    fn drain(&self);

    /// What is set aside changed to `set_aside` bytes: for a test that holds the memory the work holds to it.
    fn changed(&self, _set_aside: u64) {}
}

/// The budgets of one document's reading, and the tallies beside them. One value is made for a document and every sheet of it is read through
/// it. See the module documentation.
pub struct SheetReader {
    caps: Caps,
    /// Formula nodes the document may still parse.
    formula_budget: usize,
    formula_nodes_used: usize,
    cells_left: usize,
    cells_read: usize,
    items_left: usize,
    /// The bytes of memory the document may still hold (`u64::MAX` when no byte budget was asked for), what is charged now, and the most that was.
    bytes_left: u64,
    bytes_spent: u64,
    bytes_peak: u64,
    /// The bytes of the budget set aside for work done ahead of the read ([`SheetReader::set_aside`]): not in `bytes_left`, and not charged, so that no figure of the report moves.
    lookahead: u64,
    /// A charge took what was set aside back, since [`SheetReader::lookahead_taken_back`] was last asked.
    lookahead_taken: bool,
    /// The work ahead of the read that what is set aside stands for, which is told to finish and let go of its memory before the set-aside goes back to the budget.
    hook: Option<Arc<dyn LookaheadHook>>,
    formula_cells: usize,
    max_cells_in_one_place: usize,
    max_sections_in_a_sheet: usize,
    max_rows_in_a_section: usize,
    /// The section of a sheet being read, for a refusal to say where it was.
    current_section: &'static str,
    /// Small strings that repeat in every file (`U`, `E`), kept once each: at most [`INTERNED_MOST`] of them.
    interned: HashMap<String, Arc<str>>,
    /// The orders the places read so far held their cells in, each shared by the places that hold it.
    orders: Orders,
    /// The names of the cells of the row being read, in the order of the file, and of the section's own cells being read: kept to be made again.
    row_order: Vec<CellName>,
    section_order: Vec<CellName>,
    /// The sections and sheets read so far, when the reader shares what is equal ([`SheetReader::with_sharing`]).
    pub(crate) shared: Option<Shared>,
}

/// A sheet a sharing reader has met, and where in [`Shared`]'s `pointers` the sections it holds are, each by the address of its allocation.
struct SharedSheet {
    sheet: Arc<Sheet>,
    start: usize,
    len: usize,
}

impl SheetReader {
    /// A reader with the whole of the budgets in `caps` left.
    #[must_use]
    pub fn new(caps: Caps) -> SheetReader {
        SheetReader {
            caps,
            formula_budget: caps.formula_nodes,
            formula_nodes_used: 0,
            cells_left: caps.cells,
            cells_read: 0,
            items_left: caps.items,
            bytes_left: u64::MAX,
            bytes_spent: 0,
            bytes_peak: 0,
            lookahead: 0,
            lookahead_taken: false,
            hook: None,
            formula_cells: 0,
            max_cells_in_one_place: 0,
            max_sections_in_a_sheet: 0,
            max_rows_in_a_section: 0,
            current_section: "",
            interned: HashMap::new(),
            orders: Orders::default(),
            row_order: Vec::new(),
            section_order: Vec::new(),
            shared: None,
        }
    }

    /// This reader, **sharing what is equal**: a section that is equal (by `==`, never by a hash alone) to one it has read is that one's allocation, and a sheet that is equal to one it has
    /// read ([`SheetReader::share_sheet`]) is too. What the copies were charged is given back, so that what the reader has charged is what the model holds. A drawing of a hundred thousand
    /// shapes that hold one path holds one path. A reader that does not ask builds every unit. The table of what was met costs bytes of its own, taken from the budget only while it has
    /// them: a file that fits is read.
    #[must_use]
    pub fn with_sharing(mut self) -> SheetReader {
        self.shared = Some(Shared::default());
        self
    }

    /// This reader, with `bytes` of memory the document may hold, charged by the real size of what is built ([`crate::price`]) before it is built. Without it
    /// the byte budget is none: the prices are still summed, for the report.
    #[must_use]
    pub fn with_bytes(mut self, bytes: u64) -> SheetReader {
        self.bytes_left = bytes;
        self
    }

    /// Takes the price `n` of something the model holds from the byte budget, with the margin the prices are given ([`price::MODEL_MARGIN_EIGHTHS`] eighths of
    /// them over): called before what it pays for is allocated. Nothing is taken when the budget cannot pay for all of it.
    pub fn take_bytes(&mut self, n: u64) -> Result<(), LimitError> {
        self.take_exact(price::with_margin(n))
    }

    /// Takes `n` bytes from the byte budget as they are: for what is counted from the thing itself (the tree of a part, a picture's bytes) and needs no margin.
    pub fn take_exact(&mut self, n: u64) -> Result<(), LimitError> {
        match self.bytes_left.checked_sub(n) {
            Some(left) => {
                // A reader with no byte budget has all of `u64::MAX`, and keeps it: what it is charged is counted, and nothing is ever refused.
                if self.bytes_left != u64::MAX {
                    self.bytes_left = left;
                }
                self.bytes_spent = self.bytes_spent.saturating_add(n);
                self.bytes_peak = self.bytes_peak.max(self.bytes_spent);
                Ok(())
            }
            // What was set aside for work ahead of the read is the read's to take back: a charge that the budget would pay without it is paid, and the work ahead is told.
            None if self.lookahead > 0 => {
                self.settle_lookahead();
                self.take_exact(n)
            }
            // The cap, as a person is told it: what the budget was, and not what is left.
            None => Err(LimitError { kind: LimitKind::Bytes, max: self.bytes_left.saturating_add(self.bytes_spent) }),
        }
    }

    /// Gives back `n` bytes that [`SheetReader::take_bytes`] took for something that is gone (the tree of a part, once the part is read). More than was
    /// taken is not given.
    pub fn give_bytes(&mut self, n: u64) {
        let n = n.min(self.bytes_spent);
        self.bytes_spent -= n;
        if self.bytes_left != u64::MAX {
            self.bytes_left = self.bytes_left.saturating_add(n);
        }
    }

    /// Bytes the document may still hold beside what is set aside for work ahead of the read (`u64::MAX` when there is no byte budget): **what the budget can pay now**, with the memory of the work
    /// ahead counted as held. The figure a read that does no work ahead has is [`SheetReader::bytes_left_settled`].
    #[must_use]
    pub fn bytes_left(&self) -> u64 {
        self.bytes_left
    }

    /// Bytes the document may still hold **once the work ahead of the read is over and what is set aside is back**: the figure a read that does no work ahead has, for deciding what that read
    /// would decide. **It is not memory that is free while the work is not over**: a read that allocates by it asks [`SheetReader::settle_lookahead`] first.
    #[must_use]
    pub fn bytes_left_settled(&self) -> u64 {
        if self.bytes_left == u64::MAX { self.bytes_left } else { self.bytes_left.saturating_add(self.lookahead) }
    }

    /// Installs the work that what is set aside stands for ([`LookaheadHook`]).
    pub fn set_lookahead_hook(&mut self, hook: Arc<dyn LookaheadHook>) {
        self.hook = Some(hook);
    }

    /// Sets `n` bytes of the byte budget aside for the memory that work done ahead of the read holds while it is held (the trees of parts parsed on other threads before the read's
    /// turn for them). **They are not charged** (no count of the report moves), and the budget does not pay them out: **a charge that the rest of the budget cannot pay ends the work ahead and
    /// waits for it to let go of its memory** ([`SheetReader::settle_lookahead`]), and only then takes them back, so that work ahead never makes a refusal that a read that does none would
    /// not make (the refusal, when there is one, is the same charge's, with the same words) and the budget is never paid out for memory that is still held. `false`, and nothing set aside,
    /// when the budget has not `n` beyond what is set aside already; always `true` with no byte budget.
    pub fn set_aside(&mut self, n: u64) -> bool {
        if self.bytes_left == u64::MAX {
            return true;
        }
        match self.bytes_left.checked_sub(n) {
            Some(left) => {
                self.bytes_left = left;
                self.lookahead = self.lookahead.saturating_add(n);
                self.changed();
                true
            }
            None => false,
        }
    }

    /// Gives `n` of the bytes set aside back to the budget (the work ahead was taken, or let go of): never more than is set aside. **The caller says so only for memory that is gone, or that it has
    /// charged in its place.**
    pub fn set_aside_back(&mut self, n: u64) {
        let n = n.min(self.lookahead);
        self.lookahead -= n;
        self.bytes_left = self.bytes_left.saturating_add(n);
        self.changed();
    }

    /// [`SheetReader::give_bytes`] for memory that is not free yet: the figures of the report are what they are when it is, and the bytes **are set aside until the caller gives them back**
    /// ([`SheetReader::set_aside_back`]) when the memory has been let go of (a tree that another thread is dropping).
    pub fn give_bytes_later(&mut self, n: u64) {
        let n = n.min(self.bytes_spent);
        self.bytes_spent -= n;
        if self.bytes_left != u64::MAX {
            self.lookahead = self.lookahead.saturating_add(n);
            self.changed();
        }
    }

    /// The bytes set aside now.
    #[must_use]
    pub fn lookahead(&self) -> u64 {
        self.lookahead
    }

    /// **Ends the work ahead of the read and takes what is set aside back**: the work lets go of everything it holds first ([`LookaheadHook::drain`]), so the budget gets the bytes back only when
    /// the memory they stand for is gone. A charge that the rest of the budget cannot pay does this; so does a read that is to allocate by what the budget has left and has the work ahead holding some of it.
    pub fn settle_lookahead(&mut self) {
        if self.lookahead == 0 {
            return;
        }
        if let Some(hook) = &self.hook {
            hook.drain();
        }
        self.bytes_left = self.bytes_left.saturating_add(self.lookahead);
        self.lookahead = 0;
        self.lookahead_taken = true;
        self.changed();
    }

    fn changed(&self) {
        if let Some(hook) = &self.hook {
            hook.changed(self.lookahead);
        }
    }

    /// Whether a charge or a call to [`SheetReader::settle_lookahead`] took what was set aside back since this was last asked: the work ahead is over.
    pub fn lookahead_taken_back(&mut self) -> bool {
        std::mem::take(&mut self.lookahead_taken)
    }

    // --------------------------------------------------------------------------------------------------------------- budgets

    /// Takes one cell from the document's total. Called before the cell is stored.
    pub fn take_cell(&mut self) -> Result<(), LimitError> {
        if self.cells_left == 0 {
            return Err(LimitError { kind: LimitKind::Cells, max: self.caps.cells as u64 });
        }
        self.cells_left -= 1;
        self.cells_read += 1;
        Ok(())
    }

    /// Takes `n` items from the document's total: called before what they pay for is stored. A file past the total is refused whole.
    pub fn take_items(&mut self, n: usize) -> Result<(), LimitError> {
        match self.items_left.checked_sub(n) {
            Some(left) => {
                self.items_left = left;
                Ok(())
            }
            None => Err(LimitError { kind: LimitKind::Items, max: self.caps.items as u64 }),
        }
    }

    /// Charges the cell budget again for `n` cells already read once: a part that two rows name is read once and paid for by each of them.
    /// Nothing is taken when the budget cannot pay for all `n`.
    pub fn charge_cells_again(&mut self, n: usize) -> Result<(), LimitError> {
        self.cells_left = self.cells_left.checked_sub(n).ok_or(LimitError { kind: LimitKind::Cells, max: self.caps.cells as u64 })?;
        self.cells_read = self.cells_read.saturating_add(n);
        Ok(())
    }

    /// Cells the document may still hold.
    #[must_use]
    pub fn cells_left(&self) -> usize {
        self.cells_left
    }

    /// Items the document may still keep.
    #[must_use]
    pub fn items_left(&self) -> usize {
        self.items_left
    }

    /// What was spent and met so far.
    #[must_use]
    pub fn stats(&self) -> SheetStats {
        SheetStats {
            cells: self.cells_read,
            items: self.caps.items.saturating_sub(self.items_left),
            formula_nodes: self.formula_nodes_used,
            formula_cells: self.formula_cells,
            max_cells_in_one_place: self.max_cells_in_one_place,
            max_sections_in_a_sheet: self.max_sections_in_a_sheet,
            max_rows_in_a_section: self.max_rows_in_a_section,
            bytes: self.bytes_spent,
            bytes_peak: self.bytes_peak,
        }
    }

    /// The section of a sheet being read: one of the 17 predefined sections' names, `<other section>`, or empty for a cell directly under a
    /// sheet or no sheet at all. After a refusal, the section it was in.
    #[must_use]
    pub fn current_section(&self) -> &'static str {
        self.current_section
    }

    /// `text` as an `Arc<str>`, shared with every other equal short string read so far.
    fn intern(&mut self, text: &str) -> Arc<str> {
        if let Some(found) = self.interned.get(text) {
            return Arc::clone(found);
        }
        let made: Arc<str> = Arc::from(text);
        if self.has_room_for(text) {
            self.interned.insert(text.to_owned(), Arc::clone(&made));
        }
        made
    }

    /// Whether the table of repeated words takes `text` as a new entry: it is not full ([`INTERNED_MOST`]) and the word is short ([`INTERNED_LONGEST`] bytes at the most).
    /// The one place that says so, for the table and for the price of the table, which must agree on every word.
    fn has_room_for(&self, text: &str) -> bool {
        self.interned.len() < INTERNED_MOST && text.len() <= INTERNED_LONGEST
    }

    /// What `text` costs as a string that repeats in every file (`U`, `E`, `T`): nothing when it is held already, else its own and its entry in the table.
    fn intern_bytes(&self, text: &str) -> u64 {
        if self.interned.contains_key(text) {
            return 0;
        }
        let entry = if self.has_room_for(text) { price::INTERN_ENTRY_BYTES } else { 0 };
        price::arc_str(text.len()).saturating_add(entry)
    }

    // ------------------------------------------------------------------------------------------------------------ passthrough

    /// Keeps an element and everything in it, whole, as an unknown element of a passthrough, after `typed` typed children. Its items are
    /// taken from the total first.
    pub fn pass_element(&mut self, into: &mut Passthrough, typed: usize, el: &El) -> Result<(), LimitError> {
        self.take_items(element_cost(el))?;
        self.take_bytes(price::kept_element_bytes(into.len(), el))?;
        keep(into, typed, RawNode::Element(raw_element(el)));
        Ok(())
    }

    /// Keeps a node that is not an element (text, a comment, an instruction) as an unknown node, unless it is blank text between elements,
    /// which is layout and is not kept.
    pub fn pass_other(&mut self, into: &mut Passthrough, typed: usize, node: &Node) -> Result<(), LimitError> {
        if matches!(node, Node::Text(t) | Node::CData(t) if is_blank(t)) {
            return Ok(());
        }
        self.take_items(1)?;
        self.take_bytes(price::kept_other_bytes(into.len(), node))?;
        keep(into, typed, raw_node(node));
        Ok(())
    }

    // ----------------------------------------------------------------------------------------------------------------- sheets

    /// Reads a `PageSheet` or a `DocumentSheet`: an element that is only a sheet. Its attributes are the links, and every other one in `raw`
    /// (`UniqueID`, and a document sheet's `Name`, `NameU`, `IsCustomName`, `IsCustomNameU`); its unknown children are in the sheet's own
    /// passthrough.
    ///
    /// This is also how a sheet is read from elements under a namespace: `sc` is the scope inside `el`, entered with a [`Vocabulary`] that
    /// reads that namespace, and the children of `el` in it are the cells and sections of the sheet.
    pub fn read_sheet_only<V: Vocabulary, D: Diagnostics>(&mut self, cx: &mut Cx<'_, D>, el: &El, sc: &Scope<V>) -> Result<Sheet, LimitError> {
        self.take_items(1 + el.attrs.len())?;
        // Every attribute is priced as one kept: the links that are typed cost nothing, and a sheet has a few attributes.
        let mut bytes = 0u64;
        for (kept, (k, v)) in el.attrs.iter().enumerate() {
            bytes = bytes.saturating_add(price::raw_attr_bytes(kept, k.len(), v.len()));
        }
        self.take_bytes(bytes)?;
        let mut sheet = Sheet::default();
        for (k, v) in &el.attrs {
            if !style_link(&mut sheet, k, v) {
                sheet.raw.push(k, v);
            }
        }
        let mut typed = 0usize;
        let mut tally = SheetTally::default();
        for node in &el.children {
            match node {
                Node::El(child) => {
                    let csc = sc.enter(child);
                    if csc.is_ours(child) {
                        match self.sheet_child(cx, &mut sheet, &mut tally, child, &csc, typed)? {
                            Took::Typed => {
                                typed += 1;
                                continue;
                            }
                            Took::Kept => continue,
                            Took::No => {}
                        }
                    }
                    self.pass_element(&mut sheet.passthrough, typed, child)?;
                }
                other => self.pass_other(&mut sheet.passthrough, typed, other)?,
            }
        }
        self.note_sheet(&mut sheet, &tally)?;
        Ok(sheet)
    }

    /// The allocation a section just read is to be: the first equal one this reader has met, when it shares (`==` decides; a key only finds the candidates), and then what the
    /// section was charged is given back, but for its place in its sheet's list; or itself. `spent` is what the reader had charged before it began to read the section, and
    /// `before` the sections the sheet held before it.
    fn share_section(&mut self, section: Section, spent: u64, before: usize) -> Arc<Section> {
        let Some(shared) = self.shared.as_mut() else { return Arc::new(section) };
        let key = byvalue::section_key(&section) & shared.key_mask;
        let found = shared.sections.under(key).find(|s| ***s == section && s.same_cell_order(&section)).map(Arc::clone);
        if let Some(found) = found {
            let cost = self.bytes_spent.saturating_sub(spent);
            // Its place in its sheet's list stays charged: that list is the sheet's.
            let slot = price::with_margin(push_bytes(before, POINTER_BYTES));
            self.give_bytes(cost.saturating_sub(slot));
            return found;
        }
        let arc = Arc::new(section);
        self.enter_section(key, &arc);
        arc
    }

    /// Enters a section that was not met, in the table of the units, when the table has room and the budget has the bytes of its entry (the table never refuses a read).
    fn enter_section(&mut self, key: u64, section: &Arc<Section>) {
        let room = self.shared.as_ref().is_some_and(|s| s.sections.has_room(key));
        if room
            && self.take_bytes(SHARING_ENTRY_BYTES).is_ok()
            && let Some(shared) = self.shared.as_mut()
        {
            shared.sections.enter(key, Arc::clone(section));
        }
    }

    /// The allocation a finished sheet is to be: the first equal one this reader has met, when it shares, and then what the sheet's children were charged is given back (`tally`
    /// holds it: the cells it holds and the places of its sections); or the sheet itself, which is then the one the later equal sheets are. A sheet is equal to another when
    /// its links, cells, attributes, kept nodes and slot are, and each of its sections is the very allocation the other holds in the same place (sections that are shared are
    /// compared by pointer, and a section that was not shared with its twin makes the sheets two).
    pub fn share_sheet(&mut self, sheet: Sheet, tally: &SheetTally) -> Arc<Sheet> {
        let Some(shared) = self.shared.as_mut() else { return Arc::new(sheet) };
        shared.scratch.clear();
        shared.scratch.extend(sheet.sections.iter().map(|s| Arc::as_ptr(s).addr()));
        let key = byvalue::sheet_key(&sheet, &shared.scratch) & shared.key_mask;
        let found = shared
            .sheets
            .under(key)
            .find(|other| {
                let theirs = other.start.checked_add(other.len).and_then(|end| shared.pointers.get(other.start..end)).unwrap_or(&[]);
                byvalue::equal_sheets(&other.sheet, theirs, &sheet, &shared.scratch)
            })
            .map(|other| Arc::clone(&other.sheet));
        if let Some(found) = found {
            self.give_bytes(tally.bytes);
            return found;
        }
        let arc = Arc::new(sheet);
        let room = shared.sheets.has_room(key);
        if room
            && self.take_bytes(SHARING_ENTRY_BYTES).is_ok()
            && let Some(shared) = self.shared.as_mut()
        {
            let (start, len) = (shared.pointers.len(), shared.scratch.len());
            shared.pointers.extend_from_slice(&shared.scratch);
            shared.sheets.enter(key, SharedSheet { sheet: Arc::clone(&arc), start, len });
        }
        arc
    }

    /// Finishes a sheet whose children were read through [`SheetReader::sheet_child`] with `tally`: gives it the order its cells were in, and takes its sizes for the report. **Every
    /// sheet read is finished here, before it is shared** ([`SheetReader::share_sheet`]); one that is not is written in the order of a sheet DiaCraft made.
    pub fn note_sheet(&mut self, sheet: &mut Sheet, tally: &SheetTally) -> Result<(), LimitError> {
        self.seal_order(&mut sheet.cells, &tally.order)?;
        self.max_cells_in_one_place = self.max_cells_in_one_place.max(sheet.cells.len());
        self.max_sections_in_a_sheet = self.max_sections_in_a_sheet.max(sheet.sections.len());
        Ok(())
    }

    /// Gives `cells` the order `order` they were read in: the list of the table that holds it, or a new one, charged to the budget and kept for the places after. A place with no cell
    /// has no order.
    fn seal_order(&mut self, cells: &mut Cells, order: &[CellName]) -> Result<(), LimitError> {
        if order.is_empty() {
            return Ok(());
        }
        if let Some(shared) = self.orders.find(order) {
            cells.set_read_order(Some(shared));
            return Ok(());
        }
        // The list and, while the table has room, its entry, in one charge: the budget is the same threshold whether or not the table is full.
        let entry = if self.orders.has_room() { price::ORDER_ENTRY_BYTES } else { 0 };
        self.take_bytes(price::order_list_bytes(order.len()).saturating_add(entry))?;
        let list = Arc::new(order.to_vec());
        self.orders.keep(&list);
        cells.set_read_order(Some(list));
        Ok(())
    }

    /// Reads a child of a sheet element if it is a `Cell`, a `Section` or a `Trigger`, putting it in `sheet`. `typed` is the number of
    /// typed children of the element so far, for where a kept node goes. The caller has checked that `el` is in a namespace it reads.
    pub fn sheet_child<V: Vocabulary, D: Diagnostics>(
        &mut self,
        cx: &mut Cx<'_, D>,
        sheet: &mut Sheet,
        tally: &mut SheetTally,
        el: &El,
        sc: &Scope<V>,
        typed: usize,
    ) -> Result<Took, LimitError> {
        let spent = self.bytes_spent;
        let took = self.sheet_child_inner(cx, sheet, tally, el, sc, typed)?;
        // What the child left charged, net of what was given back for a section that was shared: the sheet's own, which a copy of the sheet gives back.
        tally.bytes = tally.bytes.saturating_add(self.bytes_spent.saturating_sub(spent));
        Ok(took)
    }

    fn sheet_child_inner<V: Vocabulary, D: Diagnostics>(
        &mut self,
        cx: &mut Cx<'_, D>,
        sheet: &mut Sheet,
        tally: &mut SheetTally,
        el: &El,
        sc: &Scope<V>,
        typed: usize,
    ) -> Result<Took, LimitError> {
        match el.local() {
            "Cell" => {
                let (cells, passthrough) = (&mut sheet.cells, &mut sheet.passthrough);
                Ok(if self.put_cell(cx, cells, &mut tally.order, passthrough, typed, el)? { Took::Typed } else { Took::Kept })
            }
            "Trigger" => {
                self.pass_element(&mut sheet.passthrough, typed, el)?;
                Ok(Took::Kept)
            }
            "Section" => {
                if sheet.sections.len() >= MAX_SECTIONS_PER_SHEET {
                    return Err(LimitError { kind: LimitKind::SectionsInASheet, max: MAX_SECTIONS_PER_SHEET as u64 });
                }
                let (spent, before) = (self.bytes_spent, sheet.sections.len());
                match self.read_section(cx, el, sc, tally, before)? {
                    Some(section) => {
                        tally.note(&section);
                        let section = self.share_section(section, spent, before);
                        sheet.sections.push(section);
                        Ok(Took::Typed)
                    }
                    None => {
                        self.pass_element(&mut sheet.passthrough, typed, el)?;
                        Ok(Took::Kept)
                    }
                }
            }
            _ => Ok(Took::No),
        }
    }

    // ------------------------------------------------------------------------------------------------------------------ cells

    /// The name a cell called `name` is stored under in `cells`, or `None` when it may not be stored. A cell that cannot be (no name, or a
    /// name already taken) is warned of and charged to the cell budget, and it is `Ok(None)`: the caller keeps what it was read from. A name
    /// over the model's cap, and a place with no room left, are the error. `Ok(Some)` charges nothing yet.
    fn vet_cell<D: Diagnostics>(&mut self, cx: &mut Cx<'_, D>, cells: &Cells, name: Option<&str>) -> Result<Option<CellName>, LimitError> {
        let part = cx.part;
        let Some(name) = name.filter(|n| !n.is_empty()) else {
            cx.notes.warn("cell_without_name", || format!("a cell in {} has no name and is kept as it is", part.escape_debug()));
            self.take_cell()?;
            return Ok(None);
        };
        if name.len() > MAX_NAME_BYTES {
            return Err(LimitError { kind: LimitKind::NameBytes, max: MAX_NAME_BYTES as u64 });
        }
        let key = CellName::new(name);
        if cells.contains_key(&key) {
            cx.notes.warn("duplicate_cell", || format!("a cell is named twice in one place in {}; the first is the one read", part.escape_debug()));
            self.take_cell()?;
            return Ok(None);
        }
        if cells.len() >= MAX_CELLS_PER_CONTAINER {
            return Err(LimitError { kind: LimitKind::CellsInOnePlace, max: MAX_CELLS_PER_CONTAINER as u64 });
        }
        Ok(Some(key))
    }

    /// Puts a `Cell` element in `cells` and its name after those in `order`, or keeps it whole in `passthrough` when it cannot go there: no name, or a name already taken. Whether
    /// it went in `cells`.
    fn put_cell<D: Diagnostics>(
        &mut self,
        cx: &mut Cx<'_, D>,
        cells: &mut Cells,
        order: &mut Vec<CellName>,
        passthrough: &mut Passthrough,
        typed: usize,
        el: &El,
    ) -> Result<bool, LimitError> {
        let Some(key) = self.vet_cell(cx, cells, el.attr("N"))? else {
            self.pass_element(passthrough, typed, el)?;
            return Ok(false);
        };
        self.take_cell()?;
        self.take_items(1 + el.attrs.len())?;
        self.take_bytes(self.cell_bytes(&key, cells.len(), el.attrs.iter().map(|(k, v)| (k.as_str(), v.as_str()))))?;
        let cell = self.read_cell(cx, el)?;
        order.push(key.clone());
        cells.insert(key, cell);
        Ok(true)
    }

    /// Puts the cell `name`, given as attributes and with no content, in `cells`: the form a cell takes where it is no element of its own.
    /// `attrs` are the attributes of the cell as an element would have them but for `N` (`F`, `V`, `U`, `E` and any other, which is kept in
    /// `raw`); a pair named `N` is ignored, as in the element.
    ///
    /// A cell that is stored costs what the element would: one cell, and one item for the element, one for its name and one for each attribute
    /// but `N` (a pair named `N` is ignored and costs nothing). A cell with no name, or a name `cells` has, is warned of and **not** stored
    /// (`Ok(false)`: the first of a name is the one read), and costs the one cell and no item, since nothing of it is kept (an element is
    /// kept whole, and costs its nodes, which a set of pairs is not). A name past `MAX_NAME_BYTES`, or more cells in `cells` than the model allows
    /// in one place, is the error.
    pub fn put_cell_attrs<D: Diagnostics>(
        &mut self,
        cx: &mut Cx<'_, D>,
        cells: &mut Cells,
        name: &str,
        attrs: &[(&str, &str)],
    ) -> Result<bool, LimitError> {
        let Some(key) = self.vet_cell(cx, cells, Some(name))? else {
            return Ok(false);
        };
        self.take_cell()?;
        let wanted = attrs.iter().filter(|(k, _)| *k != "N").count();
        self.take_items(2usize.saturating_add(wanted))?;
        self.take_bytes(self.cell_bytes(&key, cells.len(), attrs.iter().copied()))?;
        let cell = self.cell_from_attrs(cx.notes, attrs.iter().copied())?;
        cells.insert_read(key, cell);
        Ok(true)
    }

    /// A `Cell` element: its attributes, and what is inside it.
    fn read_cell<D: Diagnostics>(&mut self, cx: &mut Cx<'_, D>, el: &El) -> Result<Cell, LimitError> {
        let mut cell = self.cell_from_attrs(cx.notes, el.attrs.iter().map(|(k, v)| (k.as_str(), v.as_str())))?;
        cell.extra = self.cell_extra(el)?;
        // A `Value` cell with no `V` whose element holds text has the text as its value. The text is the parser's, whose line ends are an XML processor's already (a literal
        // CR LF and a lone CR are one LF). The value is the very string the extra keeps, so the cell holds it once; the text stays beside the cell, for the writer to give back.
        if cell.value.is_none()
            && el.attr("N") == Some(TEXT_VALUE_CELL)
            && el.attr("V").is_none()
            && let Some(text) = cell.extra.as_ref().and_then(|extra| extra.text.as_ref()).filter(|text| !text.is_empty())
        {
            cell.value = Some(Value::from_shared(Arc::clone(text)));
        }
        Ok(cell)
    }

    /// The cell its attributes say: `V`, `U`, `E` and `F` are its value, unit, error and formula, `N` is ignored, any other goes to `raw`.
    fn cell_from_attrs<'a, D: Diagnostics>(&mut self, notes: &mut D, attrs: impl Iterator<Item = (&'a str, &'a str)>) -> Result<Cell, LimitError> {
        let mut cell = Cell::default();
        let mut raw = RawAttrs::new();
        let mut f = None;
        for (k, v) in attrs {
            match k {
                "N" => {}
                "F" => f = Some(v),
                "V" => cell.value = Some(Value::from_text(v)),
                "U" => cell.unit = Some(self.intern(v)),
                "E" => cell.error = Some(self.intern(v)),
                _ => raw.push(k, v),
            }
        }
        cell.raw = raw;
        if let Some(f) = f {
            // The nodes of the tree are charged to the byte budget once they are made, so the parser is given no more than the byte budget can pay for: a
            // formula it cannot afford is kept as text, as one past the node budget is.
            let node = price::formula_node_bytes();
            // The nodes are allocated by what the budget can pay. A formula has at most a node for each byte of its text, so the parse is held by neither the budget beside the memory of the work ahead
            // nor the one without it when that has the nodes for the text: otherwise the work ahead is over first, and the parse is held by what the budget has.
            let beside = usize::try_from(self.bytes_left / node).unwrap_or(usize::MAX);
            if self.lookahead > 0 && beside < self.formula_budget.min(f.len().saturating_add(1)) {
                self.settle_lookahead();
            }
            let affordable = usize::try_from(self.bytes_left / node).unwrap_or(usize::MAX);
            let before = self.formula_budget.min(affordable);
            let mut budget = before;
            cell.formula = FormulaSlot::read(f, &mut budget);
            let used = before.saturating_sub(budget);
            self.formula_budget = self.formula_budget.saturating_sub(used);
            self.formula_nodes_used = self.formula_nodes_used.saturating_add(used);
            self.take_bytes((used as u64).saturating_mul(FORMULA_NODE_BYTES))?;
            if let FormulaSlot::Local(formula) = &cell.formula {
                self.formula_cells += 1;
                if let Err(error) = &formula.ast {
                    notes.formula_error(error.kind.name());
                }
            }
        }
        Ok(cell)
    }

    /// What a cell costs the byte budget, besides the nodes of its formula (charged when it is parsed): its place in the nodes of its map, its name when the
    /// catalogue does not list it, and every string it keeps (`V`, the text of `F`, `U` and `E` where they are new, and the attributes that go to `raw`). **A cell in the
    /// first leaf of its map costs at least what the engine's count gives it** ([`price::cell_floor`]: its element and the characters it holds), where the strings it
    /// keeps are all that is charged for it besides its node, which a listed name and a value of a few bytes make less.
    fn cell_bytes<'a>(&self, key: &CellName, have: usize, attrs: impl Iterator<Item = (&'a str, &'a str)>) -> u64 {
        let node = price::cell_node_bytes(have);
        let mut own = 0u64;
        if key.is_allocated() {
            own = own.saturating_add(price::arc_str(key.as_str().len()));
        }
        // What the engine's count holds of the cell as characters: its name (listed or not), and the text of its value, unit, error and formula.
        let mut chars = key.as_str().len();
        let mut raw = 0usize;
        for (k, v) in attrs {
            let more = match k {
                "N" => 0,
                "F" if v == INHERIT_MARKER || v == NO_FORMULA_MARKER => 0,
                // The formula, its text, and the strings and names its tree holds, which are copies of parts of the text: no more than the text.
                "F" => {
                    chars = chars.saturating_add(v.len());
                    FORMULA_BYTES.saturating_add(price::arc_str(v.len())).saturating_add(price::heap(v.len()))
                }
                "V" => {
                    chars = chars.saturating_add(v.len());
                    price::arc_str(v.len())
                }
                // A word the reader holds already is the same string again, which the engine's count holds once.
                "U" | "E" => {
                    let word = self.intern_bytes(v);
                    if word > 0 {
                        chars = chars.saturating_add(v.len());
                    }
                    word
                }
                _ => {
                    raw += 1;
                    price::raw_attr_bytes(raw - 1, k.len(), v.len())
                }
            };
            own = own.saturating_add(more);
        }
        if have < price::CELLS_LEAF_SLOTS {
            own = own.max(price::cell_floor(chars));
        }
        node.saturating_add(own)
    }

    /// The text and the other nodes inside a cell. A cell that holds text and nothing else keeps it as `text`; a cell that holds anything
    /// else (an element such as `RefBy`, an instruction such as `<?NewValue V?>`, a comment) keeps all of its content in order in the
    /// passthrough, text included, so that the order of a mixed content is not lost.
    fn cell_extra(&mut self, el: &El) -> Result<Option<Arc<CellExtra>>, LimitError> {
        if el.children.is_empty() {
            return Ok(None);
        }
        let only_text = el.children.iter().all(|n| matches!(n, Node::Text(_) | Node::CData(_)));
        let mut extra = CellExtra::default();
        if only_text {
            self.take_items(1)?;
            let len =
                el.children.iter().map(|n| if let Node::Text(t) | Node::CData(t) = n { t.len() } else { 0 }).fold(0usize, usize::saturating_add);
            // The text is put together in a string, and made an `Arc<str>` of its own: both are held at the moment it is made.
            self.take_bytes(price::CELL_EXTRA_BYTES.saturating_add(price::arc_str(len)).saturating_add(price::heap(len)))?;
            let mut text = String::new();
            for node in &el.children {
                if let Node::Text(t) | Node::CData(t) = node {
                    text.push_str(t);
                }
            }
            extra.text = Some(Arc::from(text));
        } else {
            self.take_bytes(price::CELL_EXTRA_BYTES)?;
            for node in &el.children {
                self.take_items(match node {
                    Node::El(child) => element_cost(child),
                    _ => 1,
                })?;
                self.take_bytes(match node {
                    Node::El(child) => price::kept_element_bytes(extra.passthrough.len(), child),
                    other => price::kept_other_bytes(extra.passthrough.len(), other),
                })?;
                extra.passthrough.push(0, raw_node(node));
            }
        }
        Ok(Some(Arc::new(extra)))
    }

    // ------------------------------------------------------------------------------------------------------- sections and rows

    /// A `Section` element, or `None` when it has no name (then the caller keeps it as it is). `tally` is what the sheet's earlier sections left.
    fn read_section<V: Vocabulary, D: Diagnostics>(
        &mut self,
        cx: &mut Cx<'_, D>,
        el: &El,
        sc: &Scope<V>,
        tally: &SheetTally,
        sections_before: usize,
    ) -> Result<Option<Section>, LimitError> {
        let part = cx.part;
        let Some(name) = el.attr("N").filter(|n| !n.is_empty()) else {
            cx.notes.warn("section_without_name", || format!("a section in {} has no name and is kept as it is", part.escape_debug()));
            return Ok(None);
        };
        if name.len() > MAX_NAME_BYTES {
            return Err(LimitError { kind: LimitKind::NameBytes, max: MAX_NAME_BYTES as u64 });
        }
        self.current_section = section_word(name);
        self.take_items(1 + el.attrs.len())?;
        let is_geometry = name == "Geometry";
        let mut section = Section::new(name, None);
        self.section_attrs_into(el, name, &mut section, is_geometry, sections_before)?;
        section::number_geometry(cx, &mut section, is_geometry, tally);
        self.read_section_children(cx, &mut section, el, sc, name)?;
        Ok(Some(section))
    }

    /// A `Row` element. `before` is how many rows the section holds already.
    fn read_row<V: Vocabulary, D: Diagnostics>(
        &mut self,
        cx: &mut Cx<'_, D>,
        el: &El,
        sc: &Scope<V>,
        keying: Keying,
        before: usize,
    ) -> Result<Row, LimitError> {
        let part = cx.part;
        self.take_items(1 + el.attrs.len())?;
        let mut row = Row::default();
        self.row_attrs_into(el, &mut row)?;
        // A row of a section keyed by name that has no `N` (3,274 rows in 36 real files have only a `LocalName`) cannot be
        // found by name. It is read as it is, kept, and warned of; the `LocalName` is not made its name.
        if keying == Keying::Named && row.name.is_none() {
            cx.notes.warn("row_without_name", || {
                format!(
                    "a row of a section keyed by name in {} has no N{}; it is kept and cannot be found by name",
                    part.escape_debug(),
                    if row.local_name.is_some() { " (only a LocalName)" } else { "" }
                )
            });
        }
        if let Some(ix) = row::implicit_ix(keying, &row, el, before) {
            row.ix = Some(ix);
        }
        self.read_row_cells(cx, &mut row, el, sc)?;
        Ok(row)
    }
}

/// The three style links of a sheet element, and the attributes that go to `raw`. `LineStyle`, `FillStyle` and `TextStyle` are typed
/// when they are the text of their number; an empty link is no link (`None`) and is kept as the attribute it was, with any other text.
/// Whether `name` is one of the three, and was read as one.
pub fn style_link(sheet: &mut Sheet, name: &str, value: &str) -> bool {
    let (id, needs_raw) = read_u32(value);
    let slot = match name {
        "LineStyle" => &mut sheet.links.line,
        "FillStyle" => &mut sheet.links.fill,
        "TextStyle" => &mut sheet.links.text,
        _ => return false,
    };
    *slot = id;
    if needs_raw {
        sheet.raw.push(name, value);
    }
    true
}

/// A section's name when it is one of the 17 predefined, `<other section>` for any other: the name of a section a
/// file defines is content.
fn section_word(name: &str) -> &'static str {
    diacraft_doc::SECTION_NAMES.iter().find(|n| **n == name).copied().unwrap_or("<other section>")
}
