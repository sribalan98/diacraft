//! The segments and shapes the pointer comes near while a drawing tool is on, or while the end of a line is dragged: the place under it is pulled along their extension lines.
//!
//! The rule is the engine's (`diacraft_engine::snap::hover`) and so are the lines (`Extras::hovered`): this holds what the rule gave for the last place of the pointer,
//! gives it to the snaps of a drawing tool's points and of a dragged end, and shows the lines before the button is down, when the place a press would land at can be seen too.
//! Nothing is asked while the document has Snap to shape extensions off, or with Alt held. What is held goes with the tool and with Escape.

use diacraft_engine::snap::{Extension, Hovered, Use, hover};
use egui::Painter;

use super::gesture::{Gesture, Mode};
use super::snapping::{Mark, sent};
use crate::app::DiacraftApp;
use crate::canvas::snap_reader::Kind;
use crate::edit::Cx;
use crate::edit::Tool;
use crate::edit::geom::P;
use crate::window::theme::Tokens;

/// What the pointer was followed for: its place, Alt, the zoom, the page, the document's revision and how many answers the page's reader has given.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Key {
    at: P,
    alt: bool,
    scale: f64,
    page: u32,
    revision: u64,
    reads: u64,
}

/// The shapes the pointer came near, for a drawing tool or a dragged end.
#[derive(Clone, Debug, Default)]
pub(in crate::edit) struct Extend {
    key: Option<Key>,
    /// For the place under the pointer now.
    now: Hovered,
    /// For the place the press of the drawing tool was at: it stays where it landed, whatever the pointer comes near after.
    pressed: Hovered,
    /// Whether the place is the end of a line that is dragged, and not a drawing tool's.
    of_end: bool,
    /// The lines shown before the button is down.
    marks: Vec<Mark>,
}

impl Extend {
    /// The shapes for a place of a drawing tool: the press's, or the pointer's.
    pub(crate) fn for_tool(&self, press: bool) -> Hovered {
        match (self.of_end, press) {
            (true, _) => Hovered::default(),
            (false, true) => self.pressed,
            (false, false) => self.now,
        }
    }

    /// The shapes for the end of a line that is dragged.
    pub(crate) fn for_end(&self) -> Hovered {
        if self.of_end { self.now } else { Hovered::default() }
    }

    /// The button goes down: what the pointer had come near until then is the press's, and its lines show for the pointer's own place from here on.
    pub fn press(&mut self) {
        (self.pressed, self.marks) = (self.now.quiet(), Vec::new());
    }
}

impl DiacraftApp {
    /// What the pointer is followed for: a drawing tool's place, or the end of the line `id` that is dragged.
    fn extends(&self) -> Option<(Use, Vec<u32>)> {
        let wanted = self.snap_settings_now().is_some_and(|s| s.snap && s.snap_extensions);
        match (wanted, self.ui.edit.gesture.as_ref().map(|g| &g.mode), self.ui.edit.tool) {
            (true, Some(Mode::Reshape { id, .. }), _) => Some((Use::Connect, vec![*id])),
            (true, _, Tool::Draw(_)) => Some((Use::Place, Vec::new())),
            _ => None,
        }
    }

