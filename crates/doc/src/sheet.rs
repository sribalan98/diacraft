//! Sheets: the cells, sections and rows that every page, master, shape and style holds, and how one cell is addressed.
//!
//! The shape of a sheet is the file's: cells directly under it (the single-row
//! properties such as `PinX`), and sections, each with cells of its own, and rows, each with cells. Geometry sections repeat
//! and are told apart by `IX`; every other section occurs once, by name. Rows are keyed by `N` or by `IX` as the section
//! says ([`keying`](crate::catalogue::keying)).
//!
//! **Structural sharing.** A section and a row are behind `Arc`, so writing one cell of one row copies that row, its section's
//! list of rows and the sheet's list of sections, and shares every other row and section with the older copy. A sheet is
//! itself behind an `Arc` in its shape, page, master or style (`shape.rs`), so the older document keeps the old sheet.

pub mod root_text;

pub(crate) mod cached_unit;
pub(crate) mod cell;
mod cell_addr;
mod links;
pub(crate) mod name;
pub(crate) mod order;
pub(crate) mod places;
pub(crate) mod raw;
pub(crate) mod resolve;
mod row;
mod row_key;
mod row_table;
mod rows;
mod section;
mod section_key;
pub(crate) mod shared_vec;
pub(crate) mod sheet_ref;
pub(crate) mod string_unit;
pub(crate) mod value;
pub(crate) mod write;

pub use cell_addr::CellAddr;
pub use links::Links;
pub use row::Row;
pub use row_key::RowKey;
pub use rows::Rows;
pub use section::{ROW_SCAN_LIMIT, Section};
pub use section_key::SectionKey;

use row_table::RowTable;

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use crate::DocError;
use crate::parts::package::{Ext, Kept};
use crate::sheet::cell::Cell;
use crate::sheet::name::CellName;
use crate::sheet::order::{CellPlace, Cells};
use crate::sheet::raw::{Passthrough, RawAttrs};

/// Most cells directly under one sheet, section or row that a write may make. **The most the sample-file run found in one place is 258**
/// (lists 462 cell names in all), so this is sixteen times that. The limit is for writes and
/// builders, and the reader of a file applies it too.
pub const MAX_CELLS_PER_CONTAINER: usize = 4_096;
/// Most sections one sheet may hold: Geometry sections repeat, and a hostile file could repeat them without end. **The most the sample-file run
/// found in one sheet is 726**, so this is eleven times that.
pub const MAX_SECTIONS_PER_SHEET: usize = 8_192;
/// Most rows one section may hold. **The most the sample-file run found in one section is 31,273** (a `Geometry` section of nearly all
/// `RelLineTo` rows in a 17 MB master part; the next largest real one has 4,040), so this is about ten times that (a
/// cap of 16,384 refuses 3 real files). A row is found by key in a table built the first time a lookup asks for one in a section of
/// more than [`ROW_SCAN_LIMIT`] rows, never by a scan of them all, so the cap is not what a lookup costs.
pub const MAX_ROWS_PER_SECTION: usize = 320_000;
/// Longest name of a cell, section or row, in bytes.
pub const MAX_NAME_BYTES: usize = 1_024;

#[derive(Clone, Debug)]
struct Table {
    keys: HashMap<RowKey, usize>,
}

/// Where [`Sheet::row_slot`] found, or made, a row: the place of its section among the sheet's, and of the row among the section's.
pub(crate) struct RowSlot {
    pub section: usize,
    pub row: usize,
}

/// What a sheet holds at an address.
#[derive(Clone, Copy, Debug)]
pub enum Lookup<'a> {
    /// No such cell here: it may be inherited.
    Missing,
    /// The section or row is deleted here (`Del`): nothing in it is inherited.
    Deleted,
    Found(&'a Cell),
}

/// A sheet: the cells, sections and style links of a page, master, shape or style, and of the document.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sheet {
    pub links: Links,
    /// Cells directly under the sheet, by exact name.
    pub cells: Cells,
    pub sections: Vec<Arc<Section>>,
    /// Attributes of the element the model has no field for (a `PageSheet`'s `UniqueID`).
    pub raw: RawAttrs,
    /// Elements and other nodes the model has no field for: triggers, foreign-namespace children.
    pub passthrough: Passthrough,
    /// What the element holds that no field reads, tagged by format; see [`crate::package`].
    pub ext: Ext<Kept>,
}

