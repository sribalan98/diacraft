//! The pin of a selection, shown and dragged on the shape.
//!
//! **It shows** when the pointer, with no button down, comes onto the rotation handle of what is selected, and stays while the pointer is on the handle, on the pin or inside
//! the box, and for half a second after ([`PinState::step`]). **A drag of the pin** moves the pin alone: one shape's lands on the places of its box, then on what a moved point
//! lands on, and is sent as `shape.pin` with the place in the shape's own frame; the pin of several shapes is the centre of their next turns, which the window keeps and no cell
//! holds ([`PinState::set_at`]). The box's nine places are [`FRACTIONS`], in the order of the engine's `Place::ALL`.

use std::time::Duration;

use diacraft_engine::draw::Place;
use egui::{Color32, Painter, Pos2, Stroke, vec2};
use serde_json::json;

use crate::app::DiacraftApp;
use crate::edit::drags::gesture::{Gesture, Landing, Mode, NO_CHANGE, rotation_handle};
use crate::edit::drags::snapping::Mark;
use crate::edit::geom::{self, Basis, P};
use crate::edit::overlay::select_look::{MIN_JOINT, glyph_of, joint_box};
use crate::edit::{Cx, HANDLE_REACH, Tool, inch};
use crate::window::theme::{Tokens, select};

/// How long the pin stays once the pointer has left the handle, the pin and the box.
pub(in crate::edit) const LINGER: Duration = Duration::from_millis(500);

/// How far along a box each of the nine places is, as fractions of its width and of its height, in the order of `Place::ALL`.
const FRACTIONS: [(f64, f64); 9] = [(0.0, 1.0), (0.5, 1.0), (1.0, 1.0), (0.0, 0.5), (0.5, 0.5), (1.0, 0.5), (0.0, 0.0), (0.5, 0.0), (1.0, 0.0)];

/// How near, in inches, a place of the box is to a point for the point to be named by it.
const PLACE_TOLERANCE: f64 = 1.0e-6;

/// Where the pointer is, as the pin sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::edit) enum Zone {
    /// Away from the handle, the pin and the box.
    Away,
    /// Inside the box.
    Inside,
    /// On the rotation handle.
    Handle,
    /// On the pin.
    Pin,
}

/// What the gesture in progress does to the pin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::edit) enum Drag {
    /// No drag.
    None,
    /// A drag of the rotation handle or of the pin: the pin stays.
    Pin,
    /// Any other drag: the pin goes.
    Other,
}

/// A press of this frame: whether it was one at all, and whether a finger made it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::edit) struct Touch {
    pub pressed: bool,
    pub finger: bool,
}

/// Whom the pin is shown for: the drawing, the page and the selection in its order.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Of {
    generation: u64,
    page: u32,
    ids: Vec<u32>,
}

/// What is read of several shapes once for each revision: their joint box on the page, and whether their next turn can be about a pin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::edit) struct Read {
    revision: u64,
    pub joint: (P, P),
    turns: bool,
}

/// The pin of the selection, and whether it shows.
#[derive(Debug, Default)]
pub(in crate::edit) struct PinState {
    of: Option<Of>,
    shown: bool,
    /// When the pointer left the handle, the pin and the box; the pin goes [`LINGER`] after.
    left: Option<Duration>,
    /// Whether a tap on a touch screen keeps the pin until the next tap elsewhere.
    held: bool,
    /// Several shapes: where their next turns are about, once it has been moved from the middle of their joint box. No cell holds it.
    pub set_at: Option<P>,
    pub read: Option<Read>,
}

/// The pin of what is selected, as the window has it this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Spot {
    /// Where the pin is, on the page.
    at: P,
    /// Where the rotation handle's glyph is.
    glyph: P,
    /// The box the pointer is inside: four corners, going round.
    corners: [P; 4],
}

/// Where a pin let go has landed.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::edit) struct Landed {
    /// The place on the page.
    pub at: P,
    /// The place in the one shape's own frame, in inches; none for several shapes.
    pub local: Option<P>,
    /// The one of the nine places of the shape's box it is on, if it is on one.
    pub place: Option<Place>,
}

