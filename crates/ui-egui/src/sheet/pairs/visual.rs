//! The visual lines of a sheet.

use diacraft_engine::sheetview::{Outline, line_at};

use super::VSec;

/// The visual lines of a sheet.
#[derive(Clone, Debug, Default)]
pub struct Visual {
    pub columns: usize,
    pub secs: Vec<VSec>,
    /// The first visual line of each section: strictly rising.
    pub firsts: Vec<u64>,
    pub total: u64,
}

/// What a visual line is, within its section.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VSlot {
    Header,
    /// The nth line of pairs of the block.
    Pairs(u64),
    /// The nth engine line after the block (0 is the line of titles of a section of rows, then its rows, then its note).
    Tail(u64),
}

/// The engine lines a visual line stands for, each with the column of pairs it is in (none for a line that is not a line of pairs).
pub type EngineLines = Vec<(Option<usize>, u64)>;

impl Visual {
    /// The visual lines of `outline` (as the window shows it: a hidden section is gone, a folded one is its header) in `columns` columns of pairs.
    pub fn build(outline: &Outline, columns: usize) -> Visual {
        let mut secs: Vec<VSec> = Vec::with_capacity(outline.sections.len());
        let mut next = 0_u64;
        for sec in &outline.sections {
            let block = if sec.key.is_none() { sec.cells.len() } else { sec.flags.len() };
            let mut out = VSec { first: next, lines: 1, breaks: Vec::new(), block, rows: 0 };
            // A folded section is its header, and a section with nothing after it is one too.
            if sec.lines > 1 {
                let breaks = column_breaks(&sec.name, block, columns);
                let rows = breaks.iter().copied().max().unwrap_or(0) as u64;
                let tail = sec.lines.saturating_sub(1).saturating_sub(block as u64);
                out.lines = 1u64.saturating_add(rows).saturating_add(tail);
                out.rows = rows;
                out.breaks = breaks;
            }
            next = next.saturating_add(out.lines);
            secs.push(out);
        }
        let firsts = secs.iter().map(|s| s.first).collect();
        Visual { columns, secs, firsts, total: next }
    }

    /// The section that holds visual line `n` and what the line is there, by a binary search of the sections' first lines. `None` past the last line.
    pub fn at(&self, n: u64) -> Option<(usize, VSlot)> {
        let (si, offset) = line_at(&self.firsts, self.total, n)?;
        let sec = self.secs.get(si)?;
        Some((
            si,
            if offset == 0 {
                VSlot::Header
            } else if offset <= sec.rows {
                VSlot::Pairs(offset - 1)
            } else {
                VSlot::Tail(offset - 1 - sec.rows)
            },
        ))
    }

    /// The engine lines that visual line `n` of section `si` stands for, in the order of its columns: each with the column of pairs it is in, or none for a line that is not
    /// a line of pairs. `outline` is the one the visual lines were made from.
    pub(crate) fn engine_lines(&self, outline: &Outline, si: usize, slot: VSlot) -> EngineLines {
        let (Some(sec), Some(info)) = (self.secs.get(si), outline.sections.get(si)) else { return Vec::new() };
        match slot {
            VSlot::Header => vec![(None, info.first_line)],
            VSlot::Pairs(r) => (0..sec.breaks.len())
                .filter_map(|c| sec.cell_at(r, c).map(|i| (Some(c), info.first_line.saturating_add(1).saturating_add(i as u64))))
                .collect(),
            VSlot::Tail(t) => vec![(None, info.first_line.saturating_add(1).saturating_add(sec.block as u64).saturating_add(t))],
        }
    }

    /// The visual line of the engine line at `offset` of section `si`.
    pub(crate) fn line_of_offset(&self, si: usize, offset: u64) -> Option<u64> {
        let sec = self.secs.get(si)?;
        if offset == 0 {
            return Some(sec.first);
        }
        let within = offset - 1;
        if within < sec.block as u64 {
            let (r, _) = sec.place_of(usize::try_from(within).ok()?)?;
            return sec.first.checked_add(1)?.checked_add(r);
        }
        let tail = within - sec.block as u64;
        let at = sec.first.checked_add(1)?.checked_add(sec.rows)?.checked_add(tail)?;
        (at < sec.first.checked_add(sec.lines)?).then_some(at)
    }
}

/// How many cells each column of pairs holds, for a block of `cells` cells in at most `columns` columns, filled down each column in turn. The columns hold the same number of cells
/// but for the last, which holds what is left; none is empty. **Shape Transform in three columns is the one the images show**: Width, Height and Angle; PinX, PinY, LocPinX
/// and LocPinY; FlipX, FlipY and ResizeMode.
pub(crate) fn column_breaks(group: &str, cells: usize, columns: usize) -> Vec<usize> {
    if cells == 0 || columns == 0 {
        return Vec::new();
    }
    if group == "Shape Transform" && cells == 10 && columns == 3 {
        return vec![3, 4, 3];
    }
    let columns = columns.min(cells);
    let rows = cells.div_ceil(columns);
    let mut left = cells;
    let mut out = Vec::with_capacity(columns);
    while left > 0 {
        let take = rows.min(left);
        out.push(take);
        left -= take;
    }
    out
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/sheet/pairs/visual/tests.rs"]
mod tests;
