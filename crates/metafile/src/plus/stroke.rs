//! The stroke of an EMF+ pen: its width, its caps and its dashes. An entry of a pen's pattern is the whole dash with its caps,
//! so a round dash cap lies inside it.

use crate::model::{Cap, Stroke};
use crate::plus::{Pen, Plus};
use crate::xf::Xf;

/// A mark no longer than the line's width is a dot, kept above 0 by this share of the width: no picture shows it.
const DOT: f64 = 1.0e-3;

/// The stroke of a pen through `xf`: 1 of its width is `unit` world units, a width of 0 is one pixel, and dashes are in widths of the
/// pen. A dashed line's ends take its dash cap: flat dashes are flat at the line's two ends too, and a round dash cap lies inside its entry.
/// A line with no dashes keeps the pen's ends.
pub(super) fn stroke_of(pen: &Pen, xf: &Xf, unit: f64) -> Option<Stroke> {
    let paint = Plus::paint(&pen.brush, xf)?;
    let width = if pen.width <= 0.0 { 1.0 } else { pen.width * unit * xf.mean_scale() };
    if !width.is_finite() {
        return None;
    }
    let unit = width.max(1.0);
    let dashes: Vec<f64> = pen.dashes.iter().map(|d| d * unit).collect();
    let dashes = if dashes.iter().all(|d| d.is_finite() && *d > 0.0) { dashes } else { Vec::new() };
    let offset = pen.dash_offset * unit;
    let inside = !dashes.is_empty() && pen.round_dashes;
    let (cap, dashes, offset) = match (dashes.is_empty(), inside) {
        (true, _) => (pen.cap, dashes, offset),
        (false, false) => (Cap::Butt, dashes, offset),
        (false, true) => {
            let (dashes, offset) = inside_caps(dashes, offset, width);
            (Cap::Round, dashes, offset)
        }
    };
    Some(Stroke { paint, width, cap, join: pen.join, miter_limit: pen.miter.max(1.0), dashes, dash_offset: offset, dash_caps_inside: inside })
}

/// The `dashes` (frame units: mark, gap, mark and so on) of a pen whose round dash cap lies inside each mark, as a line of round caps `width`
/// wide draws them. A round cap adds half the width beyond each end of a mark, so each mark is a width shorter and the gap after it as much
/// longer, and the pattern begins half a width later, where the first mark's cap begins. An odd pattern is written twice over, so that marks
/// and gaps pair up.
fn inside_caps(mut dashes: Vec<f64>, offset: f64, width: f64) -> (Vec<f64>, f64) {
    if dashes.len() % 2 == 1 {
        dashes.extend_from_within(..);
    }
    let width = width.max(0.0);
    for [mark, gap] in dashes.as_chunks_mut::<2>().0 {
        let shorter = (*mark - width).max(mark.min(width * DOT));
        *gap += *mark - shorter;
        *mark = shorter;
    }
    let period: f64 = dashes.iter().sum();
    let later = (offset - width / 2.0).rem_euclid(period);
    (dashes, if later.is_finite() { later } else { 0.0 })
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/metafile/src/plus/stroke/tests.rs"]
mod tests;