impl PinState {
    /// Forgets everything: the pin is not shown and the selection it was for is not known.
    pub(in crate::edit) fn reset(&mut self) {
        *self = PinState::default();
    }

    /// Takes the pin away, and keeps what it is for.
    pub(in crate::edit) fn hide(&mut self) {
        self.shown = false;
        self.left = None;
        self.held = false;
    }

    /// Whether the pin is for this selection.
    fn is_for(&self, generation: u64, page: u32, ids: &[u32]) -> bool {
        self.of.as_ref().is_some_and(|of| of.generation == generation && of.page == page && of.ids == ids)
    }

    /// One frame of the pin's showing: `zone` is where the pointer is, `drag` what the gesture is and `touch` the press of this frame. → how long until it
    /// must be looked at again, while it waits to go.
    pub(in crate::edit) fn step(&mut self, now: Duration, zone: Zone, drag: Drag, touch: Touch) -> Option<Duration> {
        match drag {
            Drag::Other => {
                self.hide();
                return None;
            }
            Drag::Pin => {
                self.shown = true;
                self.left = None;
                return None;
            }
            Drag::None => {}
        }
        if touch.pressed {
            match (zone, touch.finger) {
                (Zone::Handle, true) => self.held = true,
                (Zone::Pin, _) => {}
                _ => self.held = false,
            }
        }
        match zone {
            Zone::Handle => {
                self.shown = true;
                self.left = None;
            }
            Zone::Pin | Zone::Inside => {
                if self.shown {
                    self.left = None;
                }
            }
            Zone::Away => {
                if self.shown && !self.held {
                    let since = *self.left.get_or_insert(now);
                    let gone = now.saturating_sub(since);
                    if gone >= LINGER {
                        self.hide();
                        return None;
                    }
                    return Some(LINGER.saturating_sub(gone));
                }
            }
        }
        None
    }
}

impl DiacraftApp {
    /// Whether the pin may show at all: the Pointer Tool with one or several shapes selected on the page on view and no text being typed.
    fn pin_eligible(&self, cx: &Cx) -> bool {
        let edit = &self.ui.edit;
        edit.tool == Tool::Pointer
            && edit.painter.is_none()
            && edit.text.is_none()
            && edit.guides.is_empty()
            && edit.selection_page == Some(cx.page)
            && !edit.selection.is_empty()
            && edit.scene.as_ref().is_some_and(|scene| scene.page == cx.page)
    }

    /// Reads the several shapes selected for their joint box, once for each revision of the drawing.
    fn pin_read(&mut self, revision: u64) {
        let many = self.ui.edit.selection.len() > 1;
        let kept = self.ui.edit.pin.read.is_some_and(|read| read.revision == revision);
        if !many {
            self.ui.edit.pin.read = None;
            return;
        }
        if kept {
            return;
        }
        crate::work::count(|w| w.pin_reads += 1);
        let read = self.ui.edit.scene.as_ref().and_then(|scene| {
            let items = self.selected_items(scene);
            let joint = joint_box(&items)?;
            let wide = (joint.1.0 - joint.0.0) > MIN_JOINT && (joint.1.1 - joint.0.1) > MIN_JOINT;
            let turns = wide && items.iter().any(|item| !item.rotate_locked) && !items.iter().any(|item| item.in_turned_group);
            Some(Read { revision, joint, turns })
        });
        self.ui.edit.pin.read = read;
    }

