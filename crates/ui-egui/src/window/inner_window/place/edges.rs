//! The edges of a window a drag holds: one for a side, two for a corner.

/// The edges of a window a drag holds: one for a side, two for a corner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Edges {
    pub left: bool,
    pub right: bool,
    pub top: bool,
    pub bottom: bool,
}

impl Edges {
    const fn of(left: bool, right: bool, top: bool, bottom: bool) -> Edges {
        Edges { left, right, top, bottom }
    }

    /// The four sides, then the four corners: a corner comes last, so that it wins where it meets a side.
    pub const ALL: [Edges; 8] = [
        Edges::of(true, false, false, false),
        Edges::of(false, true, false, false),
        Edges::of(false, false, true, false),
        Edges::of(false, false, false, true),
        Edges::of(true, false, true, false),
        Edges::of(false, true, true, false),
        Edges::of(true, false, false, true),
        Edges::of(false, true, false, true),
    ];

    /// The cursor over a drag of these edges.
    pub fn cursor(self) -> egui::CursorIcon {
        match (self.left, self.right, self.top, self.bottom) {
            (true, _, true, _) | (_, true, _, true) => egui::CursorIcon::ResizeNwSe,
            (_, true, true, _) | (true, _, _, true) => egui::CursorIcon::ResizeNeSw,
            (true, ..) | (_, true, ..) => egui::CursorIcon::ResizeHorizontal,
            _ => egui::CursorIcon::ResizeVertical,
        }
    }
}
