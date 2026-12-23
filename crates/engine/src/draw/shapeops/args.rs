//! What a command is given besides the shapes: the distance of Offset, and the tolerance and flags of Fit Curve.

use super::Op;

/// The nearest an Offset's copy may be (SHAPEOPS-PRECISION): curved edges of a result are within 1E-4 of the exact one, so a copy nearer than that cannot be told from
/// the shape it copies. In the cells' own units. Ours, not the reference app's.
const MIN_OFFSET: f64 = 1.0e-4;

/// The farthest a coordinate, a distance or a tolerance may be from nothing, in the cells' own units: the path library's sweep takes coordinates up to about 7E13, and the
/// work near the origin that a command does (the middle of what is worked on moved to it) leaves this much to the shapes' size and to the arguments.
pub(crate) const MAX_REACH: f64 = 5.0e13;

/// The most a path library call may be given to work on, in the cells' own units, for Offset: the sweep's tolerance is 64 units of the last place of a coordinate, which is
/// under 1E-5 for coordinates up to 7E8 after the paths are moved to their own middle, and Offset works at 1,000 times the size, where the tolerance it is given (0.01) is
/// the same 1E-5. It is half the extent of a section and twice the distance, so shapes any distance apart (up to what the cells hold) are each worked on near its own
/// origin, and a distance is refused past half of it (the farthest copy is a stroke of twice the distance from the path).
pub(crate) const MAX_WORK_EXTENT: f64 = 7.0e8;

/// The farthest an Offset's copy may be, the same limit seen from the distance: a stroke of twice the distance has to be inside [`MAX_WORK_EXTENT`].
const MAX_OFFSET: f64 = MAX_WORK_EXTENT / 2.0;

/// What a command is given besides the shapes: the distance of Offset, and the tolerance and flags of Fit Curve. The others read none of it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Args {
    /// Offset's distance, in the cells' own units (inches on a page of the default scale): positive.
    pub distance: f64,
    /// Fit Curve's tolerance, in the same units: how far the new paths may stray from the old ones. 0 asks for an exact match.
    pub tolerance: f64,
    /// Fit Curve's flags: a sum of [`Args::PERIODIC`], [`Args::DO_CIRCLES`] and [`Args::ABRUPT`].
    pub flags: u32,
}

impl Args {
    /// `visSplinePeriodic`: a closed path is fitted as a loop, so the seam where it closes is not forced to be a vertex.
    pub const PERIODIC: u32 = 1;
    /// `visSplineDoCircles`: circular arcs for what is found to be circular, and not splines.
    pub const DO_CIRCLES: u32 = 2;
    /// `visSplineAbrupt`: a spline is broken wherever the direction changes abruptly.
    pub const ABRUPT: u32 = 4;
    /// The three together: the flags are a sum of some of them, so they are at most this.
    const ALL: u32 = 7;

    /// Whether the arguments are ones `op` can run with, and if not why not in words: Offset's distance is positive, finite and no smaller than [`MIN_OFFSET`] and no larger
    /// than [`MAX_OFFSET`], Fit Curve's tolerance is not negative, finite and no larger than [`MAX_REACH`], and its flags a sum of the three. The other operations
    /// take none.
    pub(crate) fn check(&self, op: Op) -> Result<(), crate::draw::Problem> {
        use crate::draw::Problem;
        match op {
            Op::Offset => {
                if !self.distance.is_finite() || self.distance <= 0.0 {
                    return Err(Problem::bad("Offset needs a distance above 0 (a number that is not finite, 0 and less are refused)"));
                }
                if self.distance < MIN_OFFSET {
                    return Err(Problem::bad(format!(
                        "Offset needs a distance of at least {MIN_OFFSET}: a result is accurate to 1E-4, so a nearer copy cannot be told from the shape"
                    )));
                }
                if self.distance > MAX_OFFSET {
                    return Err(Problem::bad(format!(
                        "Offset needs a distance of at most {MAX_OFFSET} (a copy of a path is a stroke of twice the distance, and a stroke more than {MAX_WORK_EXTENT} across is too large for the path library)"
                    )));
                }
            }
            Op::FitCurve => {
                if !self.tolerance.is_finite() || self.tolerance < 0.0 {
                    return Err(Problem::bad("Fit Curve needs a tolerance of 0 or more (0 asks for an exact match)"));
                }
                if self.tolerance > MAX_REACH {
                    return Err(Problem::bad(format!("Fit Curve needs a tolerance of at most {MAX_REACH}")));
                }
                if self.flags > Args::ALL {
                    return Err(Problem::bad(
                        "Fit Curve's flags are 0 or a sum of 1 (periodic splines), 2 (circular arcs) and 4 (break at abrupt changes)",
                    ));
                }
            }
            Op::Union | Op::Combine | Op::Fragment | Op::Intersect | Op::Subtract | Op::Join | Op::Trim => {}
        }
        Ok(())
    }
}
