//! The look of a selection: the net a drag from empty page draws, the marks of one shape selected, and the
//! marks of several.
//!
//! The rules are `docs/commands/shapes.md`, "What a selection looks like": the net, one shape's box, eight
//! handles and rotation handle, several shapes' frames and their joint box, a group as one shape, and a
//! connector's ends. **A shape's cells turn marks off**: `NoAlignBox` leaves out the thin line round the
//! shape, `NoObjHandles` its sizing, rotation and end handles. Every colour is a theme token (`theme::Tokens`) and every size is in
//! `theme::select`, in screen points, so the marks keep their size at every zoom. The box of several shapes is the joint box the engine
//! stretches from, grown by `select::BOX_MARGIN`, so what is drawn is what the handles resize (`Mode::ResizeSet`, `Mode::RotateSet`).

use diacraft_engine::draw::left_alone;
use egui::{CornerRadius, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, vec2};

use crate::app::DiacraftApp;
use crate::edit::drags::gesture::{Gesture, Mode, page_cursor, rotation_handle};
use crate::edit::geom::{self, Basis, Handle, P};
use crate::edit::scene::{Item, Kind, Scene};
use crate::edit::{Cx, HANDLE_REACH};
use crate::window::theme::{Tokens, select};

/// How far the arc of the rotation glyph runs, in degrees, and where it starts: round most of a circle, from just right of the top, clockwise on the screen, to just left of
/// it, where the arrowhead is.
const ARC_START: f32 = -60.0;
const ARC_SWEEP: f32 = 285.0;
/// How many straight pieces the arc is cut into, and the arrowhead's length and half-width, in points.
const ARC_PIECES: usize = 24;
const HEAD_LENGTH: f32 = 4.5;
const HEAD_HALF_WIDTH: f32 = 4.0;

/// The distance between the dots of the lasso's trail, and a dot's radius, in screen points ("a thin grey dotted trail"; the dots are still).
const TRAIL_SPACING: f32 = 3.0;
const TRAIL_DOT: f32 = 0.75;

/// The least a side of a joint box may be, in inches, for its handles to work: under a millionth there is nothing to stretch from.
pub(in crate::edit) const MIN_JOINT: f64 = 1.0e-6;

/// Where the marks of a combined box are on the page: the box, its handles that are shown (`geom::visible_handles` at the handle size) and where the rotation handle's
/// glyph is, above the top middle (`None`, and no rotation handle, when every shape of the set is locked against turning). `joint` is the
/// joint box inside it, which the handles stand `margin` inches off.
pub(in crate::edit) struct Combined {
    pub lo: P,
    pub hi: P,
    pub joint: (P, P),
    pub margin: f64,
    pub handles: Vec<(Handle, P)>,
    pub glyph: Option<P>,
}

/// What a press on the combined box of several shapes comes to.
pub(in crate::edit) enum OnBox {
    /// The press is on none of its handles.
    Off,
    /// It is on a handle that has nothing to do (a shape of the set is in a turned group, or the joint box has no size): the press keeps the selection and starts nothing.
    Dead,
    /// It starts this drag.
    Start(Mode),
}

impl Combined {
    pub(in crate::edit) fn of(items: &[&Item], cx: &Cx) -> Option<Combined> {
        let margin = cx.reach(select::BOX_MARGIN);
        let joint = joint_box(items)?;
        let (lo, hi) = combined_box(items, margin)?;
        // With `NoObjHandles` set on every shape of the set, the box round them has no handles either.
        let handles = if items.iter().all(|item| item.no_obj_handles) {
            Vec::new()
        } else {
            geom::visible_handles(lo, hi, cx.view.scale(), f64::from(select::HANDLE)).into_iter().map(|h| (h, h.at(lo, hi))).collect()
        };
        let glyph = items.iter().any(|item| !item.rotate_locked && !item.no_obj_handles).then(|| glyph_of(lo, hi, cx));
        Some(Combined { lo, hi, joint, margin, handles, glyph })
    }