    /// The pin, its rotation handle and its box for what is selected: none when nothing selected can turn about a pin.
    fn pin_spot(&self, cx: &Cx) -> Option<Spot> {
        let edit = &self.ui.edit;
        match edit.selection.as_slice() {
            [] => None,
            [_] => {
                let item = self.single()?;
                let (_, glyph) = rotation_handle(item, cx)?;
                Some(Spot { at: item.pin, glyph, corners: item.corners })
            }
            _ => {
                let read = edit.pin.read.filter(|read| read.turns)?;
                let margin = cx.reach(select::BOX_MARGIN);
                let (lo, hi) = ((read.joint.0.0 - margin, read.joint.0.1 - margin), (read.joint.1.0 + margin, read.joint.1.1 + margin));
                let middle = ((read.joint.0.0 + read.joint.1.0) / 2.0, (read.joint.0.1 + read.joint.1.1) / 2.0);
                Some(Spot { at: edit.pin.set_at.unwrap_or(middle), glyph: glyph_of(lo, hi, cx), corners: [lo, (hi.0, lo.1), hi, (lo.0, hi.1)] })
            }
        }
    }

    /// Whether the pin shows now, for the selection there is.
    fn pin_live(&self, cx: &Cx) -> bool {
        let pin = &self.ui.edit.pin;
        pin.shown && pin.is_for(self.ui.generation, cx.page, &self.ui.edit.selection) && self.pin_eligible(cx)
    }

    /// Once a frame, with the pointer where it is (`over`): whether the pin shows.
    pub(in crate::edit) fn pin_update(&mut self, ctx: &egui::Context, cx: &Cx, over: Option<Pos2>, touch: Touch) {
        if !self.pin_eligible(cx) {
            self.ui.edit.pin.reset();
            return;
        }
        let (generation, revision) = (self.ui.generation, self.session.revision());
        if !self.ui.edit.pin.is_for(generation, cx.page, &self.ui.edit.selection) {
            let ids = self.ui.edit.selection.clone();
            self.ui.edit.pin.reset();
            self.ui.edit.pin.of = Some(Of { generation, page: cx.page, ids });
        }
        // With the pointer off the drawing and nothing shown there is nothing to find out, and several shapes are not read.
        if over.is_none() && !self.ui.edit.pin.shown {
            return;
        }
        self.pin_read(revision);
        let Some(spot) = self.pin_spot(cx) else {
            self.ui.edit.pin.hide();
            return;
        };
        let zone = match over.map(|at| cx.page_at(at)) {
            None => Zone::Away,
            Some(p) => {
                let reach = cx.reach(HANDLE_REACH);
                if geom::distance(spot.glyph, p) <= reach {
                    Zone::Handle
                } else if geom::distance(spot.at, p) <= reach {
                    Zone::Pin
                } else if inside_box(&spot.corners, p) {
                    Zone::Inside
                } else {
                    Zone::Away
                }
            }
        };
        let drag = match self.ui.edit.gesture.as_ref().map(|g| &g.mode) {
            None => Drag::None,
            Some(Mode::Rotate { .. } | Mode::RotateSet { .. } | Mode::Pin { .. } | Mode::PinSet { .. }) => Drag::Pin,
            Some(_) => Drag::Other,
        };
        let now = self.clock.now();
        if let Some(wait) = self.ui.edit.pin.step(now, zone, drag, touch) {
            ctx.request_repaint_after(wait);
        }
    }

    /// Whether the pointer at `p` is on the pin, which shows: it takes the press and has the grab cursor.
    pub(in crate::edit) fn pin_under(&self, cx: &Cx, p: P) -> bool {
        self.pin_live(cx) && self.pin_spot(cx).is_some_and(|spot| geom::distance(spot.at, p) <= cx.reach(HANDLE_REACH))
    }

    /// A press on the pin that shows: the drag of the pin of the one shape selected, or of several.
    pub(in crate::edit) fn press_on_pin(&self, cx: &Cx, p: P) -> Option<Mode> {
        if !self.pin_under(cx, p) {
            return None;
        }
        let from = self.pin_spot(cx)?.at;
        match self.ui.edit.selection.as_slice() {
            [id] => Some(Mode::Pin { id: *id, basis: self.single()?.basis()?, from }),
            _ => Some(Mode::PinSet { joint: self.ui.edit.pin.read?.joint, from }),
        }
    }

