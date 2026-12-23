//! The grid of one axis as it is drawn: its finest lines, which are also the lines a drag snaps to, and how they are grouped into majors and levels of subdivision, each of which takes one of the four grays.

use super::{Ladder, Marks};

/// The grid of one axis as it is drawn: its finest lines, which are also the lines a drag snaps to, and how they are grouped into
/// majors and levels of subdivision, each of which takes one of the four grays.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GridLook {
    /// The lines drawn, at the finest pitch, in paper inches.
    pub lines: Marks,
    /// How many finest steps make a major: 1 when every line is a major (a fixed grid, or a variable one whose finest is its major).
    pub per_major: u32,
    /// A fixed grid (density 0): one gray and no major.
    pub fixed: bool,
    /// The ladder of the page's unit, which decides how the steps of a major take their grays.
    pub ladder: Ladder,
}

impl GridLook {
    /// The gray of the line `index` steps from the origin (observed for decimal pages, the form **our inference**): 0 for a major (218),
    /// then 1, 2 and 3 (228, 233, 240). The steps are counted from the major below the line, n to a major: a step at a whole multiple of h = n / 2
    /// (rounded down) takes 228, any other at a whole multiple of q (a fifth of n on a decimal page, a quarter on a fractional-inch or a feet-and-inch
    /// one, rounded down, at least 1) takes 233, and the rest 240.
    pub fn tone(&self, index: i64) -> usize {
        let n = i64::from(self.per_major.max(1));
        let step = index.rem_euclid(n);
        if step == 0 {
            return 0;
        }
        let half = (n / 2).max(1);
        let q = (n / i64::from(self.ladder.quarter_or_fifth())).max(1);
        if step % half == 0 {
            1
        } else if step % q == 0 {
            2
        } else {
            3
        }
    }
}
