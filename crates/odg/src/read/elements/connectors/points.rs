//! The point helpers of a glue point: the outline extent's page coordinates and the held element of a row.

use std::sync::Arc;

use diacraft_doc::{RawAttrs, Row};

use super::{Boxed, Linear, Place};
use crate::error::OdgError;
use crate::read::Reader;
use crate::read::cost;
use crate::read::values::names::{Attrs, Ns};

pub(super) fn on_page(place: Place, flip: (bool, bool), p: (f64, f64)) -> (Linear, Linear) {
    // A point of the outline (shares) about the pin, on the page, as sums of the size.
    let (s, c) = place.sin_cos();
    let (fx, fy) = (if flip.0 { -1.0 } else { 1.0 }, if flip.1 { -1.0 } else { 1.0 });
    let (x, y) = (Linear { w: (p.0 - 0.5) * fx, ..Linear::ZERO }, Linear { h: (p.1 - 0.5) * fy, ..Linear::ZERO });
    (x.times(c).plus(y.times(-s)), x.times(s).plus(y.times(c)))
}

pub(super) fn values(place: Place, flip: (bool, bool), size: (f64, f64), p: (f64, f64)) -> (f64, f64) {
    // The page coordinates of a point (shares), at this size, for the turning points of a curve.
    let (x, y) = on_page(place, flip, p);
    (x.at(size), y.at(size))
}

pub(super) fn take_point(place: Place, flip: (bool, bool), size: (f64, f64), best: &mut Option<[(f64, Linear); 4]>, p: (f64, f64)) {
    let (x, y) = on_page(place, flip, p);
    let (vx, vy) = (x.at(size), y.at(size));
    if !(vx.is_finite() && vy.is_finite()) {
        return;
    }
    let b = best.get_or_insert([(vx, x), (vx, x), (vy, y), (vy, y)]);
    if vx < b[0].0 {
        b[0] = (vx, x);
    }
    if vx > b[1].0 {
        b[1] = (vx, x);
    }
    if vy < b[2].0 {
        b[2] = (vy, y);
    }
    if vy > b[3].0 {
        b[3] = (vy, y);
    }
}

pub(super) fn glue_direction(attrs: &Attrs<'_>, place: Place) -> Option<(f64, f64)> {
    let direction = match attrs.peek(Ns::Draw, "escape-direction") {
        Some("left") => Some((-1.0, 0.0)),
        Some("right") => Some((1.0, 0.0)),
        Some("up") => Some((0.0, 1.0)),
        Some("down") => Some((0.0, -1.0)),
        _ => None,
    };
    // The way out is the page's own direction on a shape whose box LibreOffice measures ([`Place`]): taken back through the turn and the flips. A kind that was not
    // measured keeps it in its own frame.
    direction.map(|d| if place.boxed == Boxed::Own { d } else { place.local_direction(d) })
}

pub(super) fn hold_glue_point(r: &mut Reader<'_>, attrs: &Attrs<'_>, made: &mut Arc<Row>) -> Result<(), OdgError> {
    // The glue point's element, held exactly beside the row it made (Glue): its attributes as written (the escape direction, `draw:align`, a position as a percentage or a
    // length), stamped by the row, whole. The element stays in the shape's kept markup, where the splice writer reads it. Charged before it is made.
    let (items, bytes) = attrs.iter().fold((0usize, 0usize), |(i, b), a| (i.saturating_add(2), b.saturating_add(a.name.len() + a.value.len())));
    r.take_items(cost::EXT_ROW.saturating_add(items))?;
    r.take_bytes(bytes)?;
    if let Some(row) = Arc::get_mut(made) {
        let held = diacraft_doc::Held {
            group: diacraft_doc::HeldGroup::Glue,
            stamp: Some(diacraft_doc::stamp_row(row)),
            attrs: RawAttrs::from_pairs(attrs.iter().map(|a| (a.name, a.value))),
            kept: diacraft_doc::Passthrough::new(),
        };
        row.ext.make_mut().odf.held = Some(held);
    }
    Ok(())
}