    /// Where the pin of the drag `g` lands. With snap on and Alt up: on the nearest of the nine places of the box within the Points strength, else where a moved point
    /// lands (guides, connection points, vertices, the grid, by their strengths). Shift keeps it level with or above where it was.
    pub(in crate::edit) fn land_pin(&mut self, cx: &Cx, g: &Gesture, out: &mut Landing) {
        let (basis, joint, from) = match &g.mode {
            Mode::Pin { basis, from, .. } => (Some(*basis), None, *from),
            Mode::PinSet { joint, from } => (None, Some(*joint), *from),
            _ => return,
        };
        let (dx, dy) = (g.now.0 - g.origin.0, g.now.1 - g.origin.1);
        let held = |at: P| match (g.shift, dx.abs() >= dy.abs()) {
            (true, true) => (at.0, from.1),
            (true, false) => (from.0, at.1),
            (false, _) => at,
        };
        let mut at = held((from.0 + dx, from.1 + dy));
        let mut marks: Vec<Mark> = Vec::new();
        if !g.alt && self.snap_settings_now().is_some_and(|settings| settings.snap) {
            let points = self.snap_settings_now().map_or(0, |settings| settings.strength.points);
            at = match nearest_place(&places_of(basis, joint), at, cx.view.scale(), points) {
                Some((_, place)) => place,
                None => self.land_place(cx, at, false, &[], &mut marks),
            };
        }
        at = held(at);
        if !(at.0.is_finite() && at.1.is_finite()) {
            at = from;
        }
        let local = basis.map(|b| b.to_local(at));
        let place = basis.zip(local).and_then(|(b, l)| place_of(l, b.w, b.h));
        (out.snap, out.marks, out.pin) = (false, marks, Some(Landed { at, local, place }));
    }

    /// The pin of one shape was let go: `shape.pin` with the place in the shape's own frame (its name when it is on one of the nine, so that the pin keeps its place on the box when
    /// the shape is sized, as Pin Pos does). A pin let go where it was sends nothing, and makes no undo step.
    pub(in crate::edit) fn finish_pin(&mut self, cx: &Cx, gesture: &Gesture, (id, from): (u32, P)) {
        let Some(landed) = gesture.landing.pin.as_ref().filter(|_| gesture.landing.worked_out()) else { return };
        let Some(local) = landed.local else { return };
        if geom::distance(landed.at, from) < NO_CHANGE {
            return;
        }
        let at = match landed.place {
            Some(place) => json!(place.name()),
            None => json!({"x": inch(local.0), "y": inch(local.1)}),
        };
        self.run_edit("shape.pin", &json!({"ids": [id], "at": at, "page": cx.page}));
    }

    /// The pin of several shapes was let go: it is the centre of their next turns, and no cell and no undo step holds it.
    pub(in crate::edit) fn finish_pin_set(&mut self, gesture: &Gesture, joint: (P, P)) {
        let Some(landed) = gesture.landing.pin.as_ref().filter(|_| gesture.landing.worked_out()) else { return };
        let middle = ((joint.0.0 + joint.1.0) / 2.0, (joint.0.1 + joint.1.1) / 2.0);
        self.ui.edit.pin.set_at = (geom::distance(landed.at, middle) >= NO_CHANGE).then_some(landed.at);
    }

    /// Where the pin of the selection is for a turn of several shapes: the place it was moved to, or `None` for the middle of their joint box.
    pub(in crate::edit) fn pin_of_set(&self) -> Option<P> {
        let pin = &self.ui.edit.pin;
        pin.set_at.filter(|_| pin.of.as_ref().is_some_and(|of| of.generation == self.ui.generation && of.ids == self.ui.edit.selection))
    }

    /// The pin as it shows when no drag is on: a ring with a plus, filled when the pointer is on it.
    pub(in crate::edit) fn paint_pin(&self, painter: &Painter, t: &Tokens, cx: &Cx) {
        if !self.pin_live(cx) || self.ui.edit.gesture.as_ref().is_some_and(|g| g.active) {
            return;
        }
        let Some(spot) = self.pin_spot(cx) else { return };
        let hot = self.ui.edit.hover.is_some_and(|p| geom::distance(spot.at, p) <= cx.reach(HANDLE_REACH));
        paint_mark(painter, t.select_box, hot.then_some(t.handle_fill), cx.screen_at(spot.at));
    }