impl Sheet {
    /// The cell directly under the sheet called `name`.
    pub fn cell(&self, name: &str) -> Option<&Cell> {
        self.cells.get(name)
    }

    /// The first section with this key.
    pub fn section(&self, key: &SectionKey) -> Option<&Arc<Section>> {
        self.sections.iter().inspect(|_| crate::work::section_examined()).find(|s| key.matches(s))
    }

    /// What this sheet itself holds at `addr`, which is nothing of what it inherits.
    pub fn lookup(&self, addr: &CellAddr) -> Lookup<'_> {
        self.lookup_with(addr, Sheet::section, Section::row)
    }

    /// [`Sheet::lookup`], finding a section of a sheet by `find_section` and a row of a section by `find_row`: a caller with an index of
    /// a sheet that has many sections, or of a large section, passes its own.
    pub(crate) fn lookup_with<'a>(
        &'a self,
        addr: &CellAddr,
        find_section: impl Fn(&'a Sheet, &SectionKey) -> Option<&'a Arc<Section>>,
        find_row: impl Fn(&'a Section, &RowKey) -> Option<&'a Arc<Row>>,
    ) -> Lookup<'a> {
        let Some(key) = &addr.section else {
            return found(&self.cells, &addr.cell);
        };
        let Some(section) = find_section(self, key) else {
            return Lookup::Missing;
        };
        if section.del {
            return Lookup::Deleted;
        }
        let Some(row_key) = &addr.row else {
            return found(&section.cells, &addr.cell);
        };
        match find_row(section, row_key) {
            None => Lookup::Missing,
            Some(row) if row.del => Lookup::Deleted,
            Some(row) => found(&row.cells, &addr.cell),
        }
    }

    /// `"section"` or `"row"` when the address is inside a section or row that is deleted here (`Del`).
    pub(crate) fn deleted_part(&self, addr: &CellAddr) -> Option<&'static str> {
        let section = self.section(addr.section.as_ref()?)?;
        if section.del {
            return Some("section");
        }
        section.row(addr.row.as_ref()?).filter(|row| row.del).map(|_| "row")
    }

    /// Checks the sheet against the limits a write keeps ([`MAX_SECTIONS_PER_SHEET`], [`MAX_ROWS_PER_SECTION`],
    /// [`MAX_CELLS_PER_CONTAINER`], [`MAX_NAME_BYTES`]): the check a reader of a file runs on each sheet it builds, since a document built
    /// by hand is not held to them. It costs a pass over the sheet's own cells, sections and rows.
    pub fn check_limits(&self) -> Result<(), DocError> {
        check_cells(&self.cells)?;
        if self.sections.len() > MAX_SECTIONS_PER_SHEET {
            return Err(DocError::Limit { what: "sections in a sheet", max: MAX_SECTIONS_PER_SHEET });
        }
        for section in &self.sections {
            check_name(section.name.as_str(), "a section name")?;
            check_cells(&section.cells)?;
            if section.rows.len() > MAX_ROWS_PER_SECTION {
                return Err(DocError::Limit { what: "rows in a section", max: MAX_ROWS_PER_SECTION });
            }
            for row in &section.rows {
                check_cells(&row.cells)?;
                if let Some(name) = &row.name {
                    check_name(name, "a row name")?;
                }
            }
        }
        Ok(())
    }

    /// Writes `cell` at `addr`, adding the section and the row if the sheet has neither, and returns
    /// the cell it replaced. Refuses an empty or enormous name, a section, row or cell past the limits, and an address in a deleted
    /// row or section ([`DocError::Deleted`]), and then changes nothing. Only what is on the way to the cell is copied: see the module documentation.
    pub fn set_cell(&mut self, addr: &CellAddr, cell: Cell) -> Result<Option<Cell>, DocError> {
        check_name(addr.cell.as_str(), "a cell name")?;
        let Some(key) = &addr.section else {
            return put(&mut self.cells, &mut self.passthrough, &addr.cell, cell, CellPlace::Sheet);
        };
        check_name(key.name.as_str(), "a section name")?;
        if let Some(RowKey::Name(n)) = &addr.row {
            check_name(n, "a row name")?;
        }
        // A deleted row or section reads as gone, so a cell written into one would be lost: that is an error and
        // changes nothing. `Sheet::row_mut` reaches a deleted row, which is how it is brought back.
        if let Some(what) = self.deleted_part(addr) {
            return Err(DocError::Deleted(what));
        }
        let at = self.section_at_or_new(key)?;
        let section = self.sections.get_mut(at).ok_or(DocError::NoSuchSheet)?;
        let Some(row_key) = &addr.row else {
            // Checked before the copy: a write that is refused copies nothing.
            check_room(&section.cells, &addr.cell)?;
            let section = Arc::make_mut(section);
            return put(&mut section.cells, &mut section.passthrough, &addr.cell, cell, CellPlace::Section);
        };
        check_room_for_row(section, section.row_position(row_key), &addr.cell)?;
        let row = self.row_mut(key, row_key)?;
        put(&mut row.cells, &mut row.passthrough, &addr.cell, cell, CellPlace::Row(key.name.as_str()))
    }

    /// The row with this key of this section, to change, making the section and the row if the sheet has neither. Only what is
    /// on the way to the row is copied. Refuses a name that is empty or enormous and a section or row past the limits, and then
    /// changes nothing.
    ///
    /// **The unknown nodes that stood among the sheet's and the section's children move with what it makes** (a node goes on following the child it followed: see the module
    /// `places`). The nodes of the shape or the style that holds the sheet are not the sheet's: a writer that holds one uses [`Shape::counted_sheet`](crate::Shape::counted_sheet).
    pub fn row_mut(&mut self, key: &SectionKey, row: &RowKey) -> Result<&mut Row, DocError> {
        let slot = self.row_slot(key, row)?;
        self.row_at_mut(&slot)
    }

    /// Finds the row with this key of this section, making the section and the row if the sheet has neither ([`Sheet::row_mut`] without the borrow of the row).
    pub(crate) fn row_slot(&mut self, key: &SectionKey, row: &RowKey) -> Result<RowSlot, DocError> {
        check_name(key.name.as_str(), "a section name")?;
        if let RowKey::Name(n) = row {
            check_name(n, "a row name")?;
        }
        let at = self.section_at_or_new(key)?;
        let section = self.sections.get_mut(at).ok_or(DocError::NoSuchSheet)?;
        let existing = section.row_position(row);
        if existing.is_none() && section.rows.len() >= MAX_ROWS_PER_SECTION {
            return Err(DocError::Limit { what: "rows in a section", max: MAX_ROWS_PER_SECTION });
        }
        let section = Arc::make_mut(section);
        let row_at = match existing {
            Some(at) => at,
            None => {
                let end = section.rows.len();
                let place = section.place_for(row);
                if place >= end {
                    section.push_row(new_row(row));
                    end
                } else {
                    section.insert_row_keeping_table(place, new_row(row));
                    place
                }
            }
        };
        Ok(RowSlot { section: at, row: row_at })
    }

    /// The row a [`RowSlot`] says, to change.
    pub(crate) fn row_at_mut(&mut self, slot: &RowSlot) -> Result<&mut Row, DocError> {
        let section = self.sections.get_mut(slot.section).map(Arc::make_mut).ok_or(DocError::NoSuchSheet)?;
        section.rows.slot_mut(slot.row).map(Arc::make_mut).ok_or(DocError::NoSuchSheet)
    }

    /// The section with this key, to change (to mark it deleted, to give it cells of its own), making it if the sheet has none. Only what
    /// is on the way to it is copied. Refuses a name that is empty or enormous and a section past the limit, and then changes nothing.
    ///
    /// **The unknown nodes that stood among the sheet's children move with a section it makes**: it goes after the others, ahead of a node that trailed them (see the module
    /// `places`). The nodes of the shape or the style that holds the sheet are not the sheet's: a writer that holds one uses [`Shape::counted_sheet`](crate::Shape::counted_sheet).
    pub fn section_mut(&mut self, key: &SectionKey) -> Result<&mut Section, DocError> {
        let at = self.section_slot(key)?;
        self.sections.get_mut(at).map(Arc::make_mut).ok_or(DocError::NoSuchSheet)
    }

    /// Finds the section with this key, making it if the sheet has none ([`Sheet::section_mut`] without the borrow of the section).
    pub(crate) fn section_slot(&mut self, key: &SectionKey) -> Result<usize, DocError> {
        check_name(key.name.as_str(), "a section name")?;
        self.section_at_or_new(key)
    }

    /// Where the section with this key is in the list, making it if it is not there: after the others, and the sheet's nodes move with it.
    fn section_at_or_new(&mut self, key: &SectionKey) -> Result<usize, DocError> {
        if let Some(at) = self.sections.iter().position(|s| key.matches(s)) {
            return Ok(at);
        }
        if self.sections.len() >= MAX_SECTIONS_PER_SHEET {
            return Err(DocError::Limit { what: "sections in a sheet", max: MAX_SECTIONS_PER_SHEET });
        }
        let old_len = self.sections.len();
        self.sections.push(Arc::new(Section::new(key.name.as_str(), key.ix)));
        self.passthrough.children_inserted(self.cells.len(), old_len, &[old_len], false);
        Ok(old_len)
    }

    /// Puts `section` among the sheet's sections at `at` (at the end when that is past them), and moves the sheet's nodes: a node that stood after the section before it now stands after the
    /// new one, and a node that stood right after the cells stands ahead of it. → where it went. The caller holds the limit ([`MAX_SECTIONS_PER_SHEET`]).
    pub fn insert_section(&mut self, at: usize, section: Arc<Section>) -> usize {
        let old_len = self.sections.len();
        let at = at.min(old_len);
        self.sections.insert(at, section);
        self.passthrough.children_inserted(self.cells.len(), old_len, &[at], false);
        at
    }

    /// Puts `section` after the others ([`Sheet::insert_section`]).
    pub fn push_section(&mut self, section: Arc<Section>) -> usize {
        self.insert_section(usize::MAX, section)
    }

    /// Takes out every section `is_it` says, and moves the sheet's nodes that stood after them with the section before. → the places the sections had, in rising order (for the nodes of
    /// an element that holds the sheet, [`Counted`](crate::Counted)).
    pub fn remove_sections(&mut self, is_it: impl Fn(&Section) -> bool) -> Vec<usize> {
        let gone: Vec<usize> = self.sections.iter().enumerate().filter(|(_, s)| is_it(s)).map(|(at, _)| at).collect();
        if gone.is_empty() {
            return gone;
        }
        let (offset, old_len) = (self.cells.len(), self.sections.len());
        self.sections.retain(|s| !is_it(s));
        self.passthrough.children_removed(offset, old_len, &gone);
        gone
    }

    /// Takes out the cell at `addr`, returning it. An emptied row or section is left, as the file would hold it.
    pub fn remove_cell(&mut self, addr: &CellAddr) -> Option<Cell> {
        if !matches!(self.lookup(addr), Lookup::Found(_)) {
            return None;
        }
        let Some(key) = &addr.section else {
            return take(&mut self.cells, &mut self.passthrough, &addr.cell, CellPlace::Sheet);
        };
        let at = self.sections.iter().position(|s| key.matches(s))?;
        let section = Arc::make_mut(self.sections.get_mut(at)?);
        let Some(row_key) = &addr.row else {
            return take(&mut section.cells, &mut section.passthrough, &addr.cell, CellPlace::Section);
        };
        let row_at = section.row_position(row_key)?;
        let row = Arc::make_mut(section.rows.slot_mut(row_at)?);
        take(&mut row.cells, &mut row.passthrough, &addr.cell, CellPlace::Row(key.name.as_str()))
    }
}

