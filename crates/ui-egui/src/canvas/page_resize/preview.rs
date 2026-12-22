//! The paper of a resize as the screen shows it during the drag.

use egui::Rect;

use crate::canvas::view::View;

use super::Dimensions;

pub(in crate::canvas) struct Preview {
    pub(super) rect: Rect,
    pub(super) size: (f64, f64),
}

impl Preview {
    /// The paper `draft` on the screen, on the page as this frame draws it in `area`: the window can change its size during the drag.
    pub(super) fn of(draft: Dimensions, view: &View, area: Rect) -> Self {
        let (x, y) = draft.origin;
        let (w, h) = draft.size;
        let top_left = view.to_screen(area, (x, y + h));
        let bottom_right = view.to_screen(area, (x + w, y));
        Self { rect: Rect::from_min_max(top_left, bottom_right), size: draft.size }
    }
}
