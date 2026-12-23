//! How far each kind of target pulls, in **screen pixels** (the engine takes a pull in pixels at the zoom of the window, `craft_snap::Reach::Screen`).

use super::{STRENGTH_MAX, STRENGTHS};

/// How far each kind of target pulls, in **screen pixels** (the engine takes a pull in pixels at the zoom of the window, `craft_snap::Reach::Screen`). A part of
/// [`SnapSettings`](crate::snap::SnapSettings), so of the document. 0 is a pull of nothing: a target pulls only a shape that already lies on it.
///
/// The alignment of other shapes (their edges and middles), the page margins, equal spacings and equal sizes, which the dynamic grid draws, are the **Extensions**
/// slider's ("adjust the Extensions snap strength" for the dynamic grid); the grid and the ruler have their own, and pull no longer from any distance.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Strength {
    /// Ruler subdivisions.
    pub ruler: u16,
    /// Grid lines.
    pub grid: u16,
    /// Guides.
    pub guides: u16,
    /// Connection points, vertices and handles.
    pub points: u16,
    /// Outlines (geometry) and the intersections of outlines.
    pub geometry: u16,
    /// The alignment boxes of other shapes, the page margins, the spacing between shapes and equal sizes (the dynamic grid), and shape extension lines.
    pub extensions: u16,
}

impl Strength {
    /// The index of the strength called `name` in [`STRENGTHS`].
    pub fn index_of(name: &str) -> Option<usize> {
        STRENGTHS.iter().position(|s| s.name == name)
    }

    /// The strength at `index` of [`STRENGTHS`], in pixels; 0 for an index that is none.
    pub fn get(&self, index: usize) -> u16 {
        match index {
            0 => self.ruler,
            1 => self.grid,
            2 => self.guides,
            3 => self.points,
            4 => self.geometry,
            5 => self.extensions,
            _ => 0,
        }
    }

    /// Sets the strength at `index` of [`STRENGTHS`] to `pixels`. → `false`, and nothing set, for an index that is none or for more than [`STRENGTH_MAX`].
    pub fn put(&mut self, index: usize, pixels: u16) -> bool {
        if pixels > STRENGTH_MAX {
            return false;
        }
        let slot = match index {
            0 => &mut self.ruler,
            1 => &mut self.grid,
            2 => &mut self.guides,
            3 => &mut self.points,
            4 => &mut self.geometry,
            5 => &mut self.extensions,
            _ => return false,
        };
        *slot = pixels;
        true
    }
}

impl Default for Strength {
    fn default() -> Self {
        Strength { ruler: 4, grid: 5, guides: 10, points: 10, geometry: 8, extensions: 13 }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/snap/settings/strength/tests.rs"]
mod tests;
