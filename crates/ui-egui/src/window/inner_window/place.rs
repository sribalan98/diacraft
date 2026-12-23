//! Where a floating window stands: its corner and size in points, kept whole inside the program's window and sized by its edges.

mod edges;

pub use edges::Edges;

use egui::{Pos2, Rect, Vec2, pos2, vec2};

/// Where a floating window stands: its top-left corner and its size, in points of the program's window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub pos: Pos2,
    pub size: Vec2,
}

impl Place {
    pub fn new(pos: Pos2, size: Vec2) -> Place {
        Place { pos, size }
    }

    /// The window's rectangle.
    pub fn rect(self) -> Rect {
        Rect::from_min_size(self.pos, self.size)
    }

    /// The place held whole inside `screen`: at least `least` large as far as the screen allows, never larger than the screen, never over its edge. A window that can
    /// no longer be reached because the program's window got smaller comes back by this.
    pub fn fitted(self, least: Vec2, screen: Rect) -> Place {
        if !screen.is_finite() || screen.width() <= 0.0 || screen.height() <= 0.0 {
            return self;
        }
        let width = between(self.size.x, least.x.min(screen.width()), screen.width());
        let height = between(self.size.y, least.y.min(screen.height()), screen.height());
        let x = between(self.pos.x, screen.left(), screen.right() - width);
        let y = between(self.pos.y, screen.top(), screen.bottom() - height);
        Place { pos: pos2(x, y), size: vec2(width, height) }
    }

    /// The place after `edges` were dragged by `delta` points: the edge held follows the pointer, and the window never gets under `least`.
    pub fn resized(self, edges: Edges, delta: Vec2, least: Vec2) -> Place {
        if !delta.is_finite() {
            return self;
        }
        let mut rect = self.rect();
        if edges.left {
            rect.min.x = (rect.min.x + delta.x).min(rect.max.x - least.x);
        }
        if edges.right {
            rect.max.x = (rect.max.x + delta.x).max(rect.min.x + least.x);
        }
        if edges.top {
            rect.min.y = (rect.min.y + delta.y).min(rect.max.y - least.y);
        }
        if edges.bottom {
            rect.max.y = (rect.max.y + delta.y).max(rect.min.y + least.y);
        }
        Place { pos: rect.min, size: rect.size() }
    }

    /// Where a window `size` large floats when nothing says: from the corner `origin` (the drawing area's), stepped down and to the right by a window's place in the stack, so
    /// that windows floated one after another do not hide each other's titles. The step wraps after six.
    pub fn stacked(origin: Pos2, size: Vec2, index: usize) -> Place {
        const STEP: f32 = 28.0;
        let steps = (index % 6) as f32;
        Place { pos: origin + vec2(STEP * steps + 24.0, STEP * steps), size }
    }
}

/// `value` held between `low` and `high`; `low` when the value is no number or `high` is under `low`.
fn between(value: f32, low: f32, high: f32) -> f32 {
    if !value.is_finite() || high < low { low } else { value.max(low).min(high) }
}