/// The cells of `pairs`, with no read order and the map `BTreeMap`'s own `collect` makes of them: of two equal names the last wins.
///
/// `BTreeMap`'s `FromIterator` sorts the pairs, and the standard library writes out that sort again for every kind of iterator it is given: dozens of copies of it in the
/// web module for `Cells` alone. Collect cells through here, so that they share one.
pub fn cells_of(pairs: impl IntoIterator<Item = (CellName, Cell)>) -> Cells {
    cells_of_list(pairs.into_iter().collect())
}

#[inline(never)]
fn cells_of_list(pairs: Vec<(CellName, Cell)>) -> Cells {
    Cells::from(pairs.into_iter().collect::<BTreeMap<_, _>>())
}

fn found<'a>(cells: &'a Cells, name: &CellName) -> Lookup<'a> {
    cells.get(name.as_str()).map_or(Lookup::Missing, Lookup::Found)
}

/// The names and the count of one place's cells against the limits.
fn check_cells(cells: &Cells) -> Result<(), DocError> {
    if cells.len() > MAX_CELLS_PER_CONTAINER {
        return Err(DocError::Limit { what: "cells in one place", max: MAX_CELLS_PER_CONTAINER });
    }
    cells.keys().try_for_each(|name| check_name(name.as_str(), "a cell name"))
}