    /// The pointer is at `at` on the page: the sources it has now, as the engine has them. Worked out once for each place of the pointer. → whether it was worked out.
    pub(in crate::edit) fn extend_follow(&mut self, cx: &Cx, at: P, alt: bool) -> bool {
        let Some((using, moving)) = self.extends() else {
            if self.ui.edit.extend.key.is_some() {
                self.ui.edit.extend = Extend::default();
            }
            return false;
        };
        // The page is asked for first: an answer that has come since counts in the key.
        let ready = self.snap_ready(cx.page, &moving, Kind::Point(using));
        let key = Key { at, alt, scale: cx.view.scale(), page: cx.page, revision: self.session.revision(), reads: self.ui.edit.reads_done };
        let held = &self.ui.edit.extend;
        if held.key == Some(key) && held.of_end == (using == Use::Connect) {
            return false;
        }
        let same_page = held.key.is_some_and(|k| k.page == cx.page) && held.of_end == (using == Use::Connect);
        let mut next = if same_page { held.clone() } else { Extend::default() };
        (next.key, next.of_end) = (Some(key), using == Use::Connect);
        next.marks.clear();
        if !alt
            && ready
            && let (Some(doc), Some(cache)) = (self.session.document(), self.ui.edit.snap_page.as_ref())
        {
            crate::work::count(|w| w.hovers += 1);
            (next.now, _) = hover(doc, &cache.page, &cache.settings, next.now, (sent(at.0), sent(at.1)), cx.view.scale(), &moving);
        }
        self.ui.edit.extend = next;
        true
    }

    /// The lines of the newest source, and the one the place under the pointer is on, shown while a drawing tool is on and no button is down.
    /// None while the pointer is off the drawing (`at`).
    pub(in crate::edit) fn extend_preview(&mut self, cx: &Cx, at: Option<P>, alt: bool) {
        let Some(at) = at else {
            self.ui.edit.extend.marks.clear();
            self.ui.edit.extend.key = None;
            return;
        };
        let worked_out = self.extend_follow(cx, at, alt);
        let hovered = self.ui.edit.extend.for_tool(false);
        if alt || !worked_out || hovered.is_empty() {
            return;
        }
        let place = self.snap_place(cx, at, Use::Place, &[], hovered);
        let marks = place.map_or_else(Vec::new, |landed| landed.marks);
        self.ui.edit.extend.marks = marks.into_iter().filter(|mark| matches!(mark, Mark::Extension { .. })).collect();
    }

    /// The extension lines shown while a drawing tool is on and no button is down, for the window state and the tests: the engine's marks.
    pub fn extension_marks(&self) -> &[Mark] {
        &self.ui.edit.extend.marks
    }

    pub(in crate::edit) fn paint_extension_marks(&self, painter: &Painter, t: &Tokens, cx: &Cx) {
        if self.ui.edit.gesture.is_none() {
            crate::edit::overlay::paint::paint_marks(painter, t, cx, &self.ui.edit.extend.marks);
        }
    }

    /// Where the ends of a stroke of the Pencil or the Freeform tool come to on the extension lines, if one does: the ends of a stroke that is a straight line go there when it is
    /// drawn (a bent one is drawn as the pointer made it). `marks` takes what is shown for it. → the two ends, and whether a tangent holds the last.
    pub(in crate::edit) fn extend_stroke(&mut self, cx: &Cx, g: &Gesture, (start, end): (P, P), marks: &mut Vec<Mark>) -> Option<((P, P), bool)> {
        let mut land = |p: P, press: bool| {
            if g.alt || self.ui.edit.extend.for_tool(press).is_empty() {
                return None;
            }
            let mut found = Vec::new();
            let at = self.land_tool(cx, p, press, &mut found);
            let on = follows(&found).then_some((at, on_tangent(&found)));
            marks.extend(found.into_iter().filter(|mark| matches!(mark, Mark::Extension { .. })));
            on
        };
        match (land(start, true), land(end, false)) {
            (None, None) => None,
            (first, last) => Some(((first.map_or(start, |(at, _)| at), last.map_or(end, |(at, _)| at)), last.is_some_and(|(_, on)| on))),
        }
    }
}

/// Whether one of `marks` is an extension line the place was pulled to.
fn follows(marks: &[Mark]) -> bool {
    marks.iter().any(|mark| matches!(mark, Mark::Extension { hit: true, .. }))
}

/// Whether one of `marks` is a tangent the place was pulled to.
pub(in crate::edit) fn on_tangent(marks: &[Mark]) -> bool {
    marks.iter().any(|mark| matches!(mark, Mark::Extension { kind: Extension::Tangent, hit: true, .. }))
}
