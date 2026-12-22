//! The legs of the connector selected: the handle at the middle of each leg of a right-angle route, and the drag that moves a leg.
//!
//! The rules are `docs/commands/connectors.md`, "The window's connector path handles", "Edit a connector
//! path by hand", and the selection look's R30 (the handle is [`select::BEND`], the token `bend_handle`). A
//! handle stands at the middle of each leg of a route of right angles the engine can edit (`draw::connector_path`); a leg shorter than
//! `select::BEND_LEG` points has none, and a straight or a curved connector has none. **The drag is a leg's**, across it only, and lands
//! where the engine's snap puts the middle of the leg (`snapping.rs`, `snap_leg`); the preview is the route the engine will
//! write (`draw::moved_route`), and the release is one `connector.edit_path`. Shift with an arrow key moves a leg by one screen point
//! (`Legs::nudge_target`, `DiacraftApp::nudge_leg`).

use diacraft_engine::draw::{connector_path, connector_reroute, leg_subject, moved_route};
use egui::{Painter, Pos2, Rect, Shape, Stroke, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::edit::drags::gesture::{Gesture, Landing, Mode, NO_CHANGE};
use crate::edit::geom::{self, P};
use crate::edit::scene::Kind;
use crate::edit::{Cx, HANDLE_REACH, Tool, inch};
use crate::window::theme::{Tokens, select};

/// The most handles drawn and offered at once: a file's route can have thousands of legs, and a person takes hold of one of the first few that fit.
const MAX_HANDLES: usize = 256;

/// How near to level two heights are for a leg to be level: the engine's own (`crates/engine/src/draw/route/hand.rs`).
const LEVEL: f64 = 1.0e-9;

/// How far under `select::BEND_LEG` a leg may come on the screen and still have its handle, in points: a leg a quarter inch long (the standoff of a route) is 24 points at 100%
/// and a hair less by the rounding of the rows it is written in, and it should not lose its handle to that.
const LEG_SLACK: f64 = 0.5;

/// What the window reads of the route of the one connector selected, for one revision of the drawing.
pub(in crate::edit) struct Legs {
    /// The drawing's generation, the revision, the page and the connector it was read for.
    key: (u64, u64, u32, u32),
    /// The corners of the route on the page in the page's drawing units, which the engine's functions take, begin first.
    units: Vec<P>,
    /// Drawing units to a paper inch.
    per_inch: f64,
}

/// A handle: which leg it is on, where it is on the page (paper inches) and whether the leg is level.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LegHandle {
    pub leg: usize,
    pub at: P,
    pub level: bool,
}

/// How a leg lands while it is dragged: the line the pointer gives (as it is sent) and the line it comes to, snapped.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::edit) struct LegLanding {
    pub raw: f64,
    pub to: f64,
}

impl Legs {
    pub(in crate::edit) fn connector(&self) -> u32 {
        self.key.3
    }

    /// The corners of the route in paper inches.
    fn points(&self) -> Vec<P> {
        self.units.iter().map(|p| (p.0 / self.per_inch, p.1 / self.per_inch)).collect()
    }

    /// The handles that fit at `scale` screen points to an inch: one at the middle of each leg that is long enough on the screen.
    pub(in crate::edit) fn handles(&self, scale: f64) -> Vec<LegHandle> {
        let mut out = Vec::new();
        for (leg, w) in self.units.windows(2).enumerate().take(MAX_HANDLES) {
            let (a, b) = (w[0], w[1]);
            let at = ((a.0 + b.0) / 2.0 / self.per_inch, (a.1 + b.1) / 2.0 / self.per_inch);
            let long = geom::distance((a.0 / self.per_inch, a.1 / self.per_inch), (b.0 / self.per_inch, b.1 / self.per_inch)) * scale;
            if !(long >= f64::from(select::BEND_LEG) - LEG_SLACK && at.0.is_finite() && at.1.is_finite()) {
                continue;
            }
            out.push(LegHandle { leg, at, level: (a.1 - b.1).abs() < LEVEL });
        }
        out
    }

