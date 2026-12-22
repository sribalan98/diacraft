//! The scroll bar of the title list and of the gallery: a rounded thumb between two arrow ends,
//! drawn over the list's right edge, which takes no room from the rows or the tiles. The list is an `egui::ScrollArea` with its own bar
//! hidden; the bar changes the area's offset.

use egui::{Rect, Sense, Shape, Stroke, Ui, pos2, vec2};

use crate::window::theme::Tokens;
use crate::window::widgets;

/// How wide the bar is, in points. The gallery's gap at its right is 12, so the bar lies over no tile.
pub(super) const WIDTH: f32 = 10.0;
/// The height of an arrow end.
const END: f32 = 10.0;
/// The least the thumb is long.
const MIN_THUMB: f32 = 14.0;

/// What a list shows, for its bar: the area on the screen, the height of all the rows, and how far they are scrolled.
#[derive(Clone, Copy, Debug)]
pub(super) struct Shown {
    pub area: Rect,
    pub content: f32,
    pub offset: f32,
    /// How far an arrow end moves the list.
    pub step: f32,
}

impl Shown {
    /// The farthest the list scrolls.
    fn most(&self) -> f32 {
        (self.content - self.area.height()).max(0.0)
    }

    /// The track between the arrow ends, and the thumb on it.
    fn parts(&self) -> (Rect, Rect) {
        let bar = Rect::from_min_max(pos2(self.area.right() - WIDTH, self.area.top()), self.area.max);
        let track = Rect::from_min_max(pos2(bar.left(), bar.top() + END), pos2(bar.right(), (bar.bottom() - END).max(bar.top() + END)));
        let share = if self.content > 0.0 { (self.area.height() / self.content).clamp(0.0, 1.0) } else { 1.0 };
        let long = (track.height() * share).max(MIN_THUMB).min(track.height());
        let at = if self.most() > 0.0 { (self.offset / self.most()).clamp(0.0, 1.0) } else { 0.0 };
        let top = track.top() + (track.height() - long) * at;
        (track, Rect::from_min_size(pos2(track.left() + 2.0, top), vec2(WIDTH - 4.0, long)))
    }
}

/// The offset a thumb moved `by` points makes, from the offset it began at.
fn dragged_to(shown: &Shown, began: f32, by: f32) -> f32 {
    let (track, thumb) = shown.parts();
    let room = track.height() - thumb.height();
    if room <= 0.0 { began } else { (began + by * shown.most() / room).clamp(0.0, shown.most()) }
}

/// Draws the bar of a list that has more rows than it shows, as `name` (and `name.up`, `name.down`), and answers the offset the person asked
/// for, if any.
pub(super) fn scroll_bar(ui: &mut Ui, t: &Tokens, shown: Shown, name: &str) -> Option<(Rect, Option<f32>)> {
    if shown.most() <= 0.5 || shown.area.height() < END * 2.0 + MIN_THUMB {
        return None;
    }
    let bar = Rect::from_min_max(pos2(shown.area.right() - WIDTH, shown.area.top()), shown.area.max);
    let id = ui.scope_id().with(("scroll_bar", name.to_owned()));
    let (track, thumb) = shown.parts();
    let mut asked = None;
    let up = Rect::from_min_size(bar.min, vec2(WIDTH, END));
    let down = Rect::from_min_size(pos2(bar.left(), bar.bottom() - END), vec2(WIDTH, END));
    for (end, rect, direction, label) in [("up", up, -1.0_f32, "Scroll up"), ("down", down, 1.0, "Scroll down")] {
        let resp = ui.interact(rect, id.with(end), Sense::CLICK);
        widgets::name_button(&resp, true, label);
        let c = rect.center();
        let ink = if resp.hovered() { t.text } else { t.text_dim };
        let tip = c + vec2(0.0, 2.0 * direction);
        ui.painter().add(Shape::convex_polygon(vec![tip, c + vec2(-3.0, -2.0 * direction), c + vec2(3.0, -2.0 * direction)], ink, Stroke::NONE));
        if resp.clicked() {
            asked = Some((shown.offset + direction * shown.step).clamp(0.0, shown.most()));
        }
    }
    let on_track = ui.interact(track, id.with("track"), Sense::CLICK);
    widgets::name_button(&on_track, true, "Scroll a page");
    if on_track.clicked()
        && let Some(at) = on_track.interact_pointer_pos()
    {
        let page = shown.area.height() * if at.y < thumb.top() { -1.0 } else { 1.0 };
        asked = Some((shown.offset + page).clamp(0.0, shown.most()));
    }
    let grab = ui.interact(thumb.expand2(vec2(2.0, 0.0)), id.with("thumb"), Sense::DRAG);
    widgets::name_button(&grab, true, "Scroll bar");
    if grab.drag_started() {
        ui.data_mut(|d| d.insert_temp(id, (shown.offset, grab.interact_pointer_pos().map_or(0.0, |p| p.y))));
    }
    if grab.dragged()
        && let (Some((began, pressed)), Some(at)) = (ui.data(|d| d.get_temp::<(f32, f32)>(id)), grab.interact_pointer_pos())
    {
        asked = Some(dragged_to(&shown, began, at.y - pressed));
    }
    ui.painter().rect_filled(thumb, 3.0, if grab.hovered() || grab.dragged() { t.text_dim } else { t.input_border });
    Some((bar, asked))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/stencils/shapes_window/scrollbar/tests.rs"]
mod tests;
