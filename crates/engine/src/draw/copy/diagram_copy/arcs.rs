//! An elliptical arc of an outline as curves: how near they stay to it, and when the arc's numbers are past use.

use diacraft_geom::kurbo::{Arc, SvgArc};

/// How near its arc the curve of a large arc is, as a part of the arc's radius: nearer takes curves without number.
const ARC_PART: f64 = 1e-9;

/// The arc `given` and the distance its curves are to keep to it: `tolerance`, or a part of the radius where that is more. `None` for an arc with no radius, and for one so large
/// that its numbers are past use; each is drawn straight.
pub(super) fn usable(given: &SvgArc, tolerance: f64) -> Option<(Arc, f64)> {
    let whole = |arc: &Arc| arc.center.is_finite() && arc.radii.is_finite() && arc.start_angle.is_finite() && arc.sweep_angle.is_finite();
    let arc = Arc::from_svg_arc(given).filter(whole)?;
    // The library makes radii too small to span the chord larger, so the part is of the radii the arc has, not of those given.
    let tolerance = tolerance.max(arc.radii.x.max(arc.radii.y) * ARC_PART);
    Some((arc, tolerance))
}
