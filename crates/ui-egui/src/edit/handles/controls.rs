//! The control handles of the shape selected, and their drag (
//! "Control handles": *a yellow handle runs a shape-specific change, and hovering it shows what it does*).
//!
//! The rules are `docs/commands/stencils.md`, "Control handles", with its part "In the window".
//! The one shape selected shows a yellow diamond at each `Control` row the engine lists as visible
//! ([`diacraft_engine::draw::controls`]), a member's rows being its own, read once for each
//! revision ([`Handles`]). The hover shows the row's tip; a press takes the handle when it is as near as any sizing handle or
//! nearer, and the order against a leg's handle and a connector's end is. **The drag is one gesture for every
//! shape**, held to the axes its row lets it move ([`constrained`]), never snapped, and **the release sends one `shape.move_control`**,
//! whose write the engine makes, or a master's own construction (`MasterSpec::control_drag_writes`).

use diacraft_engine::draw::controls::{ControlHandle, Controls, constrained, controls_of};
use egui::{CursorIcon, Painter, Pos2, Rect, Shape, Stroke, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::edit::drags::gesture::{Gesture, Landing, Mode, NO_CHANGE};
use crate::edit::geom::{self, P};
use crate::edit::scene::{Item, Kind};
use crate::edit::{Cx, HANDLE_REACH, Tool, inch};
use crate::window::theme::Tokens;

/// The most handles of one shape drawn and offered: a shape of a file may have thousands of rows, and a person takes hold of one of the first few.
pub const MAX_HANDLES: usize = 256;

/// Half the diagonal of a handle's diamond, in points: the callout's yellow handle's size (`callout.rs`).
const HANDLE_HALF: f32 = 6.5;

/// What the window reads of the control handles of the shape selected, for one revision of the drawing. **Kept whether or not the shape has handles**: a shape with none
/// is read once for the revision, not at every frame (a page of thousands of shapes is not walked again while the pointer moves).
pub(in crate::edit) struct Handles {
    /// The drawing's generation, the revision, the page and the shape it was read for.
    key: (u64, u64, u32, u32),
    /// The handles, when the shape offers any.
    controls: Option<Controls>,
}

impl Handles {
    pub(in crate::edit) fn shape(&self) -> u32 {
        self.key.3
    }

    /// The handles that are drawn: visible rows, and none when the shape hides its handles; at most [`MAX_HANDLES`].
    pub(in crate::edit) fn shown(&self) -> impl Iterator<Item = &ControlHandle> {
        self.controls.iter().filter(|c| c.shown).flat_map(|c| c.handles.iter()).filter(|h| h.visible).take(MAX_HANDLES)
    }

    fn get(&self, index: usize) -> Option<&ControlHandle> {
        self.shown().find(|h| h.index == index)
    }
}

impl DiacraftApp {
    /// Once a frame, with the drawing area: reads the control handles of the shape selected (when it is the one shape selected, the Pointer Tool is on and no text is being
    /// typed), once for each revision, and tells the frame's elements where they are (`shape.control.<n>`, `n` the row's place in its section from 0).
    pub(crate) fn controls_update(&mut self, cx: &Cx) {
        let id = match self.single() {
            Some(item) if self.ui.edit.tool == Tool::Pointer && self.ui.edit.text.is_none() => Some(item.id),
            _ => None,
        };
        let Some(id) = id.filter(|_| self.ui.edit.scene.as_ref().is_some_and(|s| s.page == cx.page)) else {
            self.ui.edit.controls = None;
            return;
        };
        let key = (self.ui.generation, self.session.revision(), cx.page, id);
        if self.ui.edit.controls.as_ref().is_none_or(|h| h.key != key) {
            // A shape with no rows, or one the engine cannot read (too many rows), has no handles: nothing to take hold of, and nothing said.
            let controls =
                self.session.document().and_then(|doc| controls_of(doc, cx.page, id).ok()).filter(|c| c.shown && c.handles.iter().any(|h| h.visible));
            self.ui.edit.controls = Some(Handles { key, controls });
        }
        let hits: Vec<(usize, Rect)> = match &self.ui.edit.controls {
            Some(handles) => {
                handles.shown().map(|h| (h.index, Rect::from_center_size(cx.screen_at(h.at), vec2(2.0 * HANDLE_REACH, 2.0 * HANDLE_REACH)))).collect()
            }
            None => Vec::new(),
        };
        for (index, rect) in hits {
            self.note(format!("shape.control.{index}"), rect, true);
        }
    }

    /// The control handle of the shape `item` selected that a press at `p` takes, by its row's place: the nearest drawn within reach, **when it is as near as the nearest
    /// sizing handle of the shape or nearer** (it is drawn over them). A connector's leg handle takes the press before a control handle that lies on it, its text marker
    /// say, except over one of the connector's ends, where the control handle still wins.
    pub(in crate::edit) fn control_press_at(&self, cx: &Cx, item: &Item, p: P) -> Option<usize> {
        let handles = self.ui.edit.controls.as_ref().filter(|h| h.shape() == item.id)?;
        let reach = cx.reach(HANDLE_REACH);
        // The rotation handle keeps its own press: a row's handle may stand where it is.
        if crate::edit::drags::gesture::rotation_handle(item, cx).is_some_and(|(_, at)| geom::distance(at, p) <= reach) {
            return None;
        }
        // So does a leg's handle, which a press then reaches (`gesture.rs`: the ends, then the legs).
        if item.kind == Kind::Connector && crate::edit::drags::gesture::end_at(item, p, reach).is_none() && self.leg_cursor(cx, item.id, p).is_some()
        {
            return None;
        }
        let (d, handle) = handles.shown().map(|h| (geom::distance(h.at, p), h)).filter(|(d, _)| *d <= reach).min_by(|a, b| a.0.total_cmp(&b.0))?;
        let sizing = item.basis().filter(|_| item.resizable() && !item.no_obj_handles).and_then(|basis| {
            let (lo, hi) = basis.local_box();
            let h = crate::edit::drags::gesture::handle_at_sized(&basis, p, cx, crate::window::theme::select::HANDLE)?;
            Some(geom::distance(basis.to_page(h.at(lo, hi)), p))
        });
        sizing.is_none_or(|s| d <= s).then_some(handle.index)
    }

    /// The crosshair over a control handle a press would take.
    pub(in crate::edit) fn control_cursor(&self, cx: &Cx, item: &Item, p: P) -> Option<CursorIcon> {
        self.control_press_at(cx, item, p).map(|_| CursorIcon::Crosshair)
    }

    /// The tip of the control handle under the pointer, when its row has one and no drag is on: what hovering it shows.
    pub(in crate::edit) fn control_tip(&self, cx: &Cx, p: P) -> Option<String> {
        if self.ui.edit.gesture.is_some() {
            return None;
        }
        let item = self.single()?;
        let index = self.control_press_at(cx, item, p)?;
        let handle = self.ui.edit.controls.as_ref()?.get(index)?;
        let tip = handle.tip.trim();
        (!tip.is_empty()).then(|| tip.to_owned())
    }

    /// The drag of a control handle's landing: where the handle comes to on the page, held to the axes its row lets it move. Never snapped.
    pub(in crate::edit) fn land_control(&self, g: &Gesture, (id, index): (u32, usize), out: &mut Landing) {
        out.snap = false;
        let Some(handles) = self.ui.edit.controls.as_ref().filter(|h| h.shape() == id) else { return };
        let Some(handle) = handles.get(index) else { return };
        let asked = (handle.at.0 + g.now.0 - g.origin.0, handle.at.1 + g.now.1 - g.origin.1);
        let Some(frame) = handles.controls.as_ref().map(|c| c.frame) else { return };
        let Some(local) = frame.to_local(asked) else { return };
        let to = frame.to_page(constrained(handle, local));
        out.control = (to.0.is_finite() && to.1.is_finite()).then_some(to);
    }

    /// The button came up on a control handle: one `shape.move_control` with how far the pointer went, which the engine holds to the row's axes (or the master's own
    /// construction takes whole). Nothing for a drag that came back to where it began.
    pub(in crate::edit) fn finish_control(&mut self, cx: &Cx, gesture: &Gesture, (id, index): (u32, usize)) {
        let (dx, dy) = (gesture.now.0 - gesture.origin.0, gesture.now.1 - gesture.origin.1);
        if dx.abs() < NO_CHANGE && dy.abs() < NO_CHANGE {
            return;
        }
        let params = json!({"id": id, "row": index, "dx": inch(dx), "dy": inch(dy), "page": cx.page});
        if self.run_edit("shape.move_control", &params).is_some() {
            self.keep_preview(cx.page, &[id]);
        }
    }

    /// Paints the control handles of the shape selected: a yellow diamond with a white ring at each.
    pub(in crate::edit) fn paint_control_handles(&self, painter: &Painter, t: &Tokens, cx: &Cx) {
        let Some(handles) = self.ui.edit.controls.as_ref() else { return };
        for h in handles.shown() {
            paint_diamond(painter, t, cx.screen_at(h.at), true);
        }
    }

    /// Paints the drag of a control handle: a dashed line from where the handle was to where it comes to, and the handle there.
    pub(in crate::edit) fn paint_control_gesture(&self, painter: &Painter, t: &Tokens, cx: &Cx, gesture: &Gesture) {
        let Mode::Control { id, index } = &gesture.mode else { return };
        let Some(handle) = self.ui.edit.controls.as_ref().filter(|h| h.shape() == *id).and_then(|h| h.get(*index)) else { return };
        let Some(to) = gesture.landing.control.filter(|_| gesture.landing.worked_out()) else { return };
        let (a, b) = (cx.screen_at(handle.at), cx.screen_at(to));
        if [a, b].iter().all(|p| p.x.is_finite() && p.y.is_finite()) {
            painter.extend(crate::edit::overlay::paint::clipped_dashes(
                painter.clip_rect(),
                &[a, b],
                Stroke::new(1.75, t.edit_line),
                crate::edit::overlay::paint::DASH,
                crate::edit::overlay::paint::GAP,
            ));
        }
        paint_diamond(painter, t, b, true);
    }

    /// What `ui.inspect` tells of the control handles: the shape selected and its handles drawn (`index`, `row`, `at` in inches on the page, `drag` the axes it moves
    /// along, `tip`), and the drag of one in progress (`index`, `to`). `null` when the selection has none.
    pub(crate) fn controls_state(&self) -> Value {
        let Some(handles) = self.ui.edit.controls.as_ref().filter(|h| h.shown().next().is_some()) else { return Value::Null };
        let list: Vec<Value> = handles
            .shown()
            .map(|h| json!({"index": h.index, "row": h.label(), "at": [inch(h.at.0), inch(h.at.1)], "drag": [h.drag_x(), h.drag_y()], "tip": h.tip}))
            .collect();
        let dragging = self.ui.edit.gesture.as_ref().filter(|g| g.active).and_then(|g| match (&g.mode, g.landing.control) {
            (Mode::Control { index, .. }, Some(to)) => Some(json!({"index": index, "to": [inch(to.0), inch(to.1)]})),
            _ => None,
        });
        json!({"shape": handles.shape(), "handles": list, "dragging": dragging})
    }
}

/// A control handle: a diamond of the theme's `control_handle` yellow, with a ring of the handle's white round it; grey, as the marks are, when `editable` is false.
pub(in crate::edit) fn paint_diamond(painter: &Painter, t: &Tokens, at: Pos2, editable: bool) {
    if !(at.x.is_finite() && at.y.is_finite()) {
        return;
    }
    let corners = |half: f32| vec![at + vec2(0.0, -half), at + vec2(half, 0.0), at + vec2(0.0, half), at + vec2(-half, 0.0)];
    let face = if editable { t.control_handle } else { t.handle_fill };
    let ink = if editable { t.edit_line } else { t.select_box };
    painter.add(Shape::convex_polygon(corners(HANDLE_HALF + 1.5), t.handle_fill, Stroke::NONE));
    painter.add(Shape::convex_polygon(corners(HANDLE_HALF), face, Stroke::new(1.0, ink)));
}

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../../unit-tests/crates/ui-egui/src/edit/handles/controls/seams.rs"]
mod seams;
