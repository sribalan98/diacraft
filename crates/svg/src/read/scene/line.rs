//! A line as the walk finds it: its ink, width, cap and pattern.

use kurbo::Rect;

use crate::read::scene::Ink;

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub ink: Ink,
    /// The width in pixels.
    pub width: f64,
    /// The widest the line paints under the element's map, in pixels: its width times the larger singular value of the map's linear part.
    pub widest: f64,
    /// The shape cell `LineCap`: 0 round, 1 flat, 2 projecting.
    pub cap: u8,
    /// The shape cell `LinePattern`: 1 solid, 2 dashed, 3 dotted, 4 a dash and a dot.
    pub pattern: u8,
    /// The box of the tips of the SVG's mitred corners, which reach past half the width, in viewport pixels. The shapes made do not use it;
    /// a clip path has to hold it.
    pub corners: Option<Rect>,
}

impl Line {
    /// The `LinePattern` of the program's own that is nearest to `dashes` (a mark, a gap, a mark...) on a line `width` wide: 1 solid, 2 dashed, 3 dotted, 4 a dash and a dot.
    pub fn nearest_pattern(dashes: &[f64], width: f64) -> u8 {
        if dashes.is_empty() {
            return 1;
        }
        let short = |d: &f64| *d <= 1.5 * width;
        let marks = || dashes.iter().step_by(2);
        match (marks().any(short), marks().any(|d| !short(d))) {
            (true, true) => 4,
            (true, false) => 3,
            _ => 2,
        }
    }
}