    /// The handle of the box nearest `p` within `reach` inches, with its distance: **none when a stretch would leave every shape alone** (their size locks: the
    /// release would be refused in words), so that a press there is what lies under it.
    fn handle_at(&self, items: &[&Item], p: P, reach: f64) -> Option<(Handle, f64)> {
        if items.iter().all(|item| left_alone(item.kind == Kind::Connector, item.size_locks)) {
            return None;
        }
        self.handles.iter().map(|(handle, at)| (*handle, geom::distance(*at, p))).filter(|(_, d)| *d <= reach).min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// The joint box laid on the page's own axes, the frame a stretch of it works in.
    fn basis(&self) -> Basis {
        let (lo, hi) = self.joint;
        Basis { origin: lo, ex: (1.0, 0.0), ey: (0.0, 1.0), w: hi.0 - lo.0, h: hi.1 - lo.1 }
    }
}

impl DiacraftApp {
    /// The shapes of the selection on the page of `scene`, the primary first.
    pub(in crate::edit) fn selected_items<'a>(&self, scene: &'a Scene) -> Vec<&'a Item> {
        self.ui.edit.selection.iter().filter_map(|id| scene.get(*id)).collect()
    }

    /// What a press at the page point `p` does on the combined box of the shapes selected: a handle stretches them as one, the rotation handle turns them as one about the
    /// middle of their joint box. Handles are looked for before the rotation handle, as a single shape's are. A set with a shape in a turned or flipped group, or whose joint
    /// box has no width or no height, has nothing to start (the engine refuses to carry a place of the page into such a group's frame).
    pub(in crate::edit) fn press_combined(&self, cx: &Cx, p: P) -> OnBox {
        let Some(scene) = self.ui.edit.scene.as_ref() else { return OnBox::Off };
        let items = self.selected_items(scene);
        if items.len() < 2 {
            return OnBox::Off;
        }
        let Some(combined) = Combined::of(&items, cx) else { return OnBox::Off };
        let reach = cx.reach(HANDLE_REACH);
        let handle = combined.handle_at(&items, p, reach).map(|(handle, _)| handle);
        let glyph = combined.glyph.filter(|glyph| geom::distance(*glyph, p) <= reach);
        if handle.is_none() && glyph.is_none() {
            return OnBox::Off;
        }
        let (lo, hi) = combined.joint;
        if items.iter().any(|item| item.in_turned_group) || !((hi.0 - lo.0) > MIN_JOINT && (hi.1 - lo.1) > MIN_JOINT) {
            return OnBox::Dead;
        }
        let ids: Vec<u32> = items.iter().map(|item| item.id).collect();
        match (handle, glyph) {
            (Some(handle), _) => OnBox::Start(Mode::ResizeSet { ids, handle, basis: combined.basis(), margin: combined.margin }),
            (None, Some(grab)) => {
                // The pin of the set is the middle of its joint box until it is dragged (`pin.rs`).
                let pin = self.pin_of_set().unwrap_or(((lo.0 + hi.0) / 2.0, (lo.1 + hi.1) / 2.0));
                OnBox::Start(Mode::RotateSet { ids, pin, grab })
            }
            (None, None) => OnBox::Off,
        }
    }

    /// The pointer over the handles of the combined box of several shapes: the two-headed arrow along a handle's direction, the grabbing hand over the rotation handle.
    pub(in crate::edit) fn combined_cursor(&self, cx: &Cx, p: P) -> Option<egui::CursorIcon> {
        let scene = self.ui.edit.scene.as_ref()?;
        let items = self.selected_items(scene);
        if items.len() < 2 {
            return None;
        }
        let combined = Combined::of(&items, cx)?;
        let reach = cx.reach(HANDLE_REACH);
        if let Some((handle, _)) = combined.handle_at(&items, p, reach) {
            return Some(page_cursor(handle));
        }
        combined.glyph.is_some_and(|glyph| geom::distance(glyph, p) <= reach).then_some(egui::CursorIcon::Grab)
    }
}

