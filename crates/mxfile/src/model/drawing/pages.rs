//! The pages of the drawing: the names, made unique and cut to what the model holds, the tiles of draw.io's
//! page grid that cover a drawing, and the cells of the page's sheet.
//!
//! draw.io draws its pages as a grid of tiles of `pageWidth` times `pageScale` by `pageHeight` times `pageScale` px, with a tile's corner at (0, 0), and shows as many tiles as cover the
//! drawing. **The model's page is that whole grid**: `PageWidth` is the tiles across times the tile's width at 0.01 inch a px, and the origin is the corner of the
//! grid's first tile, so that every shape is on the page as draw.io shows and prints it, shapes at negative coordinates included. A writer rounds a place, a size and a page to a
//! hundredth of a px each, so an end that is within that of a tile's edge is on the edge ([`SLACK`]). The extent of a drawing is taken from the **turned**
//! box of each shape (a box turned a quarter is as high as it is wide), from the waypoints and the free ends of connectors, and from the expanded box of a container; a hidden cell is in it
//! too, so that a cell shown again is on the page.

mod bounds;
mod names;

pub(in crate::model) use bounds::Bounds;
use diacraft_doc::{Cell, MAX_NAME_CHARS, Sheet, round9};
pub(crate) use names::Names;

use crate::read::file::PageSettings;
use crate::read::geom::{PX_PER_IN, Pt};

/// How far past a tile's edge an end may be and still be on it, in px of the paper: the file is written to a hundredth of a px, so a shape on the page's edge can end a little past it.
const SLACK: f64 = 0.02;

/// Where the page's grid is and how big it is: the corner of the first tile (the origin) in px, and the size of the grid in inches.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::model) struct Layout {
    /// The corner of the grid's first tile, in px.
    pub(in crate::model) origin: Pt,
    /// The width of the grid in inches (`PageWidth`).
    pub(in crate::model) width: f64,
    /// The height of the grid in inches (`PageHeight`).
    pub(in crate::model) height: f64,
    /// `pageScale`, which is 1 when the page's tile and the drawing's are one.
    pub(in crate::model) scale: f64,
}

/// The name a page is given before it is made unique: its `name` with a control character made a space and cut to the model's 255 characters, or `Page-N` for its
/// place N counting from 1 when it has none or it is blank.
pub(crate) fn page_name(name: Option<&str>, position: usize) -> String {
    let cut: String = name.unwrap_or_default().chars().map(|c| if c.is_control() { ' ' } else { c }).take(MAX_NAME_CHARS).collect();
    if cut.trim().is_empty() { format!("Page-{position}") } else { cut }
}

/// The tiles of a grid of `tile` px that cover the extent from `min` to `max`: the first and the last, as the numbers of the tiles from the one that holds (0, 0), both
/// included. The first is ⌊`min` / `tile`⌋ and the last the tile that holds `max` (⌈`max` / `tile`⌉ less one, so that a drawing that ends on a tile's edge is on that tile), and **never
/// less than the first**: a drawing that is a point, or an extent the wrong way round, is one tile. `None` for a tile of no size and for anything that is no number. The numbers are held
/// to ±9 × 10^15 before they are tiles, so that nothing overflows at any coordinate (a page's own are within ±10^7 px).
pub fn tiles(min: f64, max: f64, tile: f64) -> Option<(i64, i64)> {
    if !min.is_finite() || !max.is_finite() || !tile.is_finite() || tile <= 0.0 {
        return None;
    }
    let first = whole((min / tile).floor())?;
    let past = whole((max / tile).ceil())?;
    // `past` and `first` are below 9 × 10^15 in size, so one less and `max` cannot overflow.
    Some((first, past.saturating_sub(1).max(first)))
}

/// `x`, a float that is a whole number, as an integer: `None` when it is not finite or is too large for one to be held without a loss.
fn whole(x: f64) -> Option<i64> {
    if x.is_finite() && x.abs() < 9.0e15 {
        // Tested finite and in range just above: the cast cannot saturate and loses nothing.
        Some(x as i64)
    } else {
        None
    }
}

/// The grid that covers `bounds` on a page of `settings`: one tile when there is nothing to cover.
pub(in crate::model) fn layout(settings: &PageSettings, bounds: &Bounds) -> Layout {
    let (tw, th) = (settings.page_width * settings.page_scale, settings.page_height * settings.page_scale);
    let slack = SLACK * settings.page_scale.max(1.0);
    let cover = |least: f64, most: f64, tile: f64| tiles(least + slack, most - slack, tile);
    let (across, down) = if bounds.any { (cover(bounds.min.x, bounds.max.x, tw), cover(bounds.min.y, bounds.max.y, th)) } else { (None, None) };
    let (fx, lx) = across.unwrap_or((0, 0));
    let (fy, ly) = down.unwrap_or((0, 0));
    // Whole numbers of tiles: a count of tiles as a float, well inside what one holds.
    let (count_x, count_y) = ((lx - fx + 1) as f64, (ly - fy + 1) as f64);
    Layout {
        origin: Pt { x: fx as f64 * tw, y: fy as f64 * th },
        width: round9(count_x * tw / PX_PER_IN),
        height: round9(count_y * th / PX_PER_IN),
        scale: settings.page_scale,
    }
}

/// The sheet of a page: the page's own, with `PageWidth` and `PageHeight` of the grid and, when the drawing's tile is not the paper's, `PageScale` 1 inch and `DrawingScale` `pageScale`
/// inches. With a scale of 1 neither is written, and the page keeps the 1 and 1 it began with.
pub(in crate::model) fn page_sheet(base: &Sheet, layout: &Layout) -> Sheet {
    let mut sheet = base.clone();
    sheet.cells.put("PageWidth", Cell::inches(layout.width));
    sheet.cells.put("PageHeight", Cell::inches(layout.height));
    if layout.scale != 1.0 {
        sheet.cells.put("PageScale", Cell::inches(1.0));
        sheet.cells.put("DrawingScale", Cell::inches(layout.scale));
    }
    sheet
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/mxfile/src/model/drawing/pages/tests.rs"]
mod tests;
