//! A table read from a data source: its headings, its rows of cells, and how many formulas had no saved result.

use crate::{Cell, Error};

#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    /// One for each column. Read with headings, none is empty and no two are equal ignoring case.
    pub headers: Vec<String>,
    /// Every row has the same width as `headers`.
    pub rows: Vec<Vec<Cell>>,
    /// How many cells of the selection hold a formula with no saved result. They are read as blank.
    pub blank_formulas: usize,
}

impl Table {
    /// Resolve one exact heading. An ambiguous name is an error; a UI can still map by position.
    pub fn field(&self, name: &str) -> Result<usize, Error> {
        let mut matches = self.headers.iter().enumerate().filter(|(_, h)| h.as_str() == name);
        let (index, _) = matches.next().ok_or(Error::MissingField)?;
        if matches.next().is_some() {
            return Err(Error::AmbiguousField);
        }
        Ok(index)
    }
}