/// The places that make a shape's part of the joint box of a selection, as the engine takes them (`shape.resize` with `ids`, `shape.rotate`): the four corners of its box
/// on the page, and for a connector its two ends and nothing else.
pub(in crate::edit) fn joint_points(item: &Item) -> Vec<P> {
    match (item.kind, item.ends) {
        (Kind::Connector, Some((begin, end))) => vec![begin, end],
        _ => item.corners.to_vec(),
    }
}

/// The joint box of `items`: the smallest box on the page that holds their boxes (a connector counting by its two ends), lower left and upper right. `None` for no item or a
/// box that is not a number.
pub(in crate::edit) fn joint_box(items: &[&Item]) -> Option<(P, P)> {
    let points: Vec<P> = items.iter().flat_map(|item| joint_points(item)).collect();
    geom::bounds_of(&points)
}

/// The box that takes in all of `items`, grown by `margin` inches on every side: lower left and upper right, on the page. `None` for no item or a box that is not a number.
pub(in crate::edit) fn combined_box(items: &[&Item], margin: f64) -> Option<(P, P)> {
    let (lo, hi) = joint_box(items)?;
    let (lo, hi) = ((lo.0 - margin, lo.1 - margin), (hi.0 + margin, hi.1 + margin));
    [lo.0, lo.1, hi.0, hi.1].iter().all(|v| v.is_finite()).then_some((lo, hi))
}

/// Where the rotation handle's glyph of a combined box `lo`, `hi` is on the page: above the middle of its top.
pub(in crate::edit) fn glyph_of(lo: P, hi: P, cx: &Cx) -> P {
    ((lo.0 + hi.0) / 2.0, hi.1 + cx.reach(select::ROTATE_CENTRE))
}

/// The screen points of a shape's four corners, if they are all numbers.
fn screen_corners(cx: &Cx, item: &Item) -> Option<[Pos2; 4]> {
    let points = item.corners.map(|p| cx.screen_at(p));
    points.iter().all(|p| p.x.is_finite() && p.y.is_finite()).then_some(points)
}

/// The place the four points cover if they are the corners of a rectangle with its sides along the screen's.
fn upright(points: &[Pos2]) -> Option<Rect> {
    let r = Rect::from_points(points);
    let near = |a: f32, b: f32| (a - b).abs() < 0.01;
    points.iter().all(|p| (near(p.x, r.min.x) || near(p.x, r.max.x)) && (near(p.y, r.min.y) || near(p.y, r.max.y))).then_some(r)
}

/// A line of `stroke` round a shape's corners: a rectangle (which the painter lays on whole pixels, so that it is crisp) when they are upright, else the turned outline.
fn paint_outline(painter: &Painter, points: [Pos2; 4], stroke: Stroke) {
    match upright(&points) {
        Some(rect) => {
            painter.rect_stroke(rect, CornerRadius::ZERO, stroke, StrokeKind::Middle);
        }
        None => {
            painter.add(Shape::closed_line(points.to_vec(), stroke));
        }
    }
}

/// The net of a drag from empty page, from the press to the pointer: the veil, over the picture of the shapes and whatever the editing layer painted, and its outline.
/// The pointer's own crosshair is the window's cursor (`canvas_cursor`).
pub(in crate::edit) fn paint_net(painter: &Painter, t: &Tokens, cx: &Cx, gesture: &Gesture) {
    let (lo, hi) = geom::ordered(gesture.origin, gesture.now);
    let rect = Rect::from_two_pos(cx.screen_at(lo), cx.screen_at(hi));
    if !(rect.min.x.is_finite() && rect.min.y.is_finite() && rect.max.x.is_finite() && rect.max.y.is_finite()) {
        return;
    }
    painter.rect(rect, CornerRadius::ZERO, t.net_fill, Stroke::new(select::NET_LINE, t.net_line), StrokeKind::Inside);
}

/// The trail the Lasso Select tool's pointer leaves, from the press to where it is: a thin dotted line in the net's outline grey. It is not closed (the loop closes itself when
/// the button comes up), and nothing moves in it: every dot stays where it was put.
pub(in crate::edit) fn paint_trail(painter: &Painter, t: &Tokens, cx: &Cx, trail: &[P]) {
    let line: Vec<Pos2> = trail.iter().map(|p| cx.screen_at(*p)).filter(|p| p.x.is_finite() && p.y.is_finite()).collect();
    if line.len() >= 2 {
        painter.extend(Shape::dotted_line(&line, t.net_line, TRAIL_SPACING, TRAIL_DOT));
    }
}

