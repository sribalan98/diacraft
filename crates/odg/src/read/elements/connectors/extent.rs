//! A box on the page about a shape's pin: its sides' distances from the pin in the page's axes (y up), each as a sum of the shape's size.

use crate::read::elements::connectors::Linear;

/// A box on the page about a shape's pin: its sides' distances from the pin in the page's axes (y up), each as a sum of the shape's size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Extent {
    pub left: Linear,
    pub right: Linear,
    pub bottom: Linear,
    pub top: Linear,
}

impl Extent {
    /// The frame of a shape square on the page: `Width` and `Height` about the pin.
    const FRAME: Extent = Extent {
        left: Linear { w: -0.5, h: 0.0, c: 0.0 },
        right: Linear { w: 0.5, h: 0.0, c: 0.0 },
        bottom: Linear { w: 0.0, h: -0.5, c: 0.0 },
        top: Linear { w: 0.0, h: 0.5, c: 0.0 },
    };

    /// Whether the box is the frame's, within what twelve places keep.
    pub(super) fn is_frame(&self) -> bool {
        let near = |a: Linear, b: Linear| (a.w - b.w).abs() < 1e-12 && (a.h - b.h).abs() < 1e-12 && (a.c - b.c).abs() < 1e-12;
        let f = Extent::FRAME;
        near(self.left, f.left) && near(self.right, f.right) && near(self.bottom, f.bottom) && near(self.top, f.top)
    }

    pub(super) fn mid_x(&self) -> Linear {
        self.left.plus(self.right).times(0.5)
    }

    pub(super) fn mid_y(&self) -> Linear {
        self.bottom.plus(self.top).times(0.5)
    }
}
