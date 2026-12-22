//! How a page is cut into sheets: the one rule of printing, the window's page breaks, the Page Setup dialog and Auto Size.

use super::{PrintSetup, Way};

/// The sheets of a page: the way across and the way down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cut {
    pub across: Way,
    pub down: Way,
}

impl Cut {
    /// Sheets of `(width, height)` inches, as they come out of the printer, with the margins of `setup`.
    pub fn new((width, height): (f64, f64), setup: &PrintSetup) -> Cut {
        Cut { across: Way { sheet: width, near: setup.left, far: setup.right }, down: Way { sheet: height, near: setup.top, far: setup.bottom } }
    }

    /// The scale a page of `(width, height)` paper inches prints at: `ScaleX`, or with `OnPage` the largest that fits it inside the margins of `PagesX` by
    /// `PagesY` sheets, the smaller of what they hold across and down over the page's length.
    pub fn scale(self, (width, height): (f64, f64), setup: &PrintSetup) -> f64 {
        if setup.fit { (self.across.inside(setup.pages_x) / width).min(self.down.inside(setup.pages_y) / height) } else { setup.scale_x }
    }

    /// The sheets across and down that a page of `(width, height)` inches takes printed at `scale`.
    pub fn sheets(self, (width, height): (f64, f64), scale: f64) -> (u64, u64) {
        (self.across.sheets(width * scale), self.down.sheets(height * scale))
    }

    /// The cut without the margins that leave no room on a sheet ([`Way::usable`]).
    pub fn usable(self) -> Cut {
        Cut { across: self.across.usable(), down: self.down.usable() }
    }
}
