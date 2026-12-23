//! What the drawing deletes and the file has again.
//!
//! A shape deletes a row or a section of its master's with a mark of its own (`Del`). A file that does not say the mark holds no other cell for it, so nothing differs when the two sheets
//! are laid side by side, and yet the shape of the file takes the row from its master again: a connector is drawn with a segment it does not have. The row is therefore asked for by what the file's sheet
//! **resolves to**.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Row, RowKey, Section, SectionKey, Sheet, SheetRef};

use super::super::cells::class_of;
use super::super::meter::Stop;
use super::{Compare, RESOLVE_STEPS, counts_rows, cut, text_rows};

impl Compare<'_> {
    /// The rows of the section `before` of the drawing that are deleted there and that the file's sheet has from the sheets above it. A row the file's own section `after` holds is one the file adds, which is
    /// judged by its cells. → the classes (bits) the sheet counts; the rows of the other classes are counted here.
    pub(super) fn rows_came_back(&mut self, sheets: &(SheetRef, SheetRef), before: &Section, after: &Section) -> Result<u32, Stop> {
        let name = before.name.as_str();
        self.step(before.rows.len())?;
        let deleted: Vec<RowKey> = before.rows.iter().filter(|row| row.del).filter_map(|row| row.key(name)).collect();
        if deleted.is_empty() {
            return Ok(0);
        }
        let key = SectionKey::new(name, before.ix);
        self.step(self.resolver_after().rows_held(&sheets.1, &key).unwrap_or(0).saturating_mul(RESOLVE_STEPS))?;
        let has: HashSet<RowKey> = self.resolver_after().effective_rows(&sheets.1, &key).into_iter().flatten().map(|row| row.key).collect();
        let named = self.rows_of_the_text(sheets, name);
        let is_deleted = |section: &Section, key: &RowKey| section.row(key).is_none_or(|row: &Arc<Row>| row.del);
        let class = class_of(Some(name), "");
        let mut flags = 0;
        for key in deleted {
            let shows = named.as_ref().is_none_or(|named| matches!(&key, RowKey::Ix(ix) if named.contains(ix)));
            if !shows || !has.contains(&key) || !is_deleted(before, &key) || !is_deleted(after, &key) {
                continue;
            }
            let words = || format!("the row {key:?} of {}, which the drawing deletes, is its master's again", cut(name));
            if counts_rows(class) {
                self.count(class, 1, words);
            } else {
                flags |= self.flag(class, words);
            }
        }
        Ok(flags)
    }

    /// The sections that are deleted in the sheet `before` of the drawing and that the file's sheet, `after`, has from the sheets above it. → the classes (bits) the sheet counts.
    pub(super) fn sections_came_back(&mut self, sheets: &(SheetRef, SheetRef), before: &Sheet, after: &Sheet) -> Result<u32, Stop> {
        self.step(before.sections.len())?;
        let mut flags = 0;
        let mut asked: HashSet<(&str, Option<u32>)> = HashSet::new();
        for section in &before.sections {
            // The first section of a name and an `IX` is the one that counts, as in a lookup.
            if !asked.insert((section.name.as_str(), section.ix)) || !section.del {
                continue;
            }
            let name = section.name.as_str();
            self.step(after.sections.len().saturating_add(RESOLVE_STEPS))?;
            if after.sections.iter().any(|s| s.name == section.name && s.ix == section.ix && !s.del) {
                continue;
            }
            let has = self.resolver_after().effective_sections(&sheets.1, name).unwrap_or_default();
            self.step(has.len())?;
            if has.iter().any(|key| key.ix == section.ix) {
                let class = class_of(Some(name), "");
                flags |= self.flag(class, || format!("the section {}, which the drawing deletes, is its master's again", cut(name)));
            }
        }
        Ok(flags)
    }

    /// The rows of the text section `name` that the text of the drawing's shape names, by their `IX`: a deleted row that no run and no paragraph names shows nothing when it is back. `None` for a section that
    /// is not one of text formatting, whose rows all show, and for a sheet that is no shape's.
    fn rows_of_the_text(&self, sheets: &(SheetRef, SheetRef), name: &str) -> Option<HashSet<u32>> {
        let code = match name {
            "Character" => b'C',
            "Paragraph" => b'P',
            "Tabs" => b'T',
            _ => return None,
        };
        let SheetRef::Shape(at) = &sheets.0 else { return None };
        let shape = self.resolver_before().shape(at)?;
        Some(text_rows(shape.text.as_deref()).into_iter().filter(|(of, _)| *of == code).map(|(_, ix)| ix).collect())
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/check/compare/came_back/tests.rs"]
mod tests;
