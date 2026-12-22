//! A long list of rows of one height lays out the rows in view alone, so that what a frame costs does not grow with the list.

use std::ops::Range;

use egui::style::ScrollAnimation;
use egui::{Response, Ui};

/// The rows that a frame lays out, of `rows` that are each `pitch` points under the one before: those the view of `ui` shows, two more above and one more
/// below, so that Tab and Shift+Tab find a row past the view. The cursor of `ui` is where the first row would begin.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a place in a list, not under 0 and then held to the rows there are")]
pub(crate) fn rows_in_view(ui: &Ui, pitch: f32, rows: usize) -> Range<usize> {
    let top = ui.cursor().top();
    let view = ui.clip_rect();
    let row_at = |y: f32| ((y - top) / pitch).max(0.0);
    let first = (row_at(view.top()).floor() as usize).saturating_sub(2).min(rows);
    let last = (row_at(view.bottom()).ceil() as usize).saturating_add(1).min(rows);
    first..last
}

/// Leaves the room of `rows` rows that are not laid out, so that the list scrolls as far as it did and each row stays in its place.
#[expect(clippy::cast_precision_loss, reason = "a number of rows of a list that a person scrolls")]
pub(crate) fn room_of_rows(ui: &mut Ui, pitch: f32, rows: usize) {
    if rows > 0 {
        ui.add_space(pitch * rows as f32);
    }
}

/// A row that the keyboard reaches is scrolled into view at once, so that the next press of Tab finds the row after it laid out.
pub(crate) fn follow_keyboard(row: &Response) {
    if row.gained_focus() {
        row.scroll_to_me_animation(None, ScrollAnimation::none());
    }
}