/// The marks of the shapes `items` (the selection, **the primary first**), on the page `cx`: with `handles` off (a drag is on, the Text Block tool shows its own) the
/// frames and the box only.
pub(in crate::edit) fn paint_selection(painter: &Painter, t: &Tokens, cx: &Cx, items: &[&Item], handles: bool) {
    match items {
        [] => {}
        [item] => paint_single(painter, t, cx, item, handles),
        several => paint_several(painter, t, cx, several, handles),
    }
}

/// One shape: no frame and no primary mark; the box on its own box, the eight handles and the rotation handle. A connector has its two ends.
fn paint_single(painter: &Painter, t: &Tokens, cx: &Cx, item: &Item, handles: bool) {
    if item.kind == Kind::Connector {
        if handles && !item.no_obj_handles {
            paint_ends(painter, t, cx, item);
        }
        return;
    }
    let Some(corners) = screen_corners(cx, item) else { return };
    if !item.no_align_box {
        paint_outline(painter, corners, Stroke::new(select::BOX_LINE, t.select_box));
    }
    // The sizing handles go by `resizable`: a shape locked against turning keeps them and loses the rotation handle alone.
    if !handles || !item.resizable() || item.no_obj_handles {
        return;
    }
    // The eight handles sit on the shape's own box where its turn and its flips carry it.
    let mut north = false;
    if let Some(basis) = item.basis() {
        let (lo, hi) = basis.local_box();
        for handle in geom::visible_handles(lo, hi, cx.view.scale(), f64::from(select::HANDLE)) {
            north |= handle == Handle::North;
            paint_handle(painter, t, cx.screen_at(basis.to_page(handle.at(lo, hi))));
        }
    }
    if let Some((top, glyph)) = rotation_handle(item, cx) {
        paint_rotation(painter, t, cx.screen_at(top), cx.screen_at(glyph), north);
    }
}

/// Several shapes: a frame on each (the primary's twice as thick, drawn last so that it lies over the others), and with `handles` the one box round them all.
fn paint_several(painter: &Painter, t: &Tokens, cx: &Cx, items: &[&Item], handles: bool) {
    for (n, item) in items.iter().enumerate().rev() {
        paint_member(painter, t, cx, item, if n == 0 { select::FRAME_PRIMARY } else { select::FRAME });
    }
    if !handles {
        return;
    }
    let Some(combined) = Combined::of(items, cx) else { return };
    let corners = [(combined.lo.0, combined.lo.1), (combined.hi.0, combined.lo.1), (combined.hi.0, combined.hi.1), (combined.lo.0, combined.hi.1)]
        .map(|p| cx.screen_at(p));
    if corners.iter().any(|p| !(p.x.is_finite() && p.y.is_finite())) {
        return;
    }
    paint_outline(painter, corners, Stroke::new(select::BOX_LINE, t.select_box));
    let mut north = false;
    for (handle, at) in &combined.handles {
        north |= *handle == Handle::North;
        paint_handle(painter, t, cx.screen_at(*at));
    }
    if let Some(glyph) = combined.glyph {
        let top = ((combined.lo.0 + combined.hi.0) / 2.0, combined.hi.1);
        paint_rotation(painter, t, cx.screen_at(top), cx.screen_at(glyph), north);
    }
}

/// The frame of a member of several shapes: its own box, `width` points thick, with no fill; a connector's path drawn again in the same colour.
fn paint_member(painter: &Painter, t: &Tokens, cx: &Cx, item: &Item, width: f32) {
    let stroke = Stroke::new(width, t.select_frame);
    if item.kind == Kind::Connector {
        for path in &item.outline {
            let points: Vec<Pos2> = path.iter().map(|p| cx.screen_at(*p)).collect();
            if points.len() >= 2 && points.iter().all(|p| p.x.is_finite() && p.y.is_finite()) {
                painter.add(Shape::line(points, stroke));
            }
        }
        return;
    }
    if let Some(corners) = screen_corners(cx, item).filter(|_| !item.no_align_box) {
        paint_outline(painter, corners, stroke);
    }
}

