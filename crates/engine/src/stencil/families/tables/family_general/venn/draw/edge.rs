//! A part of a circle's edge between two crossings.

use super::Disc;

/// A part of a circle's edge between two crossings.
#[derive(Clone, Copy)]
pub(super) struct Edge {
    pub(super) disc: Disc,
    pub(super) from: f64,
    pub(super) sweep: f64,
}

impl Edge {
    pub(super) fn start(&self) -> (f64, f64) {
        self.disc.at(self.from)
    }

    pub(super) fn end(&self) -> (f64, f64) {
        self.disc.at(self.from + self.sweep)
    }

    pub(super) fn middle(&self) -> (f64, f64) {
        self.disc.at(self.from + self.sweep / 2.0)
    }

    pub(super) fn reversed(&self) -> Edge {
        Edge { disc: self.disc, from: self.from + self.sweep, sweep: -self.sweep }
    }
}
