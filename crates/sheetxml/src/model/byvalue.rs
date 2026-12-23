//! The sheets and sections of a part that are equal **by value**, so that the file says each class of them once (a `def`) and each repeat as a
//! `same` (`docs/diacraft-format.md` 3.19), however the model came to hold them.
//!
//! The encoder shares by the address of the allocation (`Units` in `encode.rs`); a reader that shares nothing, or a paste or an edit that
//! made two units alike, leaves equal units in allocations of their own, and this finds them. **No hash is the proof of equality**: a unit's key
//! hashes what tells units apart and only finds candidates, each compared in full by the model's own `==`. A key holds at most [`BUCKET_MAX`]
//! units, so a part of colliding keys costs a few comparisons a unit, and each unit beyond is a class of its own: the classes are sound and not
//! complete. A sheet's sections are compared by their classes, not row by row again. The classes are made once for each part, by a walk of its
//! shapes with a stack of its own, before the part is made, and each allocation is visited once.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use diacraft_doc::{Cells, Row, Section, ShapeList, Sheet};

use super::share::BUCKET_MAX;

/// A sheet met before: the address that names its class, the sheet, and the classes of its sections.
struct SheetEntry<'a> {
    rep: usize,
    sheet: &'a Sheet,
    sections: Box<[usize]>,
}

/// The classes of the units of a part: for each allocation, the address of the first allocation equal to it, and for each class how many places hold it.
pub(super) struct Classifier<'a> {
    /// The class of every unit met, by its address.
    by_addr: HashMap<usize, usize>,
    sheets: HashMap<u64, Vec<SheetEntry<'a>>>,
    sections: HashMap<u64, Vec<(usize, &'a Section)>>,
    /// The places that hold each class.
    counts: HashMap<usize, u32>,
    /// For the tests: every key is the same, so that the comparison is all that tells units apart.
    collide: crate::fault::Collide,
}

/// What a part's units come to: the class of each allocation that is not the first of its class, and the classes held in more than one place.
pub(super) struct Classes {
    /// An allocation's class, when it is not its own.
    pub(super) class: HashMap<usize, usize>,
    /// The classes that two or more places hold, with how many.
    pub(super) held: HashMap<usize, u32>,
}

impl<'a> Classifier<'a> {
    pub(super) fn new() -> Classifier<'a> {
        Classifier {
            by_addr: HashMap::new(),
            sheets: HashMap::new(),
            sections: HashMap::new(),
            counts: HashMap::new(),
            collide: crate::fault::Collide::default(),
        }
    }

    fn key(&self, hash: u64) -> u64 {
        crate::fault::key(self.collide, hash)
    }

    /// Notes a place that holds the sheet `s`, and each of its sections.
    pub(super) fn place(&mut self, s: &'a Arc<Sheet>) {
        let rep = self.sheet(s);
        let count = self.counts.entry(rep).or_insert(0);
        *count = count.saturating_add(1);
        for section in &s.sections {
            let rep = self.section(section);
            let count = self.counts.entry(rep).or_insert(0);
            *count = count.saturating_add(1);
        }
    }

    /// Notes the places of every shape of `lists` and of each shape under them, by a walk with a stack of its own.
    pub(super) fn shapes(&mut self, lists: &[&'a ShapeList]) {
        let mut stack: Vec<&'a ShapeList> = lists.to_vec();
        while let Some(list) = stack.pop() {
            for shape in list {
                self.place(&shape.sheet);
                if !shape.children.is_empty() {
                    stack.push(&shape.children);
                }
            }
        }
    }

    /// The class of a section: the address of the first allocation equal to it.
    fn section(&mut self, s: &'a Arc<Section>) -> usize {
        let addr = Arc::as_ptr(s).addr();
        if let Some(rep) = self.by_addr.get(&addr) {
            return *rep;
        }
        let key = self.key(section_key(s));
        let section: &'a Section = s;
        let bucket = self.sections.entry(key).or_default();
        // The comparison is the proof: the same class when `==` says the same and the cells were read in the same order (which `==` does not look at, and the file says
        // once), and never because the keys agree.
        let rep = match bucket.iter().find(|(_, other)| *other == section && other.same_cell_order(section)) {
            Some((rep, _)) => *rep,
            None => {
                if bucket.len() < BUCKET_MAX {
                    bucket.push((addr, section));
                }
                addr
            }
        };
        self.by_addr.insert(addr, rep);
        rep
    }

    /// The class of a sheet: the address of the first allocation equal to it.
    fn sheet(&mut self, s: &'a Arc<Sheet>) -> usize {
        let addr = Arc::as_ptr(s).addr();
        if let Some(rep) = self.by_addr.get(&addr) {
            return *rep;
        }
        let sections: Box<[usize]> = s.sections.iter().map(|section| self.section(section)).collect();
        let key = self.key(sheet_key(s, &sections));
        let sheet: &'a Sheet = s;
        let bucket = self.sheets.entry(key).or_default();
        let rep = match bucket.iter().find(|other| equal_sheets(other.sheet, &other.sections, sheet, &sections)) {
            Some(other) => other.rep,
            None => {
                if bucket.len() < BUCKET_MAX {
                    bucket.push(SheetEntry { rep: addr, sheet, sections });
                }
                addr
            }
        };
        self.by_addr.insert(addr, rep);
        rep
    }

    /// The classes, once every place is noted.
    pub(super) fn finish(self) -> Classes {
        let class = self.by_addr.into_iter().filter(|(addr, rep)| addr != rep).collect();
        let held = self.counts.into_iter().filter(|(_, n)| *n >= 2).collect();
        Classes { class, held }
    }
}

