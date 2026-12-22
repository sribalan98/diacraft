//! One section of the visual lines.

#[derive(Clone, Debug, Default)]
pub struct VSec {
    /// The first visual line of the section.
    pub first: u64,
    /// How many visual lines it has.
    pub lines: u64,
    /// How many cells each column of pairs holds (empty for a folded section).
    pub breaks: Vec<usize>,
    /// The cells of the block: a group's, or a section of rows' own cells.
    pub block: usize,
    /// The visual lines of the block.
    pub rows: u64,
}

impl VSec {
    /// The index of the block's cell at line `r` of column `c`, if there is one.
    pub(crate) fn cell_at(&self, r: u64, c: usize) -> Option<usize> {
        let held = *self.breaks.get(c)?;
        if r >= held as u64 {
            return None;
        }
        let before: usize = self.breaks.iter().take(c).sum();
        before.checked_add(usize::try_from(r).ok()?)
    }

    /// Where the block's cell `index` is: its line of pairs and its column.
    pub fn place_of(&self, index: usize) -> Option<(u64, usize)> {
        let mut before = 0_usize;
        for (c, held) in self.breaks.iter().enumerate() {
            if index < before.saturating_add(*held) {
                return Some(((index - before) as u64, c));
            }
            before = before.saturating_add(*held);
        }
        None
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/sheet/pairs/v_sec/tests.rs"]
mod tests;
