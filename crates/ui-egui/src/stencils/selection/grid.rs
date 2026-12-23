//! The tiles of the gallery as the window laid them out: rows of keys from the top, each from the left.

/// The tiles of the gallery as the window laid them out: rows of keys from the top, each from the left.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Grid {
    rows: Vec<Vec<String>>,
}

/// Where a key moves the keyboard among the tiles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    /// To the tile before or after, in the gallery's order.
    Previous,
    Next,
    /// To the tile in the row above or below, at the same column or the row's last.
    Up,
    Down,
    /// To the first and the last tile of the row.
    RowStart,
    RowEnd,
    /// To the first and the last tile of the column.
    ColumnStart,
    ColumnEnd,
}

impl Grid {
    /// Starts a new row, for the first tile of a section or the next row of one.
    pub fn row(&mut self, keys: impl IntoIterator<Item = String>) {
        let row: Vec<String> = keys.into_iter().collect();
        if !row.is_empty() {
            self.rows.push(row);
        }
    }

    /// Every key, in the gallery's order.
    pub fn keys(&self) -> impl Iterator<Item = &String> {
        self.rows.iter().flatten()
    }

    pub fn contains(&self, key: &str) -> bool {
        self.keys().any(|k| k == key)
    }

    pub fn first(&self) -> Option<&str> {
        self.keys().next().map(String::as_str)
    }

    /// The row and column of `key`.
    fn place(&self, key: &str) -> Option<(usize, usize)> {
        self.rows.iter().enumerate().find_map(|(r, row)| row.iter().position(|k| k == key).map(|c| (r, c)))
    }

    /// The key `from` moves to; `from` itself where there is nowhere to go, and the first tile when `from` is not in the grid.
    pub fn go(&self, from: &str, to: Move) -> Option<String> {
        let Some((row, column)) = self.place(from) else { return self.first().map(str::to_owned) };
        let in_row = |r: usize, c: usize| self.rows.get(r).and_then(|row| row.get(c.min(row.len().saturating_sub(1))));
        let column_rows = || (0..self.rows.len()).filter(|r| self.rows.get(*r).is_some_and(|row| row.len() > column));
        let found = match to {
            Move::Previous => self.keys().take_while(|k| *k != from).last(),
            Move::Next => self.keys().skip_while(|k| *k != from).nth(1),
            Move::Up => row.checked_sub(1).and_then(|r| in_row(r, column)),
            Move::Down => in_row(row.saturating_add(1), column),
            Move::RowStart => in_row(row, 0),
            Move::RowEnd => in_row(row, usize::MAX),
            Move::ColumnStart => column_rows().next().and_then(|r| in_row(r, column)),
            Move::ColumnEnd => column_rows().next_back().and_then(|r| in_row(r, column)),
        };
        Some(found.map_or_else(|| from.to_owned(), Clone::clone))
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/stencils/selection/grid/tests.rs"]
mod tests;
