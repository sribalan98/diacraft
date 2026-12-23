//! What a drag does with the settings of a group: members that a drag does not move and the group that takes the shapes let go over it,
//! with the mark it wears while a drag is over it.
//!
//! The rules are the engine's (`crates/engine/src/draw/group/group_drop.rs` for the group, the cell `DontMoveChildren` read into the scene): this file asks them and shows the answer.

use diacraft_engine::draw::group_drop::target_at;
use egui::{Painter, Pos2, Shape, Stroke};

use super::gesture::{Gesture, Mode};
use crate::app::DiacraftApp;
use crate::edit::geom::P;
use crate::edit::{Cx, HIT_REACH};
use crate::window::theme::Tokens;

/// What the status bar says when a drag that starts on a member of a group that holds its members is let go: once for the press.
pub(in crate::edit) const HELD_WORDS: &str = "The members of this group are held where they are, so a drag does not move them. Drag the group, or move the member with the arrow keys or Size & Position.";

impl DiacraftApp {
    /// Whether the shape `id` is a member of a group that holds its members (`DontMoveChildren`): the nearest group decides, so a group inside it is a member of it, and its own
    /// cell is for its own members.
    pub(in crate::edit) fn is_held_member(&self, id: u32) -> bool {
        let Some(scene) = self.ui.edit.scene.as_ref() else { return false };
        scene.get(id).and_then(|item| item.parent).and_then(|parent| scene.get(parent)).is_some_and(|group| group.holds_members)
    }

    /// Whether the move that a press at `p` starts is held: it starts on one of the shapes selected, and that shape is a member of a group that holds its members.
    pub(in crate::edit) fn press_is_held(&self, cx: &Cx, mode: &Mode, p: P) -> bool {
        let (Mode::Move { ids, .. }, Some(scene)) = (mode, self.ui.edit.scene.as_ref()) else { return false };
        let reach = cx.reach(HIT_REACH);
        ids.iter().find(|id| scene.get(**id).is_some_and(|item| item.meets(p, reach))).is_some_and(|id| self.is_held_member(*id))
    }

    /// The group the shapes `ids` of the move `gesture` would join if the button came up now: the engine's answer for the pointer's place (`draw::group_drop::target_at`).
    pub(in crate::edit) fn land_group(&self, cx: &Cx, gesture: &Gesture, ids: &[u32]) -> Option<u32> {
        let doc = self.session.document()?;
        let moving = self.moving_of(ids);
        target_at(doc, cx.page, &moving, gesture.now)
    }

    /// The group a master dropped with the pointer at `at` would join, for the mark and for the drop.
    pub(crate) fn group_under_drop(&self, page: u32, at: P) -> Option<u32> {
        target_at(self.session.document()?, page, &[], at)
    }

    /// The mark of the group that will take the shape: its box in the edit colour, lit as a container's is, while a drag is over it.
    pub(in crate::edit) fn paint_group_mark(&self, painter: &Painter, t: &Tokens, cx: &Cx, group: Option<u32>) {
        let Some(corners) = group.and_then(|id| self.scene_corners(id)) else { return };
        let corners: Vec<Pos2> = corners.iter().map(|p| cx.screen_at(*p)).collect();
        painter.add(Shape::closed_line(corners, Stroke::new(3.0, t.edit_line)));
    }
}

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../../unit-tests/crates/ui-egui/src/edit/drags/group_drag/seams.rs"]
mod seams;
