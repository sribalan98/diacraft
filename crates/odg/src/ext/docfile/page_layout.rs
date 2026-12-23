//! The page cells that a page's layout holds (item 4): the markup says what each is, and the page's entry of DiaCraft's document file what a layout cannot say of it, as the formula it
//! came from.

use diacraft_doc::{Cell, Cells, Sheet};

use crate::write::markup::lengths::same;

/// `cell`, a page cell of the model, as the page layout a save writes gives it back: its value in its unit. The formula it came from, and all else it holds, ride in the page's entry.
pub(super) fn as_it_gives(cell: &Cell) -> Cell {
    Cell { value: cell.value.clone(), unit: cell.unit.clone(), ..Cell::default() }
}

/// Takes off `cells`, the cells of a page's entry, each of the cells `of_layout` whose value is not the one the page's layout gives it (`sheet`). **The size, the margins and the orientation of a page are
/// what the markup says** (a save writes them into the layout, from the model): an entry that gave another would make the model say a size the layout does not, and an untouched save would be an edit
/// that drops the file. An entry that gives the same value holds what a layout cannot say of it: the formula it came from.
pub(super) fn keep_what_it_says(cells: &mut Cells, of_layout: &[&str], sheet: &Sheet) {
    let number = |cells: &Cells, name: &str| cells.get(name).and_then(|cell| cell.value.as_ref()?.number());
    for &name in of_layout {
        let same = match (number(cells, name), number(&sheet.cells, name)) {
            (Some(entry), Some(layout)) => same(entry, layout),
            _ => false,
        };
        if !same {
            cells.remove(name);
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/ext/docfile/page_layout/tests.rs"]
mod tests;
