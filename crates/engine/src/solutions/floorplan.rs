//! **Floor plans**: what the walls, doors, windows, openings, wall fixtures, spaces and dimensions of the Building Plan stencils do beyond their
//! drawing and their data (items 1 to 5).
//!
//! Each is DiaCraft's own way of doing what the specs describe, written in the cells of the shapes, so that a file holds what the window shows and
//! one edit is one undo step. After every edit that changes a wall or a shape a wall holds ([`follow`]), a shape that got a new place is put in the
//! wall under it and the page's walls are drawn again ([`walls`]:
//! the reference's 76 bookkeeping rows of a wall are not copied, the joints are worked out from where the walls are); a door, a window, an opening or
//! a wall fixture on a wall is held by it ([`hosted`]); what an edit moves with its wall keeps its hold ([`carried`]); the items of the shapes' menus
//! are the handlers below.

mod carried;
mod dims;
mod hosted;
mod kinds;
mod spaces;
mod walls;

use diacraft_doc::{Cell, CellEdit, Document, Value};

pub(crate) use carried::{carried_moves, carried_writes};
pub(crate) use dims::typed_length;
pub(crate) use kinds::Kind;

use crate::draw::Problem;
use crate::draw::actions::Handler;
use crate::stencil::number_text;

/// Flip Wall on Reference Line.
pub(crate) const FLIP_WALL: Handler = Handler { key: "flip_wall", word: "flip_wall", run: walls::flip_on_reference_line };
/// Add a Dimension.
pub(crate) const ADD_DIMENSION: Handler = Handler { key: "add_dimension", word: "add_dimension", run: dims::add_dimension };
/// Auto Size.
pub(crate) const AUTO_SIZE: Handler = Handler { key: "auto_size", word: "auto_size", run: spaces::auto_size };
/// Union.
pub(crate) const UNION: Handler = Handler { key: "union", word: "union", run: spaces::union };
/// Subtract.
pub(crate) const SUBTRACT: Handler = Handler { key: "subtract", word: "subtract", run: spaces::subtract };
/// Intersect.
pub(crate) const INTERSECT: Handler = Handler { key: "intersect", word: "intersect", run: spaces::intersect };

/// A formula and the value it gives now, as a length cell (or an angle).
pub(super) fn formula(text: &str, value: f64, unit: &str) -> CellEdit {
    let value = Value::from_number(value).unwrap_or_else(|| Value::from_text(&number_text(0.0)));
    CellEdit::Cell(Cell::with_formula(text, Some(value)).with_unit(unit))
}

/// After an edit (`Session::edit_if`, beside the design pages' [`crate::draw::decor::follow_pages`]): the walls of each page where the edit changed a wall or a shape a wall holds are
/// drawn again, a door, a window, an opening or a fixture the edit dropped or moved sits in the wall under it, and a shape held by a wall
/// that went lets go. `before` is the drawing as the edit found it. A drawing with no floor-plan master costs one look at its masters.
pub(crate) fn follow(after: &mut Document, before: &Document) -> Result<(), Problem> {
    let masters = kinds::masters_of(after);
    if masters.is_empty() {
        return Ok(());
    }
    let pages: Vec<u32> = after.pages.iter().map(|p| p.id).collect();
    for page in pages {
        if kinds::page_changed(after, before, page, &masters) {
            let moved = hosted::moved(after, before, page, &masters);
            hosted::let_go_of_gone(after, page, &masters)?;
            hosted::arrive(after, page, &moved, &masters)?;
            walls::redraw(after, page, &masters)?;
            dims::refresh(after, page, &masters)?;
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/solutions/floorplan/tests.rs"]
mod tests;