fn check_name(name: &str, what: &'static str) -> Result<(), DocError> {
    if name.is_empty() || name.len() > MAX_NAME_BYTES { Err(DocError::BadName(what)) } else { Ok(()) }
}

fn new_row(key: &RowKey) -> Row {
    match key {
        RowKey::Ix(ix) => Row { ix: Some(*ix), ..Row::default() },
        RowKey::Name(n) => Row { name: Some(Arc::clone(n)), ..Row::default() },
    }
}

/// Whether `cells` can take one more cell called `name`: replacing a cell needs no room.
fn check_room(cells: &Cells, name: &CellName) -> Result<(), DocError> {
    if cells.len() >= MAX_CELLS_PER_CONTAINER && !cells.contains_key(name) {
        return Err(DocError::Limit { what: "cells in one place", max: MAX_CELLS_PER_CONTAINER });
    }
    Ok(())
}

fn check_room_for_row(section: &Arc<Section>, existing: Option<usize>, name: &CellName) -> Result<(), DocError> {
    match existing.and_then(|at| section.rows.get(at)) {
        Some(row) => check_room(&row.cells, name),
        None if section.rows.len() >= MAX_ROWS_PER_SECTION => Err(DocError::Limit { what: "rows in a section", max: MAX_ROWS_PER_SECTION }),
        None => Ok(()),
    }
}