/// A selection handle: a circle filled white, with a ring of the box's grey, `select::HANDLE` across all told.
fn paint_handle(painter: &Painter, t: &Tokens, at: Pos2) {
    if at.x.is_finite() && at.y.is_finite() {
        painter.circle(at, (select::HANDLE - select::HANDLE_RING) / 2.0, t.handle_fill, Stroke::new(select::HANDLE_RING, t.select_box));
    }
}

/// The rotation handle: a circular arrow (most of a ring with an arrowhead) centred on `glyph`, on a stem that leaves the box line at `top` (the top middle handle's edge when
/// that handle is shown, `handle`) and ends at the ring.
fn paint_rotation(painter: &Painter, t: &Tokens, top: Pos2, glyph: Pos2, handle: bool) {
    let way = glyph - top;
    let length = way.length();
    if !(length.is_finite() && length > 0.5) {
        return;
    }
    let up = way / length;
    let (from, to) = (top + up * if handle { select::HANDLE / 2.0 } else { 0.0 }, glyph - up * (select::ROTATE_GLYPH / 2.0));
    painter.line_segment([from, to], Stroke::new(select::ROTATE_STEM, t.select_box));
    // The arc is drawn turned with the stem, so that the glyph of a turned shape is turned with it and its arrowhead stays by the stem.
    let turn = up.y.atan2(up.x) + std::f32::consts::FRAC_PI_2;
    let radius = (select::ROTATE_GLYPH - select::ROTATE_RING) / 2.0;
    let at = |degrees: f32| {
        let angle = degrees.to_radians() + turn;
        glyph + vec2(angle.cos(), angle.sin()) * radius
    };
    let arc: Vec<Pos2> = (0..=ARC_PIECES).map(|i| at(ARC_START + ARC_SWEEP * i as f32 / ARC_PIECES as f32)).collect();
    painter.add(Shape::line(arc, Stroke::new(select::ROTATE_RING, t.select_box)));
    // The head at the end of the arc, pointing along it.
    let end = ARC_START + ARC_SWEEP;
    let tip_at = at(end);
    let angle = end.to_radians() + turn;
    let (outward, along) = (vec2(angle.cos(), angle.sin()), vec2(-angle.sin(), angle.cos()));
    painter.add(Shape::convex_polygon(
        vec![tip_at + along * HEAD_LENGTH, tip_at - along * 0.5 + outward * HEAD_HALF_WIDTH, tip_at - along * 0.5 - outward * HEAD_HALF_WIDTH],
        t.select_box,
        Stroke::NONE,
    ));
}

/// A connector's two ends: a green disc with a white halo where it is glued, a square where it is free (white with a grey ring at the begin, grey at the end).
fn paint_ends(painter: &Painter, t: &Tokens, cx: &Cx, item: &Item) {
    let Some((begin, end)) = item.ends else { return };
    for (n, (at, glue)) in [(begin, item.glue[0]), (end, item.glue[1])].into_iter().enumerate() {
        let at = cx.screen_at(at);
        if !(at.x.is_finite() && at.y.is_finite()) {
            continue;
        }
        if glue.is_some() {
            painter.circle_filled(at, select::END_DISC / 2.0 + select::END_HALO, t.handle_fill);
            painter.circle_filled(at, select::END_DISC / 2.0, t.glue_on);
        } else {
            let fill = if n == 0 { t.handle_fill } else { t.select_box };
            painter.rect(
                Rect::from_center_size(at, vec2(select::END_SQUARE, select::END_SQUARE)),
                CornerRadius::ZERO,
                fill,
                Stroke::new(select::BOX_LINE, t.select_box),
                StrokeKind::Inside,
            );
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/edit/overlay/select_look/tests.rs"]
mod tests;