    /// The handle of the leg a Shift-arrow key moves: of the handles at `scale` whose leg is level (`level`) or upright, the one nearest the middle of the route (the middle of its
    /// first and last corner), the first of two the same distance away. `None` when no leg of that kind has a handle.
    pub(in crate::edit) fn nudge_target(&self, scale: f64, level: bool) -> Option<LegHandle> {
        let (first, last) = (self.units.first()?, self.units.last()?);
        let middle = ((first.0 + last.0) / 2.0 / self.per_inch, (first.1 + last.1) / 2.0 / self.per_inch);
        self.handles(scale)
            .into_iter()
            .filter(|h| h.level == level)
            .map(|h| (geom::distance(h.at, middle), h))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, h)| h)
    }

    /// Where the leg `leg` lies now: its height for a level leg, its place along x for an upright one, in paper inches.
    fn line_of(&self, leg: usize) -> Option<f64> {
        let (a, b) = (self.units.get(leg)?, self.units.get(leg.checked_add(1)?)?);
        Some(if (a.1 - b.1).abs() < LEVEL { a.1 } else { a.0 } / self.per_inch)
    }
}

impl DiacraftApp {
    /// Reads the route of the one connector selected for the revision of `cx`, once for each revision: the Pointer Tool on and no text typed.
    fn legs_refresh(&mut self, cx: &Cx) {
        let id = match self.single() {
            Some(item)
                if item.kind == Kind::Connector && !item.no_obj_handles && self.ui.edit.tool == Tool::Pointer && self.ui.edit.text.is_none() =>
            {
                Some(item.id)
            }
            _ => None,
        };
        let Some(id) = id.filter(|_| self.ui.edit.scene.as_ref().is_some_and(|s| s.page == cx.page)) else {
            self.ui.edit.legs = None;
            return;
        };
        let key = (self.ui.generation, self.session.revision(), cx.page, id);
        if self.ui.edit.legs.as_ref().is_none_or(|l| l.key != key) {
            let per_inch = self.ui.edit.scene.as_ref().map_or(1.0, |s| s.per_inch);
            self.ui.edit.legs = self
                .session
                .document()
                .filter(|doc| !diacraft_engine::draw::pen::is_drawn_line(doc, cx.page, id))
                .and_then(|doc| connector_path(doc, cx.page, id))
                .filter(|path| path.editable)
                .map(|path| Legs { key, units: path.points, per_inch });
        }
    }

    /// Once a frame, with the drawing area: reads the route of the connector selected (when it is the one shape selected, the Pointer Tool is on and no text is being
    /// typed), once for each revision, and tells the frame's elements where the handles are. A drawn line (1-D, no connector) has no legs: its two ends are its handles.
    pub(crate) fn legs_update(&mut self, cx: &Cx) {
        self.legs_refresh(cx);
        let scale = cx.view.scale();
        let hits: Vec<(usize, Rect)> = match &self.ui.edit.legs {
            Some(legs) => legs
                .handles(scale)
                .into_iter()
                .map(|h| (h.leg, Rect::from_center_size(cx.screen_at(h.at), vec2(2.0 * HANDLE_REACH, 2.0 * HANDLE_REACH))))
                .collect(),
            None => Vec::new(),
        };
        for (leg, rect) in hits {
            self.note(format!("connector.leg.{leg}"), rect, true);
        }
    }

    /// Shift with an arrow key `(x, y)` (y up) on the one connector selected: moves the leg the key moves across by one screen point, in one `connector.edit_path` with no snap. -> whether
    /// it was taken: not when the selection is not one connector with handles, when it moves by itself (an end is free: it is nudged as a shape), or when no leg has a handle the key
    /// moves.
    pub(crate) fn nudge_leg(&mut self, page: u32, (x, y): (f64, f64)) -> bool {
        let Some(cx) = self.cx_of(page) else { return false };
        self.ensure_scene(page);
        self.legs_refresh(&cx);
        let Some(item) = self.single() else { return false };
        if item.kind != Kind::Connector || item.moves_by_itself() {
            return false;
        }
        let id = item.id;
        let Some(legs) = self.ui.edit.legs.as_ref().filter(|l| l.connector() == id) else { return false };
        // A level leg goes up and down, an upright one left and right.
        let level = y != 0.0;
        let Some(handle) = legs.nudge_target(cx.view.scale(), level) else { return false };
        let Some(line) = legs.line_of(handle.leg) else { return false };
        let to = line + if level { y } else { x } * cx.reach(1.0);
        if !to.is_finite() {
            return false;
        }
        let params = json!({"id": id, "leg": handle.leg, "to": inch(to), "page": page});
        if self.run_edit("connector.edit_path", &params).is_some() {
            self.keep_preview(page, &[id]);
        }
        true
    }

