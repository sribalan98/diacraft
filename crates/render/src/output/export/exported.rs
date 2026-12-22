//! A finished export.

use crate::frames::skips::{SkipKind, Skipped};

/// A finished export.
#[derive(Clone, Debug, PartialEq)]
pub struct Exported {
    /// The file.
    pub bytes: Vec<u8>,
    /// The size in the format's own units: pixels for a PNG, CSS pixels for an SVG, points for a PDF. Rounded up.
    pub width: u32,
    pub height: u32,
    /// What was left out or drawn by a stand-in, as [`Rendered::skipped`](crate::Rendered::skipped) says it.
    pub skipped: Vec<Skipped>,
}

impl Exported {
    /// How many were left out or drawn by a stand-in, of one kind.
    pub fn count(&self, kind: SkipKind) -> usize {
        self.skipped.iter().filter(|s| s.kind == kind).map(|s| s.count).sum()
    }
}
