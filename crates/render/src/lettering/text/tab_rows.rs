//! The stops of the `Tabs` rows a text block names, each row read once for the block.

use std::collections::HashMap;

use diacraft_doc::{RowKey, SectionKey, SheetRef};
use diacraft_text::TabStop;

use crate::cells::read::Cx;
use crate::lettering::face::row_cell;

/// The most stops read of one row (what a layout reads: `diacraft_text::limits`).
const MAX_STOPS: usize = 64;

/// The stops of the `Tabs` rows a text block names, each row read once for the block. **A row is found by its key and the section is never merged**: a text may name thousands of the rows of a
/// section of thousands, and each merge would read them all to find one.
#[derive(Default)]
pub(super) struct TabRows {
    read: HashMap<u32, Vec<TabStop>>,
}

impl TabRows {
    /// The stops of the `Tabs` row `ix` of the sheet `at`: cells `Position<j>` and `Alignment<j>` for each stop `j` (TAB-R*).
    pub(super) fn stops(&mut self, cx: &Cx<'_, '_>, at: &SheetRef, ix: u32) -> Vec<TabStop> {
        self.read.entry(ix).or_insert_with(|| read_row(cx, at, ix)).clone()
    }
}

fn read_row(cx: &Cx<'_, '_>, at: &SheetRef, ix: u32) -> Vec<TabStop> {
    crate::tally::tab_rows_read(1);
    let names = cx.res.row_cell_names(at, &SectionKey::new("Tabs", None), &RowKey::Ix(ix)).unwrap_or_default();
    let numbers = names.iter().filter_map(|name| name.as_str().strip_prefix("Position"));
    let numbers = numbers.filter(|j| !j.is_empty() && j.bytes().all(|b| b.is_ascii_digit()));
    let cell = |name: &str, j: &str| row_cell("Tabs", ix, &format!("{name}{j}"));
    numbers
        .take(MAX_STOPS)
        .map(|j| TabStop {
            position: cx.num_at(at, &cell("Position", j), 0.0),
            alignment: cx.num_at(at, &cell("Alignment", j), 0.0).clamp(0.0, 255.0) as u8,
        })
        .collect()
}