    /// The handle at the page point `p`, the nearest within reach, if the connector `id` selected has handles.
    fn leg_at(&self, cx: &Cx, id: u32, p: P) -> Option<LegHandle> {
        let legs = self.ui.edit.legs.as_ref().filter(|l| l.connector() == id)?;
        let reach = cx.reach(HANDLE_REACH);
        legs.handles(cx.view.scale())
            .into_iter()
            .map(|h| (geom::distance(h.at, p), h))
            .filter(|(d, _)| *d <= reach)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, h)| h)
    }

    /// A press at `p` on a handle of the connector `id` selected: the drag that moves its leg.
    pub(in crate::edit) fn press_on_leg(&self, cx: &Cx, id: u32, p: P) -> Option<Mode> {
        let handle = self.leg_at(cx, id, p)?;
        let legs = self.ui.edit.legs.as_ref()?;
        Some(Mode::Leg { id, leg: handle.leg, level: handle.level, line: legs.line_of(handle.leg)? })
    }

    /// The cursor over a handle of the connector selected: the two-headed arrow across the leg, the way it goes.
    pub(in crate::edit) fn leg_cursor(&self, cx: &Cx, id: u32, p: P) -> Option<egui::CursorIcon> {
        let handle = self.leg_at(cx, id, p)?;
        Some(if handle.level { egui::CursorIcon::ResizeVertical } else { egui::CursorIcon::ResizeHorizontal })
    }

    /// A leg's landing (`Mode::Leg`): the line the pointer gives, and where the engine's snap puts it (`snap_leg`).
    pub(in crate::edit) fn land_leg(&mut self, cx: &Cx, g: &Gesture, (id, leg, level, line): (u32, usize, bool, f64), out: &mut Landing) {
        let along = if level { g.now.1 - g.origin.1 } else { g.now.0 - g.origin.0 };
        let raw = crate::edit::drags::snapping::sent(line + along);
        let mut to = raw;
        if out.snap {
            let subject = self.ui.edit.legs.as_ref().filter(|l| l.connector() == id).and_then(|l| leg_subject(&l.units, l.per_inch, leg, raw));
            match subject.and_then(|subject| self.snap_leg(cx.page, id, subject, cx.view.scale(), crate::edit::drags::snapping::view_of(cx))) {
                Some((snapped, marks)) => {
                    to = snapped;
                    out.marks = marks;
                }
                None => out.snap = false,
            }
        }
        out.leg = Some(LegLanding { raw, to });
    }

    /// The button came up on a handle: leg `leg` of connector `id` goes to the line the drag landed on, in one `connector.edit_path`. With `snap` the line the pointer gave
    /// is sent and the engine snaps it as the preview did; without (Alt, or a page that was not ready) the line the preview showed. A drag that lands where the leg was sends
    /// nothing.
    pub(in crate::edit) fn finish_leg(&mut self, cx: &Cx, gesture: &Gesture, (id, leg, line): (u32, usize, f64)) {
        let Some(landed) = gesture.landing.leg.filter(|_| gesture.landing.worked_out()) else { return };
        if (landed.to - line).abs() < NO_CHANGE {
            return;
        }
        // (Without `snap` the landing is the pointer's own line, so what is sent is what the preview showed.)
        let mut params = json!({"id": id, "leg": leg, "to": inch(landed.raw), "page": cx.page});
        if let (true, Some(map)) = (gesture.landing.snap, params.as_object_mut()) {
            map.insert("snap".to_owned(), self.snap_param(cx));
        }
        if let Some(answer) = self.run_edit("connector.edit_path", &params) {
            self.noted_snap(&answer);
            self.keep_preview(cx.page, &[id]);
        }
    }

    /// The route the drag in progress would make, in paper inches, and whether the engine would take it. `None` when no leg is dragged.
    fn leg_preview(&self, gesture: &Gesture) -> Option<(Vec<P>, bool)> {
        let Mode::Leg { id, leg, .. } = &gesture.mode else { return None };
        let legs = self.ui.edit.legs.as_ref().filter(|l| l.connector() == *id)?;
        let landed = gesture.landing.leg.filter(|_| gesture.landing.worked_out())?;
        match moved_route(&legs.units, *leg, landed.to * legs.per_inch) {
            Some(units) => Some((units.iter().map(|p| (p.0 / legs.per_inch, p.1 / legs.per_inch)).collect(), true)),
            None => Some((legs.points(), false)),
        }
    }

    /// Paints the handles of the connector selected: a filled blue disc with a white halo at the middle of each leg that fits.
    pub(in crate::edit) fn paint_leg_handles(&self, painter: &Painter, t: &Tokens, cx: &Cx) {
        let Some(legs) = self.ui.edit.legs.as_ref() else { return };
        for h in legs.handles(cx.view.scale()) {
            paint_bend(painter, t, cx.screen_at(h.at));
        }
    }

    /// Paints the drag of a leg: the route it would make, dashed in the edit colour (in the snap's orange where the engine would refuse the place, and then the route as it is), the
    /// handle where the leg goes, and what the snap pulled it to.
    pub(in crate::edit) fn paint_leg_gesture(&self, painter: &Painter, t: &Tokens, cx: &Cx, gesture: &Gesture) {
        let Some((route, taken)) = self.leg_preview(gesture) else { return };
        let points: Vec<Pos2> = route.iter().map(|p| cx.screen_at(*p)).collect();
        if points.len() >= 2 && points.iter().all(|p| p.x.is_finite() && p.y.is_finite()) {
            let colour = if taken { t.edit_line } else { t.snap_mark };
            painter.extend(Shape::dashed_line(
                &points,
                Stroke::new(1.75, colour),
                crate::edit::overlay::paint::DASH,
                crate::edit::overlay::paint::GAP,
            ));
        }
        if let (Mode::Leg { id, leg, .. }, Some(landed)) = (&gesture.mode, gesture.landing.leg)
            && let Some(legs) = self.ui.edit.legs.as_ref().filter(|l| l.connector() == *id)
            && let Some(subject) = leg_subject(&legs.units, legs.per_inch, *leg, landed.to)
        {
            paint_bend(painter, t, cx.screen_at(subject.place));
        }
        crate::edit::overlay::paint::paint_marks(painter, t, cx, &gesture.landing.marks);
    }

    /// What `ui.inspect` tells of the legs: the connector selected and its handles, the reroute setting it has, and the drag of a leg in progress. `null` when the
    /// selection has none.
    pub(crate) fn legs_state(&self) -> Value {
        let Some(legs) = self.ui.edit.legs.as_ref() else { return Value::Null };
        let Some(cx) = self.ui.page.and_then(|page| self.cx_of(page)) else { return Value::Null };
        let handles: Vec<Value> =
            legs.handles(cx.view.scale()).iter().map(|h| json!({"leg": h.leg, "level": h.level, "at": [inch_of(h.at.0), inch_of(h.at.1)]})).collect();
        let reroute = self.session.document().and_then(|doc| connector_reroute(doc, cx.page, legs.connector())).map(|mode| mode.word());
        let dragging = self.ui.edit.gesture.as_ref().filter(|g| g.active).and_then(|g| match (&g.mode, g.landing.leg) {
            (Mode::Leg { leg, .. }, Some(landed)) => Some(json!({"leg": leg, "to": inch_of(landed.to), "raw": landed.raw, "snap": g.landing.snap})),
            _ => None,
        });
        json!({"connector": legs.connector(), "handles": handles, "reroute": reroute, "dragging": dragging})
    }

    /// The reroute setting the connectors selected agree on, as a word; `None` when they differ, or nothing selected is a connector.
    pub(crate) fn selected_reroute(&self) -> Option<&'static str> {
        let page = self.ui.edit.selection_page()?;
        let doc = self.session.document()?;
        let mut words = self.ui.edit.selection().iter().filter_map(|id| connector_reroute(doc, page, *id)).map(|mode| mode.word());
        let first = words.next()?;
        words.all(|w| w == first).then_some(first)
    }
}

/// A leg's handle: a filled blue disc with a white halo, `select::BEND` across.
fn paint_bend(painter: &Painter, t: &Tokens, at: Pos2) {
    if at.x.is_finite() && at.y.is_finite() {
        painter.circle_filled(at, select::BEND / 2.0 + select::BEND_HALO, t.handle_fill);
        painter.circle_filled(at, select::BEND / 2.0, t.bend_handle);
    }
}

/// A length in inches rounded to a millionth, as a number a client reads.
fn inch_of(v: f64) -> f64 {
    (v * 1.0e6).round() / 1.0e6
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/edit/connectors/legs/tests.rs"]
mod tests;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../../unit-tests/crates/ui-egui/src/edit/connectors/legs/seams.rs"]
mod seams;
