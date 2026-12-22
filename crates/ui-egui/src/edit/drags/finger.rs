//! What a finger meets on the drawing: what a tap on it does and where a drag of it takes hold.
//!
//! A finger reaches farther than a mouse: everything pressed on the canvas is found within [`touch::REACH`] points of its middle, the nearest of several, and a
//! line within the mouse's reach and [`touch::LINE_SPARE`] points. What a finger takes hold of is then dragged by the mouse's own code, pressed where the thing
//! is and moved as far as the finger moves.

use egui::Pos2;

use crate::app::DiacraftApp;
use crate::canvas::touch;
use crate::edit::geom::{self, P};
use crate::edit::overlay::select_look::Combined;
use crate::edit::{Cx, HIT_REACH, Tool};

/// What a finger's tap on the page does.
#[derive(Debug, PartialEq)]
pub(crate) enum TapDo {
    /// What a mouse click there does: an arrow, a comment's marker, a guide, the empty page, any other tool.
    Click(Pos2),
    /// These shapes alone are selected.
    Select(Vec<u32>),
    /// The mini toolbar opens for the selection.
    Strip,
    /// The text of this shape is edited, as F2 edits it.
    Text(u32),
}

impl DiacraftApp {
    /// The shape a finger at the screen point `at` is on: the top one under it, a line within a finger's reach of it.
    pub(crate) fn finger_hit(&mut self, cx: &Cx, at: Pos2) -> Option<u32> {
        if !self.ensure_scene(cx.page) {
            return None;
        }
        let reach = cx.reach(HIT_REACH + touch::LINE_SPARE);
        self.ui.edit.scene.as_ref().and_then(|s| s.hit(cx.page_at(at), reach)).map(|item| item.id)
    }

    /// What a tap at `at` does.
    pub(crate) fn finger_tap(&mut self, cx: &Cx, at: Pos2) -> TapDo {
        if self.ui.edit.tool != Tool::Pointer || self.ui.edit.painter.is_some() {
            return TapDo::Click(at);
        }
        if let Some(arrow) = self.finger_arrow(cx, at) {
            return TapDo::Click(arrow.1);
        }
        if self.comment_marker_at(cx, at).is_some() || !self.ensure_scene(cx.page) {
            return TapDo::Click(at);
        }
        let p = cx.page_at(at);
        let reach = cx.reach(HIT_REACH + touch::LINE_SPARE);
        match self.member_under(p, reach) {
            super::gesture::Enter::Now(member) | super::gesture::Enter::OnClick(member) if self.ui.edit.selection != [member] => {
                TapDo::Select(vec![member])
            }
            super::gesture::Enter::Now(member) | super::gesture::Enter::OnClick(member) => self.tap_on_selected(member),
            super::gesture::Enter::No => match self.ui.edit.scene.as_ref().and_then(|s| s.hit(p, reach)).map(|item| item.id) {
                None => TapDo::Click(at),
                Some(id) if self.ui.edit.selection.contains(&id) => self.tap_on_selected(id),
                Some(id) => TapDo::Select(vec![id]),
            },
        }
    }

    /// A tap on a shape that is selected: the toolbar, and with the toolbar open the text.
    fn tap_on_selected(&self, id: u32) -> TapDo {
        if self.mini_over_selection() { TapDo::Text(id) } else { TapDo::Strip }
    }

    /// The AutoConnect arrow that shows within a finger's reach of `at`, with the shape it is on and the middle of what a press takes.
    pub(crate) fn finger_arrow(&self, cx: &Cx, at: Pos2) -> Option<((u32, crate::edit::connectors::autoconnect::Side), Pos2)> {
        let arrows = self.auto_arrow_hits(cx);
        nearest(at, arrows.into_iter().map(|(arrow, middle)| (middle, arrow)))
    }

    /// Where a drag that began with a finger at `at` presses: on the thing it takes hold of. `None` when it takes hold of nothing and moves the page instead.
    pub(crate) fn finger_grab(&mut self, cx: &Cx, at: Pos2) -> Option<Pos2> {
        if self.ui.edit.painter.is_some() || !self.ensure_scene(cx.page) {
            return None;
        }
        match self.ui.edit.tool {
            Tool::Pointer => self.grab_with_pointer(cx, at),
            Tool::Connector => Some(self.grab_point(cx, at).unwrap_or(at)),
            _ => Some(nearest_of(at, self.tool_handles(cx)).unwrap_or(at)),
        }
    }

    /// The Pointer Tool's: a handle or the like, a selected shape, a guide that is selected; else nothing.
    fn grab_with_pointer(&mut self, cx: &Cx, at: Pos2) -> Option<Pos2> {
        if self.ui.edit.text.is_some() {
            return None;
        }
        if let Some(handle) = nearest_of(at, self.selection_handles(cx)) {
            return Some(handle);
        }
        let p = cx.page_at(at);
        let reach = cx.reach(HIT_REACH + touch::LINE_SPARE);
        if let Some(id) = self.context_pick(p, reach).filter(|id| self.ui.edit.selection.contains(id)) {
            return self.finger_press_on(cx, at, id);
        }
        let guides = self.ui.edit.guides.clone();
        (!guides.is_empty() && self.ensure_snap_page(cx.page) && self.guide_hit(cx, p).is_some_and(|g| guides.contains(&g.id))).then_some(at)
    }

