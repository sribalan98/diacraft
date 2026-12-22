//! The releases that end a gesture before a drag goes on: handing the keyboard to the drawing, a text box, an added point, an AutoConnect arrow, a guide point let go and a click.

use egui::Context;

use super::{Gesture, Mode};
use crate::app::DiacraftApp;
use crate::edit::drawing::points::PointsMode;
use crate::edit::{Cx, HIT_REACH, Tool};

impl DiacraftApp {
    /// An actual primary drag on the drawing hands the keyboard to it: the search box keeps its words and results, but no longer takes Ctrl+Z, Delete and the
    /// drawing's other keys. A drag that stays over the pane starts no gesture, a pan and a scroll start none either, and Escape cancels one without reaching here.
    pub(super) fn finish_drag_keyboard(&mut self, ctx: &Context, gesture: &Gesture) {
        if gesture.active {
            self.give_keyboard_to_drawing(ctx);
        }
    }

    /// The Text tool's press ends in a text box that is open, whether it was a click or a drag.
    pub(super) fn finish_text_box_press(&mut self, cx: &Cx, gesture: &Gesture) -> bool {
        if let Mode::TextBox { on } = gesture.mode {
            self.finish_text_box(cx, gesture, on);
            return true;
        }
        false
    }

    /// Ctrl+click on the outline under the Pencil adds a vertex where it was pressed, a click or a drag (`points.rs`).
    pub(super) fn finish_add_point_press(&mut self, cx: &Cx, gesture: &Gesture) -> bool {
        if let Mode::Points(mode @ PointsMode::Add { .. }) = gesture.mode {
            self.finish_points(cx, gesture, mode);
            return true;
        }
        false
    }

    /// A press on an AutoConnect arrow ends in one `connector.autoconnect`, a click or a drag.
    pub(super) fn finish_arrow_press(&mut self, cx: &Cx, gesture: &Gesture) -> bool {
        if let Mode::Arrow { from, side, .. } = gesture.mode {
            self.finish_arrow(cx, gesture, from, side);
            return true;
        }
        false
    }

    /// A click on the selected guide point's cross lets it go, as a click on a point that is not selected does: it falls to what lies under it.
    pub(super) fn finish_guide_point_click(&mut self, cx: &Cx, gesture: &Gesture) -> bool {
        if !gesture.active && matches!(gesture.mode, Mode::GuidePoint { .. }) {
            let under = self.ui.edit.scene.as_ref().and_then(|s| s.hit(gesture.origin, cx.reach(HIT_REACH))).map(|item| item.id);
            self.set_selection(cx.page, under.into_iter().collect());
            return true;
        }
        false
    }

    /// A press that did not become a drag ends in what its click does to the selection.
    pub(super) fn finish_click(&mut self, cx: &Cx, gesture: &Gesture) -> bool {
        if gesture.active {
            return false;
        }
        match gesture.on_click {
            // A click on a member of the selected group: the member is selected now (a drag would have moved the group).
            super::OnClick::Select(member) => self.set_selection(cx.page, vec![member]),
            // A Ctrl-click: with no shape selected, on a shape that has a hyperlink, it follows the link; else the shape joins the selection, or leaves it.
            super::OnClick::Toggle(id) => {
                if !(self.ui.edit.selection.is_empty() && self.follow_link_of(cx.page, id)) {
                    let mut now = self.ui.edit.selection.clone();
                    if let Some(at) = now.iter().position(|s| *s == id) {
                        now.remove(at);
                    } else {
                        now.push(id);
                    }
                    self.set_selection(cx.page, now);
                }
            }
            // A click of the Pointer Tool on empty paper (no shape, no guide: a press on either starts another drag): a Paste with nothing selected goes there.
            // Area Select's own click, and the other tools', leave none.
            super::OnClick::Nothing => {
                if self.ui.edit.tool == Tool::Pointer && matches!(gesture.mode, Mode::Marquee { .. }) {
                    self.note_empty_click(cx, gesture.origin);
                }
            }
        }
        true
    }
}