/// Whether two sheets are equal and written alike: everything but their sections by `==`, their cells read in the same order, and their sections by class (which is equal sections written
/// alike: the same number of them, each in the class of the one in its place).
pub(crate) fn equal_sheets(a: &Sheet, a_sections: &[usize], b: &Sheet, b_sections: &[usize]) -> bool {
    a_sections == b_sections
        && a.links == b.links
        && a.cells == b.cells
        && a.cells.same_read_order(&b.cells)
        && a.raw == b.raw
        && a.passthrough == b.passthrough
        && a.ext == b.ext
}

fn hash_cells(cells: &Cells, h: &mut DefaultHasher) {
    cells.len().hash(h);
    for (name, cell) in cells {
        name.as_str().hash(h);
        cell.formula.text().hash(h);
        cell.value.as_ref().map(diacraft_doc::Value::text).hash(h);
        cell.unit.as_deref().hash(h);
        cell.error.as_deref().hash(h);
        cell.extra.is_some().hash(h);
    }
}

fn hash_row(row: &Row, h: &mut DefaultHasher) {
    row.name.as_deref().hash(h);
    row.ix.hash(h);
    row.local_name.as_deref().hash(h);
    row.row_type.as_deref().hash(h);
    row.del.hash(h);
    hash_cells(&row.cells, h);
}

pub(crate) fn section_key(s: &Section) -> u64 {
    let mut h = DefaultHasher::new();
    s.name.as_str().hash(&mut h);
    s.ix.hash(&mut h);
    s.del.hash(&mut h);
    hash_cells(&s.cells, &mut h);
    s.rows.len().hash(&mut h);
    for row in &s.rows {
        hash_row(row, &mut h);
    }
    h.finish()
}

pub(crate) fn sheet_key(s: &Sheet, sections: &[usize]) -> u64 {
    let mut h = DefaultHasher::new();
    s.links.line.hash(&mut h);
    s.links.fill.hash(&mut h);
    s.links.text.hash(&mut h);
    hash_cells(&s.cells, &mut h);
    sections.hash(&mut h);
    h.finish()
}

/// The key of a sheet by itself, from the keys of its sections: **equal sheets have equal keys**, as equal sections have equal [`section_key`]s. The floor of a model counts
/// each key once ([`super::weigh::floor_of`]); nothing is shared on a key.
pub(super) fn sheet_floor_key(s: &Sheet) -> u64 {
    let mut h = DefaultHasher::new();
    s.links.line.hash(&mut h);
    s.links.fill.hash(&mut h);
    s.links.text.hash(&mut h);
    hash_cells(&s.cells, &mut h);
    s.sections.len().hash(&mut h);
    for section in &s.sections {
        section_key(section).hash(&mut h);
    }
    h.finish()
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sheetxml/src/model/byvalue/tests.rs"]
mod tests;
