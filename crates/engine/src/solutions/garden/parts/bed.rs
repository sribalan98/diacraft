//! One bed of a page: its frame, in the page's own units.

use super::Held;
use crate::draw::Pose;

/// One bed of a page: its frame, in the page's own units.
#[derive(Clone, Debug)]
pub(in crate::solutions::garden) struct Bed {
    pub id: u32,
    /// Its place among the page's top-level shapes, from the back.
    pub index: u32,
    pub pose: Pose,
    pub width: f64,
    pub height: f64,
    /// `Prop.BedLength` and `Prop.BedWidth`, which size the bed.
    pub length: Option<Held>,
    pub breadth: Option<Held>,
}

impl Bed {
    /// Whether the point of the page is in the bed's own frame (turned or flipped as it is). A bed with a size that is no positive number holds none.
    pub(in crate::solutions::garden) fn holds(&self, at: (f64, f64)) -> bool {
        const EDGE: f64 = 1e-6;
        if !(self.width.is_finite() && self.height.is_finite() && self.width > 0.0 && self.height > 0.0) {
            return false;
        }
        let (x, y) = self.pose.down(at);
        x >= -EDGE && y >= -EDGE && x <= self.width + EDGE && y <= self.height + EDGE
    }
}
