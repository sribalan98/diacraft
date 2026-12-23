//! The data sets of a drawing: the tables imported from files, and the links of their rows to shapes.
//!
//! What is asked for is the table and what it is linked to: each set's name, columns, rows and links. What a set keeps to be filled again, and what the Data window shows of
//! it, is left out: the source and its connection, the settings, the key, the conflicts, the link rules and the sorting.

use std::collections::HashMap;

use diacraft_doc::Owner;
use diacraft_doc::data_sets::{Column, DataSet};

use super::super::class::Class;
use super::super::meter::Stop;
use super::Compare;

impl Compare<'_> {
    /// Notes the shape of the file paired with a shape of a page, for a drawing that holds data sets: a link names a shape by its page and `ID`.
    pub(super) fn note_linked(&mut self, owner: Owner, before: u32, after: u32) {
        if let Owner::Page(page) = owner
            && !self.before.data_sets.is_empty()
        {
            self.linked.insert((page, before), after);
        }
    }

    /// Counts the data sets of the drawing that the file does not hold as they are.
    pub(super) fn data_sets(&mut self) -> Result<(), Stop> {
        let (before, after) = (self.before, self.after);
        if before.data_sets.is_empty() {
            return Ok(());
        }
        let pages: HashMap<u32, u32> = before.pages.iter().zip(after.pages.iter()).map(|(was, is)| (was.id, is.id)).collect();
        let mut differ = 0;
        for wanted in before.data_sets.iter() {
            self.step(after.data_sets.len().saturating_add(1))?;
            let found = after.data_sets.get(wanted.id()).or_else(|| after.data_sets.iter().find(|set| set.name() == wanted.name()));
            let same = match found {
                Some(found) => found.name() == wanted.name() && self.same_table(wanted, found)? && self.same_links(wanted, found, &pages)?,
                None => false,
            };
            differ += u64::from(!same);
        }
        self.here(String::new);
        self.count(Class::DataSets, differ, || format!("{differ} data sets are not in the file as they were"));
        Ok(())
    }

    /// Whether the columns and the rows of the file's set are the drawing's: a column by its identity, a row by its `ID`, a value by the column it stands in.
    fn same_table(&mut self, wanted: &DataSet, found: &DataSet) -> Result<bool, Stop> {
        let (columns, others) = (wanted.columns(), found.columns());
        let (rows, other_rows) = (wanted.rows(), found.rows());
        let cells = rows.len().saturating_add(other_rows.len()).saturating_mul(columns.len().saturating_add(1));
        self.step(cells.saturating_add(columns.len()).saturating_add(others.len()))?;
        if columns.len() != others.len() || rows.len() != other_rows.len() {
            return Ok(false);
        }
        let places: HashMap<&str, usize> = others.iter().enumerate().map(|(at, column)| (&*column.identity, at)).collect();
        let mut at_in_file = Vec::with_capacity(columns.len());
        for column in columns {
            let Some(&at) = places.get(&*column.identity) else { return Ok(false) };
            if !others.get(at).is_some_and(|other| self.same_column(column, other)) {
                return Ok(false);
            }
            at_in_file.push(at);
        }
        let by_id: HashMap<u32, _> = other_rows.iter().map(|row| (row.id, row)).collect();
        // No value and an empty one are one: a file may write either for a cell of the table that holds nothing.
        Ok(rows.iter().all(|row| {
            by_id.get(&row.id).is_some_and(|other| {
                row.values
                    .iter()
                    .zip(&at_in_file)
                    .all(|(value, &at)| value.as_deref().unwrap_or_default() == other.values.get(at).and_then(|v| v.as_deref()).unwrap_or_default())
            })
        }))
    }

    /// Whether a column of the file is the drawing's.
    fn same_column(&self, wanted: &Column, found: &Column) -> bool {
        wanted.field_name == found.field_name
            && wanted.display_name == found.display_name
            && wanted.order == found.order
            && wanted.width == found.width
            && wanted.visible == found.visible
            && wanted.kind == found.kind
            && wanted.unit == found.unit
            && wanted.currency == found.currency
            && wanted.calendar == found.calendar
            && wanted.hyperlink == found.hyperlink
            && self.attrs_kept(&wanted.raw, &found.raw)
    }

    /// Whether every link of the drawing's set to a shape of the drawing is in the file's, to the shape paired with it.
    fn same_links(&mut self, wanted: &DataSet, found: &DataSet, pages: &HashMap<u32, u32>) -> Result<bool, Stop> {
        self.step(wanted.link_count())?;
        Ok(wanted.links().all(|link| {
            let (Some(&page), Some(&shape)) = (pages.get(&link.page), self.linked.get(&(link.page, link.shape))) else { return true };
            found.row_of_shape(page, shape) == Some(link.row)
        }))
    }
}
