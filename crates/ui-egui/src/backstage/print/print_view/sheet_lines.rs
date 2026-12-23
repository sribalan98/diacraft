//! What the Print view's summary says of a page's sheets.
//!
//! The first line counts them. A page and a paper held different ways take a second line that says so, since the page then takes sheets that it would not
//! take with the paper turned. Nothing is asked: the print goes as the page's cells have it.

use diacraft_engine::print::{Orientation, PagePlan};

/// The lines for `page`.
pub(super) fn of(page: &PagePlan) -> impl Iterator<Item = String> {
    let n = page.sheets.len();
    let count = if n == 1 { "1 sheet".to_owned() } else { format!("{n} sheets") };
    let takes = if n == 1 { "Takes 1 sheet.".to_owned() } else { format!("Takes {count}: {} across and {} down.", page.across, page.down) };
    let (width, height) = page.page_size;
    // A square page is held no way of its own.
    let way = Orientation::of(width, height);
    let turned = ((width - height).abs() > 1.0e-9 && way != page.orientation)
        .then(|| format!("The page is {} and its paper {}: it takes {count}.", way.name(), page.orientation.name()));
    std::iter::once(takes).chain(turned)
}
