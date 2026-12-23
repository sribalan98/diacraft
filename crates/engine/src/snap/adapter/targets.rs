//! Building the library's target set for a page: its guides and margins, and the shapes that do not move, kept for a query that asks again.

use std::sync::Arc;

use craft_snap as cs;
use diacraft_doc::Document;
use kurbo::{Point, Rect as KRect};

use super::super::index::Item;
use super::{Built, Cached, Policy, SnapPage, axis_of, frame_from, id_of};

fn object_of(item: &Item, policy: Policy) -> (cs::Object, Option<cs::TurnedBox>) {
    let lines = policy.no_line_is_no_target;
    // A turned shape lines up by the box round its paths when it has one (row 14), else by the box round its corners.
    let bounds = match item.path_box.filter(|_| policy.path_boxes) {
        Some(b) => KRect::new(b.x0, b.y0, b.x1, b.y1),
        None => KRect::new(item.bbox.x0, item.bbox.y0, item.bbox.x1, item.bbox.y1),
    };
    let corner_box = cs::TurnedBox::from_rect(KRect::new(item.bbox.x0, item.bbox.y0, item.bbox.x1, item.bbox.y1));
    let framed = frame_from(&item.corners, item.frame_angle);
    let frame = framed.unwrap_or(corner_box);
    let parts = cs::Parts {
        bounds_lines: item.line || !lines,
        // A shape turned alike offers its own sides; one turned a quarter turn from the page's has the page's lines only, and the library stores them once.
        own_lines: policy.turned_sides && framed.is_some() && (item.line || !lines),
        spacing: true,
        size: item.line || !lines,
        angle: true,
        corners: framed.is_some(),
        side_middles: framed.is_some(),
        detail: true,
    };
    (cs::Object { frame, bounds: Some(bounds), angle: Some(item.angle).filter(|a| a.is_finite()), parts }, framed)
}

/// The targets of `page` without the shapes `moving`: the guides and the margins, and the shapes when `objects` is asked for.
fn build(doc: &Document, page: &SnapPage, moving: &[u32], objects: bool, slanted: bool, policy: Policy) -> Built {
    let mut by_corners_for_cost = 0usize;
    let mut b = cs::TargetsBuilder::new(cs::Limits::default());
    // A target the builder refuses (a number that is not finite, a limit) is counted by it and is no target: ignoring the refusal is right.
    if !page.inhibit {
        for g in &page.guides {
            let _ = b.line(Some(id_of(g.id)), axis_of(g.axis), g.at, None, cs::Kind::Guide);
        }
        // A guide point is a place of the guides' kind: it pulls both axes at once, by the guides' option and strength.
        for p in &page.points {
            let _ = b.point(Some(id_of(p.id)), Point::new(p.at.0, p.at.1), cs::Kind::Guide, 0);
        }
        // A guide along no axis is a line for a subject whose own sides can be parallel to it; its normal is the line's direction turned a quarter, folded by the library.
        if slanted {
            for g in &page.slanted {
                let Some(direction) = cs::Direction::new((g.angle + std::f64::consts::FRAC_PI_2).rem_euclid(std::f64::consts::PI)) else { continue };
                let n = direction.normal();
                let _ = b.line_at(Some(id_of(g.id)), direction, n.x * g.at.0 + n.y * g.at.1, None, cs::Kind::Guide);
            }
        }
        if page.size.0 > 0.0 && page.size.1 > 0.0 {
            let (m, (w, h)) = (page.margins, page.size);
            for at in [m.left, w - m.right] {
                let _ = b.line(None, cs::Axis::X, at, None, cs::Kind::Layout);
            }
            for at in [m.bottom, h - m.top] {
                let _ = b.line(None, cs::Axis::Y, at, None, cs::Kind::Layout);
            }
        }
    }
    let mut no_glue: std::collections::HashSet<u32> = std::collections::HashSet::new();
    if objects {
        // A layer whose Snap box is clear lets nothing snap to its shapes, and a shape on layers that allow it is as any other. A table of too many layers
        // is read as having no such layer: the commands that make layers say so in words. A layer whose Glue box is clear lets no end glue to its shapes.
        let standing = crate::draw::layers::page_standing(doc, page.page).unwrap_or_default();
        let off: std::collections::HashSet<u32> = standing.iter().filter(|(_, st)| st.no_snap).map(|(id, _)| *id).collect();
        no_glue = standing.iter().filter(|(_, st)| st.no_glue).map(|(id, _)| *id).collect();
        let index = page.shapes(doc);
        // A shape that moves takes its members with it, and the groups it is a member of are no target for it (the box of a group is the box of what it holds).
        let held_by = index.groups_of(moving);
        for item in index.items() {
            if index.skipped(item.id, &|id| moving.binary_search(&id).is_ok()) || held_by.contains(&item.id) || off.contains(&item.id) {
                continue;
            }
            let (object, framed) = object_of(item, policy);
            by_corners_for_cost += usize::from(policy.path_boxes && item.path_cut);
            let _ = b.object(id_of(item.id), object);
            if framed.is_none() {
                // Corners that are no rectangle (a shape in a group scaled unevenly and turned): its handles are still its corners.
                let c = &item.corners;
                for (i, p) in c.iter().enumerate() {
                    let _ = b.point(Some(id_of(item.id)), Point::new(p.0, p.1), cs::Kind::Corner, 0);
                    let q = c.get((i + 1) % 4).copied().unwrap_or(*p);
                    let _ = b.point(Some(id_of(item.id)), Point::new((p.0 + q.0) / 2.0, (p.1 + q.1) / 2.0), cs::Kind::SideMiddle, 0);
                }
            }
        }
    }
    Built { targets: Arc::new(b.build()), by_corners_for_cost, no_glue: Arc::new(no_glue) }
}

/// The targets for a query: the page's last build of that kind, with its shapes or without, when it was for the same moving shapes, else a new one (kept).
///
/// **The shapes that move are keyed by the ones the set leaves out**: those in the index, when shapes are read at all (a set with no shapes leaves none out). A shape that is not
/// there (the new shape of a drop, which the page was read without; a guide) changes nothing in the set, and so must not make a set built again: the page the window made ready
/// for a drop's preview, with nothing moving, is the page the command finds.
pub(super) fn targets_for(doc: &Document, page: &SnapPage, moving: &[u32], objects: bool, slanted: bool, policy: Policy) -> Built {
    let mut key = moving.to_vec();
    key.sort_unstable();
    key.dedup();
    if objects {
        let index = page.shapes(doc);
        key.retain(|id| index.find(*id).is_some());
    } else {
        key.clear();
    }
    if let Ok(held) = page.targets.held.lock()
        && let Some(c) = held.get(usize::from(objects)).and_then(Option::as_ref)
        && c.objects == objects
        && c.slanted == slanted
        && c.policy == policy
        && c.moving == key
    {
        return c.built.clone();
    }
    let built = build(doc, page, &key, objects, slanted, policy);
    page.targets.builds.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    super::super::reads::count(|c| c.target_builds += 1);
    if let Ok(mut held) = page.targets.held.lock()
        && let Some(slot) = held.get_mut(usize::from(objects))
    {
        *slot = Some(Cached { moving: key, objects, slanted, policy, built: built.clone() });
    }
    built
}
