//! The largest page of the drawing of a VSDX file: whether such a file takes it, for as long as it does the guard asks nothing else of the drawing.

use super::judgements::Judgements;
use super::{Judged, Room, Work, walk};
use diacraft_sheetxml::model::{SaveFigures, save_growth};

/// What the guard knows of the largest page of the drawing of a VSDX file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LargestPage {
    /// A file has it: at the most these XML items and bytes. Nothing else is asked of the drawing.
    Within(u64, u64),
    /// No file has it, so the drawing is judged as the one of a `.diacraft` file. The XML items and bytes are what the figures said of it.
    TooLarge(u64, u64),
}

/// The figures of the drawing an edit of the drawing of a VSDX file made, and what is known of its largest page. The page moves by what the edit added, which is never under what it is. The
/// drawing is measured whole for its first edit and before a page is said to be too large. **The figures say more of a page than it has** (a quarter more of the rows of a long line), so
/// past them the pages are made as the writer makes them, and what they have is kept for the edits after. Those of a drawing whose page was too large before are not made again
/// unless the figures say less than they did.
pub(super) fn largest_page(room: Room, memory: &Judgements, edit: &Judged<'_>, work: &mut Work) -> (SaveFigures, LargestPage) {
    let within = |items: u64, bytes: u64| (items <= room.vsdx_page.0 && bytes <= room.vsdx_page.1).then_some(LargestPage::Within(items, bytes));
    let was = memory.page(edit.before);
    if let (Some(base), Some(LargestPage::Within(items, bytes))) = (memory.figures(edit.before), was) {
        let growth = save_growth(edit.before, edit.next);
        if let Some(page) = within(items.saturating_add(growth.items), bytes.saturating_add(growth.bytes)) {
            return (base.after(&growth), page);
        }
    }
    let figures = walk(edit.next, work);
    let (items, bytes) = (figures.part_items, figures.part_bytes);
    if let Some(page) = within(items, bytes) {
        return (figures, page);
    }
    if !matches!(was, Some(LargestPage::TooLarge(items_were, bytes_were)) if items >= items_were && bytes >= bytes_were) {
        work.made = work.made.saturating_add(1);
        if let Some(page) = diacraft_vsdx::largest_part(edit.next).and_then(|(items, bytes)| within(items, bytes)) {
            return (figures, page);
        }
    }
    (figures, LargestPage::TooLarge(items, bytes))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/session/saveable/vsdx_page/tests.rs"]
mod tests;
