//! Where the Spelling card stands, so that the word it is about stays in view: on the side of the window away from the word, and in a window too
//! narrow for a side at the edge farthest from it.

use egui::{Align2, Pos2, Rect, Vec2, pos2, vec2};

/// The least width of window left beside the card for the drawing, in points.
const LEAST_BESIDE: f32 = 220.0;
/// The gap between the card and the window's edge, in points.
pub(super) const GAP: f32 = 12.0;

/// The edge of the window the card stands at.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Side {
    Left,
    #[default]
    Right,
    Top,
    Bottom,
}

impl Side {
    /// The anchor and the offset of the card's area.
    pub(super) fn anchor(self) -> (Align2, Vec2) {
        match self {
            Side::Left => (Align2::LEFT_CENTER, vec2(GAP, 0.0)),
            Side::Right => (Align2::RIGHT_CENTER, vec2(-GAP, 0.0)),
            Side::Top => (Align2::CENTER_TOP, vec2(0.0, GAP)),
            Side::Bottom => (Align2::CENTER_BOTTOM, vec2(0.0, -GAP)),
        }
    }

    /// Where a card of `size` anchored at this edge of `screen` is.
    pub(super) fn rect(self, screen: Rect, size: Vec2) -> Rect {
        let (align, offset) = self.anchor();
        align.align_size_within_rect(size, screen).translate(offset)
    }
}

/// The edge for a card of `card` points in `screen` when the word is at `word`.
pub(super) fn side_for(screen: Rect, card: Vec2, word: Pos2) -> Side {
    let centre = pos2(screen.center().x, screen.center().y);
    if screen.width() >= card.x + LEAST_BESIDE {
        if word.x > centre.x { Side::Left } else { Side::Right }
    } else if word.y > centre.y {
        Side::Top
    } else {
        Side::Bottom
    }
}
