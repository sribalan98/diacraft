//! Collects a glyph's outline into a `kurbo` path, y up, as the font has it, and stops collecting when the glyph is more than [`MAX_PATH_ELEMENTS`] elements or has a point that is not a number or is past [`MAX_COORD`]: the glyph is then `spoiled`, what was collected is let go, and the draw is left to finish without keeping anything.

use kurbo::BezPath;
use skrifa::PathSink;

/// The most path elements one glyph may make. One simple outline has at most 65,535 points and so at most three elements a point (a move,
/// a segment and a close, if every point were a contour of its own), 196,605; a composite of the `glyf` table is held to 65,536 points
/// by the reader. A variable composite is held only to 2,048 references, each of which can draw a whole outline of its own into the pen:
/// 2,047 references to one outline of 65,535 points are 134 million elements, about 7.5 GB, in one call. Four times 65,536 lets through
/// any one outline and a composite of a few; the path of a glyph at the limit is 15 MB.
const MAX_PATH_ELEMENTS: usize = 4 * 65_536;

/// The largest coordinate, in font units, a point of a glyph may have: 64 ems of the largest em a face has (16,384). Composite
/// transforms multiply (a scale of up to 32 at each of 64 levels), and a point past this, or past what 32 bits hold, is not a glyph any
/// drawing can use: it would be infinity, or not a number, or a path so far from its box that flattening it never ends.
const MAX_COORD: f32 = 1_048_576.0;

/// Collects a glyph's outline into a `kurbo` path, y up, as the font has it, and stops collecting when the glyph is more than
/// [`MAX_PATH_ELEMENTS`] elements or has a point that is not a number or is past [`MAX_COORD`]: the glyph is then `spoiled`, what was
/// collected is let go, and the draw is left to finish without keeping anything.
pub(super) struct PathPen {
    pub(super) path: BezPath,
    pub(super) spoiled: bool,
}

impl PathPen {
    pub(super) fn new() -> PathPen {
        PathPen { path: BezPath::new(), spoiled: false }
    }

    /// May a command with these coordinates be kept? A command that may not spoils the glyph.
    fn keeps(&mut self, coordinates: &[f32]) -> bool {
        if self.spoiled {
            return false;
        }
        if self.path.elements().len() >= MAX_PATH_ELEMENTS || coordinates.iter().any(|c| !c.is_finite() || c.abs() > MAX_COORD) {
            self.spoiled = true;
            self.path = BezPath::new();
            return false;
        }
        crate::work::path_elements_held(self.path.elements().len() + 1);
        true
    }
}

impl PathSink for PathPen {
    fn move_to(&mut self, x: f32, y: f32) {
        if self.keeps(&[x, y]) {
            self.path.move_to((f64::from(x), f64::from(y)));
        }
    }
    fn line_to(&mut self, x: f32, y: f32) {
        if self.keeps(&[x, y]) {
            self.path.line_to((f64::from(x), f64::from(y)));
        }
    }
    fn quad_to(&mut self, cx0: f32, cy0: f32, x: f32, y: f32) {
        if self.keeps(&[cx0, cy0, x, y]) {
            self.path.quad_to((f64::from(cx0), f64::from(cy0)), (f64::from(x), f64::from(y)));
        }
    }
    fn curve_to(&mut self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32) {
        if self.keeps(&[cx0, cy0, cx1, cy1, x, y]) {
            self.path.curve_to((f64::from(cx0), f64::from(cy0)), (f64::from(cx1), f64::from(cy1)), (f64::from(x), f64::from(y)));
        }
    }
    fn close(&mut self) {
        if self.keeps(&[]) {
            self.path.close_path();
        }
    }
}
