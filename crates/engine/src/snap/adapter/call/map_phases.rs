//! The phases of turning a snap answer into hits, holds and marks.

use craft_snap as cs;

use super::super::super::{Anchor, Axis, Glue, Hit, Query, Snapped, Subject, Target};
use super::super::{Rect, page_axis, target_of};
use super::{Call, along, anchor_at, anchor_of, other, own_hit, subject_rect};

impl Call<'_> {
    /// A resize of a shape with a frame of its own is told in its own axes.
    pub(super) fn map_turned_resize(&self, query: &Query<'_>, res: &cs::Snapped, out: &mut Snapped) -> bool {
        if matches!(query.subject, Subject::Edges(..)) && self.subject_frame().is_some() {
            self.map_turned_edges(query, res, out);
            return true;
        }
        false
    }

    /// How far the subject moved on an axis; for a resize the movement of each side, from the box it comes to.
    pub(super) fn map_hits(&self, query: &Query<'_>, res: &cs::Snapped, gluing: bool, out: &mut Snapped) -> (f64, f64) {
        let mut dx = 0.0;
        let mut dy = 0.0;
        for h in &res.hits {
            let Some(target) = target_of(h.kind) else { continue };
            if target == Target::Size {
                // Told below, from its mark: the library's hit says which side was pulled and what it matched, not which of the width and the height.
                continue;
            }
            let anchor = anchor_of(h.side, &query.subject);
            if h.direction.is_some() {
                if let Some((axis, d)) = self.line_hit(query, res, h, target, anchor, out) {
                    match axis {
                        Axis::X => dx = d,
                        Axis::Y => dy = d,
                    }
                }
            } else if let Some((x, y)) = place_hit(res, h, target, gluing, out) {
                dx = x;
                dy = y;
            }
        }
        (dx, dy)
    }

    fn line_hit(&self, query: &Query<'_>, res: &cs::Snapped, h: &cs::Hit, target: Target, anchor: Anchor, out: &mut Snapped) -> Option<(Axis, f64)> {
        let direction = h.direction?;
        let Some(axis) = page_axis(direction) else {
            // A line along no page axis: a side of the turned subject's own, lined up with the like side of a shape turned alike or with a slanted guide parallel to it.
            if let Some(frame) = self.subject_frame() {
                out.hits.push(own_hit(target, h, direction, &frame, res, &query.subject));
            }
            return None;
        };
        let d = finite(moved_by(&query.subject, res, axis, anchor));
        let line = anchor_at(&query.subject, axis, anchor) + d;
        let mut hit = Hit {
            target,
            axis: Some(axis),
            normal: None,
            line,
            at: None,
            anchor,
            shape: h.id.and_then(|i| u32::try_from(i.0).ok()),
            point: None,
            span: None,
            gap: None,
            extension: None,
        };
        self.mark_hit(query, res, target, axis, d, &mut hit);
        out.hits.push(hit);
        Some((axis, d))
    }

    fn mark_hit(&self, query: &Query<'_>, res: &cs::Snapped, target: Target, axis: Axis, d: f64, hit: &mut Hit) {
        let (doc, page, policy) = (self.doc, self.page, self.policy);
        let region = subject_rect(&query.subject);
        match target {
            Target::Alignment => {
                // How far the line reaches along its own length: the subject's extent across, as it was dragged, and the shape's.
                let mine = along(&region, other(axis));
                let theirs = hit.shape.and_then(|n| page.shapes(doc).find(n)).map(|i| along(&i.bbox, other(axis)));
                hit.span = theirs.map(|t| (mine.0.min(t.0), mine.1.max(t.1)));
                // The adoption's line mark runs from the box to the nearest shape on the line, which may not be the shape that pulled.
                if policy.line_span != cs::LineSpan::Every
                    && let Some(span) = res.marks.iter().find_map(|m| match m {
                        cs::Mark::Line { direction, offset, segment, hit: true, .. }
                            if page_axis(*direction) == Some(axis) && (*offset - hit.line).abs() <= 1.0e-9 * hit.line.abs().max(1.0) =>
                        {
                            let (a, b) = match axis {
                                Axis::X => (segment.p0.y, segment.p1.y),
                                Axis::Y => (segment.p0.x, segment.p1.x),
                            };
                            Some((a.min(b), a.max(b)))
                        }
                        _ => None,
                    })
                {
                    hit.span = Some(span);
                }
            }
            Target::Spacing => {
                let mid = (along(&region, axis).0 + along(&region, axis).1) / 2.0;
                hit.line = mid + d;
                hit.anchor = Anchor::Middle;
                let gap = res.marks.iter().find_map(|m| match m {
                    cs::Mark::Gap { direction, segment, value, subject: true, hit: true, .. } if page_axis(*direction) == Some(axis) => {
                        let (a, b) = match axis {
                            Axis::X => (segment.p0.x, segment.p1.x),
                            Axis::Y => (segment.p0.y, segment.p1.y),
                        };
                        Some((a.min(b), a.max(b), *value))
                    }
                    _ => None,
                });
                if let Some((a, b, value)) = gap {
                    hit.span = Some((a, b));
                    hit.gap = Some(value);
                }
            }
            _ => {}
        }
    }

    /// A size match: for each width or height the box was pulled to, the side that moved is the one the resize moves on that axis (one, on each axis, in a query).
    pub(super) fn map_sizes(&self, query: &Query<'_>, res: &cs::Snapped, out: &mut Snapped, dx: &mut f64, dy: &mut f64) {
        let Subject::Edges(r, e) = query.subject else { return };
        let after = res.frame.map(|f| f.bounds());
        for m in &res.marks {
            let cs::Mark::Size { value, side, matched, hit: true, .. } = m else { continue };
            let axis = if (side.p0.y - side.p1.y).abs() <= (side.p0.x - side.p1.x).abs() { Axis::X } else { Axis::Y };
            // The side that moved on that axis; and when both sides of it move or neither (a resize that keeps the proportions grows the other axis about its middle), the
            // middle of the box, which is what the length was matched about.
            let sides = match axis {
                Axis::X => (e.left, e.right),
                Axis::Y => (e.bottom, e.top),
            };
            let anchor = match sides {
                (true, false) => Anchor::Low,
                (false, true) => Anchor::High,
                _ => Anchor::Middle,
            };
            let d = match (anchor, after) {
                (Anchor::Middle, Some(f)) => {
                    let (now, then) = (along(&r, axis), along(&Rect { x0: f.x0, y0: f.y0, x1: f.x1, y1: f.y1 }, axis));
                    finite((then.0 + then.1) / 2.0 - (now.0 + now.1) / 2.0)
                }
                (Anchor::Middle, None) => 0.0,
                _ => finite(moved_by(&query.subject, res, axis, anchor)),
            };
            let line = anchor_at(&query.subject, axis, anchor) + d;
            out.hits.push(Hit {
                target: Target::Size,
                axis: Some(axis),
                normal: None,
                line,
                at: None,
                anchor,
                shape: matched.and_then(|(id, _)| u32::try_from(id.0).ok()),
                point: None,
                span: None,
                gap: Some(*value),
                extension: None,
            });
            match axis {
                Axis::X => *dx = d,
                Axis::Y => *dy = d,
            }
        }
    }

    /// A turned subject is moved by the library's correction, which a line along one of its own sides makes along that line's normal: both numbers are the move.
    pub(super) fn map_turned_delta(&self, res: &cs::Snapped, dx: &mut f64, dy: &mut f64) {
        if self.subject_frame().is_some() {
            (*dx, *dy) = (finite(res.delta.x), finite(res.delta.y));
        }
    }
}

