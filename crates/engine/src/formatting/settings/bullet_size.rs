//! The size of a bullet (`BulletFontSize`): a share of the paragraph's first character, or a size in points.

use super::{MAX_SHARE_PERCENT, MAX_TEXT_INCHES};
use crate::draw::Problem;

/// The size of a bullet (`BulletFontSize`): a share of the paragraph's first character, or a size in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BulletSize {
    Percent(f64),
    Points(f64),
}

impl BulletSize {
    /// The value `BulletFontSize` holds: a share below 0, a size in inches above it.
    pub fn cell(self) -> f64 {
        match self {
            BulletSize::Percent(p) => -p / 100.0,
            BulletSize::Points(q) => q / 72.0,
        }
    }

    /// What a `BulletFontSize` holds: above 0 a size, below 0 a share, 0 the size of the text.
    pub fn from_cell(v: f64) -> BulletSize {
        if v > 0.0 {
            BulletSize::Points(v * 72.0)
        } else if v < 0.0 {
            BulletSize::Percent(-v * 100.0)
        } else {
            BulletSize::Percent(100.0)
        }
    }

    pub(super) fn check(self) -> Result<(), Problem> {
        match self {
            BulletSize::Percent(p) if !(p.is_finite() && p > 0.0 && p <= MAX_SHARE_PERCENT) => {
                Err(Problem::bad(format!("`bullet_size` must be more than 0 and at most {MAX_SHARE_PERCENT} percent")))
            }
            BulletSize::Points(q) if !(q.is_finite() && q > 0.0 && q <= MAX_TEXT_INCHES * 72.0) => {
                Err(Problem::bad(format!("`bullet_points` must be more than 0 and at most {} points", MAX_TEXT_INCHES * 72.0)))
            }
            _ => Ok(()),
        }
    }
}