    /// Where a mouse presses the shape `id` that a finger is on at `at`: at `at` where the mouse meets it too, else on the line itself (a line a finger finds
    /// farther off than a mouse does).
    pub(crate) fn finger_press_on(&self, cx: &Cx, at: Pos2, id: u32) -> Option<Pos2> {
        let scene = self.ui.edit.scene.as_ref()?;
        let p = cx.page_at(at);
        if scene.hit(p, cx.reach(HIT_REACH)).is_some() {
            return Some(at);
        }
        let reach = cx.reach(HIT_REACH + touch::LINE_SPARE);
        scene.get(id).and_then(|item| scene.nearest_on_path(item, p, reach)).map(|on| cx.screen_at(on))
    }

    /// Everything the Pointer Tool presses that is drawn beside the selection: handles, the rotation handle, ends, the arrows.
    fn selection_handles(&self, cx: &Cx) -> Vec<Pos2> {
        let mut at: Vec<Pos2> = self.auto_arrow_hits(cx).into_iter().map(|(_, middle)| middle).collect();
        let Some(scene) = self.ui.edit.scene.as_ref() else { return at };
        let items = self.selected_items(scene);
        match items.as_slice() {
            [] => {}
            [item] => {
                if let Some(basis) = item.basis()
                    && item.resizable()
                {
                    let (lo, hi) = basis.local_box();
                    let size = f64::from(crate::window::theme::select::HANDLE);
                    let handles = geom::visible_handles(lo, hi, cx.view.scale(), size).into_iter().filter(|h| item.takes_handle(*h));
                    at.extend(handles.map(|h| cx.screen_at(basis.to_page(h.at(lo, hi)))));
                }
                at.extend(super::gesture::rotation_handle(item, cx).map(|(_, grip)| cx.screen_at(grip)));
                if let Some((begin, end)) = item.ends {
                    at.extend([cx.screen_at(begin), cx.screen_at(end)]);
                }
                let id = item.id;
                at.extend(self.marks_of_one(id).into_iter().map(|p| cx.screen_at(p)));
                at.extend(
                    self.ui.edit.legs.iter().filter(|l| l.connector() == id).flat_map(|l| l.handles(cx.view.scale())).map(|h| cx.screen_at(h.at)),
                );
            }
            several => {
                if let Some(combined) = Combined::of(several, cx) {
                    at.extend(combined.handles.iter().map(|(_, p)| cx.screen_at(*p)));
                    at.extend(combined.glyph.map(|p| cx.screen_at(p)));
                }
            }
        }
        at
    }

    /// The control handles and the end of a callout's leader of shape `id`, in paper inches.
    fn marks_of_one(&self, id: u32) -> Vec<P> {
        let controls = self.ui.edit.controls.iter().filter(|h| h.shape() == id).flat_map(|h| h.shown()).map(|h| h.at);
        let tip = self.ui.edit.tip.iter().filter(|t| t.id == id).map(|t| t.at);
        controls.chain(tip).collect()
    }

    /// The handles of the tool in use that is not the Pointer Tool: the Text Block tool's, the Pencil's marks.
    fn tool_handles(&self, cx: &Cx) -> Vec<Pos2> {
        match self.ui.edit.tool {
            Tool::TextBlock => self.block_handles(cx),
            Tool::Draw(diacraft_engine::draw::pen::Tool::Pencil) => self.points_marks().into_iter().map(|p| cx.screen_at(p)).collect(),
            _ => Vec::new(),
        }
    }

    /// The connection point within a finger's reach of `at`, for the Connector tool.
    fn grab_point(&self, cx: &Cx, at: Pos2) -> Option<Pos2> {
        let p = cx.page_at(at);
        match self.target_near_with(cx, p, None, false, false, touch::REACH) {
            super::gesture::Target::Point { at, .. } => Some(cx.screen_at(at)),
            _ => None,
        }
    }
}

/// The nearest of `places` to `at` within a finger's reach.
fn nearest_of(at: Pos2, places: Vec<Pos2>) -> Option<Pos2> {
    nearest(at, places.into_iter().map(|p| (p, ()))).map(|(_, p)| p)
}

/// The nearest of `marked` places to `at` within a finger's reach: its mark and its place.
fn nearest<T>(at: Pos2, marked: impl Iterator<Item = (Pos2, T)>) -> Option<(T, Pos2)> {
    marked
        .map(|(place, mark)| (place.distance(at), place, mark))
        .filter(|(d, _, _)| *d <= touch::REACH)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, place, mark)| (mark, place))
}