/// Puts `cell` under `name` in the cells of an element, and moves `nodes`, the element's unknown nodes, which count its cells first, in the order they are written: **a new cell goes ahead
/// of the nodes that stood after the cell before it**, a cell that was there already is replaced and nothing moves.
fn put(cells: &mut Cells, nodes: &mut Passthrough, name: &CellName, cell: Cell, place: CellPlace<'_>) -> Result<Option<Cell>, DocError> {
    check_room(cells, name)?;
    if nodes.is_empty() || cells.contains_key(name.as_str()) {
        return Ok(cells.insert(name.clone(), cell));
    }
    let old_len = cells.len();
    cells.insert(name.clone(), cell);
    let at = cells.written_position(name.as_str(), place).unwrap_or(old_len);
    nodes.children_inserted(0, old_len, &[at], true);
    Ok(None)
}

/// Takes the cell `name` out of the cells of an element, and moves `nodes`: those that stood after it stand after the cell before it.
fn take(cells: &mut Cells, nodes: &mut Passthrough, name: &CellName, place: CellPlace<'_>) -> Option<Cell> {
    if nodes.is_empty() {
        return cells.remove(name.as_str());
    }
    let (old_len, at) = (cells.len(), cells.written_position(name.as_str(), place));
    let gone = cells.remove(name.as_str())?;
    if let Some(at) = at {
        nodes.children_removed(0, old_len, &[at]);
    }
    Some(gone)
}