fn place_hit(res: &cs::Snapped, h: &cs::Hit, target: Target, gluing: bool, out: &mut Snapped) -> Option<(f64, f64)> {
    // A place: it pulled both axes at once.
    let at = res.marks.iter().find_map(|m| match m {
        cs::Mark::Place { at, kind, id, number, hit: true } if *kind == h.kind && *id == h.id && *number == h.number => Some(*at),
        _ => None,
    })?;
    let dx = finite(res.delta.x);
    let dy = finite(res.delta.y);
    let shape = h.id.and_then(|i| u32::try_from(i.0).ok());
    let point = h.number.filter(|_| target == Target::ConnectionPoint);
    out.hits.push(Hit {
        target,
        axis: None,
        normal: None,
        line: at.x,
        at: Some((at.x, at.y)),
        anchor: Anchor::Point,
        shape,
        point,
        span: None,
        gap: None,
        extension: None,
    });
    if gluing {
        out.glue = match target {
            Target::ConnectionPoint => shape.zip(point).map(|(shape, point)| Glue::ConnectionPoint { shape, point }),
            Target::Vertex => shape.map(|shape| Glue::Vertex { shape }),
            Target::Handle => shape.map(|shape| Glue::Handle { shape }),
            Target::Outline => shape.map(|shape| Glue::Outline { shape }),
            _ => None,
        };
    }
    Some((dx, dy))
}

fn finite(v: f64) -> f64 {
    if v.is_finite() { v } else { 0.0 }
}

fn moved_by(subject: &Subject, res: &cs::Snapped, axis: Axis, anchor: Anchor) -> f64 {
    let after = res.frame.map(|f| f.bounds());
    match (subject, after) {
        (Subject::Edges(r, _), Some(f)) => match (axis, anchor) {
            (Axis::X, Anchor::Low) => f.x0 - r.x0,
            (Axis::X, _) => f.x1 - r.x1,
            (Axis::Y, Anchor::Low) => f.y0 - r.y0,
            (Axis::Y, _) => f.y1 - r.y1,
        },
        _ => match axis {
            Axis::X => res.delta.x,
            Axis::Y => res.delta.y,
        },
    }
}
