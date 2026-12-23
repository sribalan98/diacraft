//! A rectangle of cells, from its first address to its last.

use super::Address;
use crate::{Error, MAX_CELLS, MAX_COLUMNS, MAX_ROWS};

#[derive(Clone, Copy, Debug)]
pub(crate) struct Area {
    pub first: Address,
    pub last: Address,
}

impl Area {
    pub fn dimensions(self) -> Result<(usize, usize), Error> {
        let height = self.last.row.checked_sub(self.first.row).ok_or(Error::Invalid("reversed range"))? + 1;
        let width = self.last.col.checked_sub(self.first.col).ok_or(Error::Invalid("reversed range"))? + 1;
        let cells = height.saturating_mul(width);
        for (found, unit, most) in [(height, "rows", MAX_ROWS), (width, "columns", MAX_COLUMNS), (cells, "cells", MAX_CELLS)] {
            if found > most {
                return Err(Error::TooMany { found, unit, most });
            }
        }
        Ok((height, width))
    }

    pub fn contains(self, a: Address) -> bool {
        (self.first.row..=self.last.row).contains(&a.row) && (self.first.col..=self.last.col).contains(&a.col)
    }

    pub fn extend(&mut self, a: Address) {
        self.first.row = self.first.row.min(a.row);
        self.first.col = self.first.col.min(a.col);
        self.last.row = self.last.row.max(a.row);
        self.last.col = self.last.col.max(a.col);
    }
}
