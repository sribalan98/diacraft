//! Whether the rows that DiaCraft's data carries for a connector still end where the connector does.

mod route_stamp;

use std::sync::Arc;

use diacraft_doc::{Cell, Section, Sheet};

use super::moved_line::take_the_path;
use super::{number_of, replace_stale_bend};
use crate::error::OdgError;
use crate::ext::names::Gone;
use crate::ext::payload::Tier2;
use crate::ext::tier3::FRAME_TOLERANCE;
use crate::read::Reader;

pub(in crate::read::elements::shapes) use route_stamp::judge_route;

/// The cells that say where a point of a line's rows is on the page, given its two ends.
pub(super) const FRAME_CELLS: [&str; 9] = ["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY", "Angle", "FlipX", "FlipY"];

/// Holds the rows that DiaCraft's data carries for a connector with a path of its own (`has_path`) against that path: a bend along the ends by where it ends ([`reconcile_bend`]), and the rows of a line in a
/// frame of its own by where the frame puts them ([`take_the_path`]), which is judged for a shape of the page itself (`top`) alone: a member's frame is the group's. `words`: the line has a text.
pub(in crate::read::elements::shapes) fn reconcile_route(
    r: &mut Reader,
    (has_path, top, words): (bool, bool, bool),
    native: &mut Sheet,
    tier2: &mut Tier2,
) -> Result<(), OdgError> {
    if !has_path || !tier2.sections.iter().any(|s| s.name.as_str() == "Geometry") {
        return Ok(());
    }
    r.take_items(tier2.gone.len())?;
    if !in_a_frame_of_its_own(native, tier2) {
        return reconcile_bend(r, native, tier2);
    }
    if top {
        take_the_path(r, native, tier2, words)?;
    }
    Ok(())
}

/// The public bend and the higher-precision copy on its style use the connector's chord as their local x axis.
/// If the public route reaches the current end but the saved bend ends at a different chord length, its waypoints
/// belong to the old frame. Use the public vertices together, keeping the section's flags and the other carried items.
/// **Rows in a frame of their own are not judged so**: they are not along the chord, so where the last one is says nothing of the chord's length.
fn reconcile_bend(r: &mut Reader, native: &mut Sheet, tier2: &mut Tier2) -> Result<(), OdgError> {
    if number_of(native, "ShapeRouteStyle") != Some(1.0) || number_of(native, "ConLineRouteExt") != Some(1.0) {
        return Ok(());
    }
    let Some(width) = number_of(native, "Width") else { return Ok(()) };
    r.take_items(tier2.sections.len().saturating_add(native.sections.len()))?;
    let route = |s: &&mut Arc<Section>| s.name.as_str() == "Geometry" && s.ix == Some(0) && !s.del;
    let Some(saved) = tier2.sections.iter_mut().find(route) else { return Ok(()) };
    let Some(public) = native.sections.iter_mut().find(route) else { return Ok(()) };
    r.take_items(saved.rows.len().saturating_add(public.rows.len()))?;
    let last = |s: &Section| {
        let (start, legs) = s.rows.split_first()?;
        if start.del || start.row_type.as_deref() != Some("MoveTo") || !legs.iter().all(|row| !row.del && row.row_type.as_deref() == Some("LineTo")) {
            return None;
        }
        let row = legs.last()?;
        let value = |n: &str| row.cells.get(n)?.value.as_ref()?.number();
        Some((value("X")?, value("Y")?))
    };
    if replace_stale_bend(width, last(saved), last(public), || (&mut Arc::make_mut(saved).rows, &mut Arc::make_mut(public).rows)) {
        r.warn("diacraft_stale", || "the drawing's edited path replaced a saved connector bend that no longer reached its end".to_owned());
    }
    Ok(())
}

/// Whether DiaCraft's data gives the line another frame than the reader's, which begins at the begin point and runs toward the end point. A connector of a VSDX file has most often an upright one, as wide and
/// as high as its run (`Angle` 0), and its rows are other places in it. **A cell with the reader's formula follows the ends as the reader's does**, so only a cell that has another formula and another value is a
/// frame of its own; one the data says is gone counts as 0. A line whose data says it has no pin is read along its ends.
fn in_a_frame_of_its_own(native: &Sheet, tier2: &Tier2) -> bool {
    let mut gone = [false; FRAME_CELLS.len()];
    for item in &tier2.gone {
        if let Gone::Cell(name) = item
            && let Some(at) = FRAME_CELLS.iter().position(|cell| cell == name)
            && let Some(said) = gone.get_mut(at)
        {
            *said = true;
        }
    }
    let [no_pin, ..] = gone;
    if no_pin {
        return false;
    }
    let number = |cell: Option<&Cell>| cell.and_then(|c| c.value.as_ref()?.number()).unwrap_or(0.0);
    FRAME_CELLS.into_iter().zip(gone).any(|(name, gone)| {
        let (made, carried) = (native.cells.get(name), tier2.cells.get(name));
        if carried.is_none() && !gone {
            return false;
        }
        let said = carried.and_then(|cell| cell.formula.text());
        let follows = said.is_some() && said == made.and_then(|cell| cell.formula.text());
        let same = (number(carried) - number(made)).abs() <= FRAME_TOLERANCE;
        !(follows || same)
    })
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/read/elements/shapes/frame_shows/saved_bend/tests.rs"]
mod tests;
