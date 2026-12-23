//! Places the floating ends of a right-angle connector, and gives the bends that are its route where they are draw.io's.

use super::super::{Builder, End, Glue, Other, Page, Placing, Spec, Tgt, Which, side_axis, sides};
use super::{IN_LINE, RightAngle, Terminal, aim, boxes, middle, segments};
use crate::error::DrawioError;
use crate::model::connectors::ends::{BOTH, Conn, EAST, WEST};
use crate::model::connectors::route::Axis;
use crate::read::geom::Pt;
use crate::report::{Reading, Unit};

impl Builder {
    /// Places every floating end of the right-angle connector `conn` of the kind `kind`: on a side of its shape, or on the bend next to it. The answer is the bends that are the route
    /// in place of the waypoints: of a connector with a middle leg that has waypoints.
    pub(in crate::model::connectors::ends) fn place_right_angle(
        &mut self,
        reading: &mut Reading<'_>,
        page: &mut Page,
        pair: &[Spec<'_>; 2],
        conn: &Conn<'_>,
        kind: RightAngle,
        st: &mut Placing,
    ) -> Result<Option<Vec<Pt>>, DrawioError> {
        let [first, second] = pair;
        let mut route = None;
        let terminals = [terminal(first, conn, Which::Source, st, second), terminal(second, conn, Which::Target, st, first)];
        let [source, target] = &terminals;
        match kind {
            RightAngle::Boxes => {
                let allowed = [first, second].map(|s| if s.fixed.is_none() { s.sides } else { 0 });
                let taken = boxes::sides(source, target, allowed);
                for (w, side) in BOTH.into_iter().zip(taken) {
                    self.place_on_side(reading, page, pair, w, (side, false), st)?;
                }
            }
            RightAngle::EntityRelation => {
                for w in BOTH {
                    let (Some(spec), Some(far)) = (pair.get(w.index()), pair.get(w.other().index())) else { continue };
                    let Some(tgt) = spec.tgt.as_ref() else { continue };
                    let other = Other::new(far, st.end(w.other()), st.anchor(w.other()));
                    let side = sides::entity_relation(w, spec, tgt, &other);
                    self.place_on_side(reading, page, pair, w, (side, true), st)?;
                }
            }
            RightAngle::Segments => {
                reading.charge(Unit::ModelItems, 4u64.saturating_mul(u64::try_from(conn.mids.len().saturating_add(2)).unwrap_or(u64::MAX)))?;
                let bends = segments::bends(source, target, conn.mids);
                Self::place_on_bends(reading, pair, &terminals, &bends, st)?;
            }
            RightAngle::Middle { top_to_bottom, overruled } => {
                reading.charge(Unit::ModelItems, 8)?;
                let bends = middle::bends(source, target, conn.mids.first().copied(), top_to_bottom, overruled);
                Self::place_on_bends(reading, pair, &terminals, &bends, st)?;
                route = (!conn.mids.is_empty()).then_some(bends);
            }
        }
        Ok(route)
    }

    /// The floating end `w`, on the side `side` of its shape, in line with its centre, or level with its routing centre when `routed`: by point glue when a `portConstraint` holds it,
    /// so that it stays on that side.
    fn place_on_side(
        &mut self,
        reading: &mut Reading<'_>,
        page: &mut Page,
        pair: &[Spec<'_>; 2],
        w: Which,
        (side, routed): (u8, bool),
        st: &mut Placing,
    ) -> Result<(), DrawioError> {
        let Some(spec) = pair.get(w.index()) else { return Ok(()) };
        let Some(tgt) = spec.tgt.as_ref().filter(|_| spec.fixed.is_none()) else { return Ok(()) };
        let outline = tgt.outline();
        reading.charge(Unit::ModelItems, 8u64.saturating_add(u64::try_from(outline.size()).unwrap_or(u64::MAX)))?;
        let local = sides::point(tgt, &outline, side, if routed { tgt.routing_centre() } else { tgt.xf.centre });
        let mut end = if spec.sides == 0 {
            End { at: tgt.xf.to_page(local), glue: Glue::Whole(tgt.id), axis: Some(side_axis(tgt, local)), placed: true }
        } else {
            self.glue_at(reading, page, tgt, local)?
        };
        // At a corner of the box the end is still on the side it was given, so its leg leaves across it.
        if routed {
            end.axis = Some(if side == EAST || side == WEST { Axis::Level } else { Axis::Upright });
        }
        st.set(w, Some(end), Some(end.at));
        Ok(())
    }

    /// The floating ends on the bends next to them: with no bend the target aims at the source, and the source at the target's end.
    fn place_on_bends(
        reading: &mut Reading<'_>,
        pair: &[Spec<'_>; 2],
        terminals: &[Terminal<'_, '_>; 2],
        bends: &[Pt],
        st: &mut Placing,
    ) -> Result<(), DrawioError> {
        let [source, target] = terminals;
        let (from_target, from_source) = match (bends.first(), bends.last()) {
            (Some(&first), Some(&last)) => (Some(first), last),
            _ => (None, source.routing_centre()),
        };
        Self::place_at_bend(reading, pair, Which::Target, from_source, st)?;
        let toward = from_target.or_else(|| st.end(Which::Target).map(|e| e.at)).unwrap_or_else(|| target.routing_centre());
        Self::place_at_bend(reading, pair, Which::Source, toward, st)
    }

    /// The floating end `w` aiming at `toward`, glued to the whole of its shape, with the axis of the leg that meets it.
    fn place_at_bend(reading: &mut Reading<'_>, pair: &[Spec<'_>; 2], w: Which, toward: Pt, st: &mut Placing) -> Result<(), DrawioError> {
        let Some(spec) = pair.get(w.index()) else { return Ok(()) };
        let Some(tgt) = spec.tgt.as_ref().filter(|_| st.end(w).is_none()) else { return Ok(()) };
        let outline = tgt.outline();
        reading.charge(Unit::ModelItems, 8u64.saturating_add(u64::try_from(outline.size()).unwrap_or(u64::MAX).saturating_mul(2)))?;
        let local = aim::end(tgt, &outline, toward);
        let at = tgt.xf.to_page(local);
        let axis = if (at.y - toward.y).abs() < IN_LINE {
            Axis::Level
        } else if (at.x - toward.x).abs() < IN_LINE {
            Axis::Upright
        } else {
            side_axis(tgt, local)
        };
        let anchor = st.anchor(w);
        st.set(w, Some(End { at, glue: Glue::Whole(tgt.id), axis: Some(axis), placed: true }), anchor);
        Ok(())
    }
}

/// What the end `w` of `spec` is to the bends: the floating shape, else the place it was given, else the next point of the route or where the other end is.
fn terminal<'s, 'a>(spec: &'s Spec<'a>, conn: &Conn<'_>, w: Which, st: &Placing, other: &Spec<'a>) -> Terminal<'s, 'a> {
    let tgt: Option<&Tgt<'a>> = spec.tgt.as_ref();
    let floating = tgt.is_some() && spec.fixed.is_none() && st.end(w).is_none();
    let at = st
        .end(w)
        .map(|e| e.at)
        .or_else(|| tgt.map(|t| t.xf.centre))
        .or(spec.point)
        .or_else(|| conn.way_ref(w))
        .or_else(|| other.tgt.as_ref().map(|t| t.xf.centre))
        .or(other.point)
        .unwrap_or_default();
    Terminal { tgt, floating, at }
}
