//! The way a flow runs in a routing style that has one: the four columns of the table.

use crate::draw::route::Dir;

/// The way a flow runs in a routing style that has one: the four columns of the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flow {
    TopToBottom,
    LeftToRight,
    BottomToTop,
    RightToLeft,
}

impl Flow {
    /// The word a command takes for it.
    pub const fn word(self) -> &'static str {
        match self {
            Flow::TopToBottom => "top_to_bottom",
            Flow::LeftToRight => "left_to_right",
            Flow::BottomToTop => "bottom_to_top",
            Flow::RightToLeft => "right_to_left",
        }
    }

    /// The way it runs on the page, whose y axis points up: what a directional style leans toward.
    pub const fn way(self) -> Dir {
        match self {
            Flow::TopToBottom => Dir::Down,
            Flow::LeftToRight => Dir::Right,
            Flow::BottomToTop => Dir::Up,
            Flow::RightToLeft => Dir::Left,
        }
    }

    /// The code in one row of the table, given as its four columns in the order top to bottom, left to right, bottom to top, right to left.
    pub(super) const fn code_in(self, row: (u8, u8, u8, u8)) -> u8 {
        match self {
            Flow::TopToBottom => row.0,
            Flow::LeftToRight => row.1,
            Flow::BottomToTop => row.2,
            Flow::RightToLeft => row.3,
        }
    }
}