    /// What the status bar says while a pin is dragged: where it would land, in the page's units.
    pub(in crate::edit) fn pin_words(&self) -> Option<String> {
        let gesture = self.ui.edit.gesture.as_ref().filter(|g| g.active && matches!(g.mode, Mode::Pin { .. } | Mode::PinSet { .. }))?;
        let landed = gesture.landing.pin.as_ref()?;
        Some(format!("Pin X: {}   Y: {}", self.size_words(landed.at.0), self.size_words(landed.at.1)))
    }
}

/// The nine places of a box, on the page: of one shape's own box turned with it, or of the joint box of several (level).
fn places_of(basis: Option<Basis>, joint: Option<(P, P)>) -> Vec<(Place, P)> {
    let at = |fx: f64, fy: f64| match (basis, joint) {
        (Some(b), _) => b.to_page((fx * b.w, fy * b.h)),
        (None, Some((lo, hi))) => (lo.0 + fx * (hi.0 - lo.0), lo.1 + fy * (hi.1 - lo.1)),
        (None, None) => (f64::NAN, f64::NAN),
    };
    Place::ALL.into_iter().zip(FRACTIONS).map(|(place, (fx, fy))| (place, at(fx, fy))).collect()
}

/// The place of the box nearest `want` within `strength` screen points at `scale` points to an inch, with where it is.
fn nearest_place(places: &[(Place, P)], want: P, scale: f64, strength: u16) -> Option<(Place, P)> {
    if !(scale.is_finite() && scale > 0.0) {
        return None;
    }
    let reach = f64::from(strength) / scale;
    places
        .iter()
        .map(|(place, at)| (*place, *at, geom::distance(*at, want)))
        .filter(|(_, _, d)| *d <= reach)
        .min_by(|a, b| a.2.total_cmp(&b.2))
        .map(|(place, at, _)| (place, at))
}

/// The place of a box `width` by `height` that `local` is on, if it is on one.
fn place_of(local: P, width: f64, height: f64) -> Option<Place> {
    let near = |a: f64, b: f64| (a - b).abs() < PLACE_TOLERANCE;
    Place::ALL.into_iter().zip(FRACTIONS).find(|(_, (fx, fy))| near(local.0, fx * width) && near(local.1, fy * height)).map(|(place, _)| place)
}

/// Whether `p` is inside the four corners of a box, going round it, or on its edge.
fn inside_box(corners: &[P; 4], p: P) -> bool {
    let sides = (0..4).map(|n| {
        let (a, b) = (corners[n], corners[(n + 1) % 4]);
        (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0)
    });
    let (mut below, mut above) = (false, false);
    for cross in sides {
        below |= cross < 0.0;
        above |= cross > 0.0;
    }
    !(below && above)
}

/// The pin's mark: a ring with a plus in it, `select::PIN` across, its lines `select::PIN_LINE`, drawn in `line`, and filled with `fill` when it is pointed at or being
/// dragged. The Text Block tool draws its own pin the same way.
pub(in crate::edit) fn paint_mark(painter: &Painter, line: Color32, fill: Option<Color32>, at: Pos2) {
    if !(at.x.is_finite() && at.y.is_finite()) {
        return;
    }
    let stroke = Stroke::new(select::PIN_LINE, line);
    let radius = (select::PIN - select::PIN_LINE) / 2.0;
    match fill {
        Some(fill) => painter.circle(at, radius, fill, stroke),
        None => painter.circle_stroke(at, radius, stroke),
    };
    let arm = radius - 2.0;
    painter.line_segment([at - vec2(arm, 0.0), at + vec2(arm, 0.0)], stroke);
    painter.line_segment([at - vec2(0.0, arm), at + vec2(0.0, arm)], stroke);
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/edit/handles/pin/tests.rs"]
mod tests;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../../unit-tests/crates/ui-egui/src/edit/handles/pin/seams.rs"]
mod seams;
