//! The cells of a carried frame that the markup's frame makes stale.

use diacraft_doc::{Sheet, Value};

use super::{END_CELLS, FRAME_TOLERANCE, PIN_CELLS, SIZE_CELLS, carried_place, carried_turn_disagrees, carries_segment, number};
use crate::ext::payload::Tier2;

/// The carried frame cells that the markup's frame says are stale: a size (or, for a line, an end) that is not the markup's. `native` is the sheet the markup gave,
/// with the frame cells as the reader rebuilds them. A line's frame is its ends and its `Width` is not compared (see [`END_CELLS`]).
pub(super) fn stale_pose(t: &Tier2, native: &Sheet) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    let one_d = native.cells.contains_key("BeginX");
    // A segment written as the outline it draws carries its whole frame over the box of a polyline, which the size cells would be compared with: it is judged as a whole ([`segment_stale`]).
    if !one_d && carries_segment(t) {
        return out;
    }
    // **A 3-D scene DiaCraft turned** is written in the box LibreOffice fits it into, not in its frame (`write::elements::shapes::objects::scene_turn`): the frame rides in the style beside the turn, which the markup does
    // not say, and is not the box's. (A scene another program moved or resized keeps the frame DiaCraft's data holds, a known limit.)
    if !one_d && crate::read::is_scene(native) && carried_turn_disagrees(t, native) {
        return out;
    }
    // The markup says the length of a side the model has below 0.
    let length = |v: f64| if one_d { v } else { v.abs() };
    for name in if one_d { END_CELLS.as_slice() } else { SIZE_CELLS.as_slice() } {
        let name = *name;
        if let (Some(carried), Some(now)) = (number(t.cells.get(name)), number(native.cells.get(name)))
            && (length(carried) - now).abs() > FRAME_TOLERANCE
        {
            out.push(name);
        }
    }
    out
}

/// **The place of the pin that a formula of the size gives follows the size another program gave the shape** (`Height*1` of a shape made three times as high): the pin is worked out with that place
/// ([`super::derive_pins`]), and a shape is drawn by the values of its cells, so the cell takes the value too. A place that is the size's already keeps the number it holds, to the last digit. A line, a segment
/// and a shape whose carried turn is not the markup's are left as they are, as their pins are.
pub(super) fn refresh_places(t: &mut Tier2, native: &Sheet) {
    if native.cells.contains_key("BeginX") || carries_segment(t) || carried_turn_disagrees(t, native) {
        return;
    }
    for (_, place, size_name) in PIN_CELLS {
        let Some(size) = number(native.cells.get(size_name)) else { continue };
        let backward = number(t.cells.get(size_name)).is_some_and(|side| side < 0.0);
        let Some(now) = carried_place(t, place, Some(size), size_name).map(|at| if backward { at - size } else { at }) else { continue };
        let held = number(t.cells.get(place));
        if held.is_some_and(|held| (held - now).abs() > FRAME_TOLERANCE)
            && let Some(value) = Value::from_number(now)
            && let Some(cell) = t.cells.get_mut(place)
        {
            cell.value = Some(value);
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/ext/tier3/stale_pose/tests.rs"]
mod tests;
