//! A length that follows the page: `w` times its width, plus `h` times its height, plus `u` logical units.

use super::UNIT;
use super::formula_cell;
use super::unit_of;
use diacraft_doc::Cell;

/// A length that follows the page: `w` times its width, plus `h` times its height, plus `u` logical units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::draw::decor) struct Len {
    pub w: f64,
    pub h: f64,
    pub u: f64,
}

impl Len {
    pub(in crate::draw::decor) const fn new(w: f64, h: f64, u: f64) -> Len {
        Len { w, h, u }
    }

    pub(in crate::draw::decor) fn plus(self, other: Len) -> Len {
        Len::new(self.w + other.w, self.h + other.h, self.u + other.u)
    }

    pub(in crate::draw::decor) fn minus(self, other: Len) -> Len {
        self.plus(other.times(-1.0))
    }

    pub(in crate::draw::decor) fn times(self, k: f64) -> Len {
        Len::new(self.w * k, self.h * k, self.u * k)
    }

    /// The length on a page `(width, height)`, in drawing units.
    pub(in crate::draw::decor) fn value(self, page: (f64, f64)) -> f64 {
        self.w * page.0 + self.h * page.1 + self.u * unit_of(page)
    }

    /// The length as a formula of the page's cells with the value it gives on `page`, in inches.
    pub(super) fn cell(self, page: (f64, f64)) -> Cell {
        let terms = [(self.w, "ThePage!PageWidth"), (self.h, "ThePage!PageHeight"), (self.u, UNIT)];
        formula_cell(&terms, self.value(page)).with_unit("IN")
    }
}
