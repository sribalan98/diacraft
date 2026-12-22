//! Whether new connectors are straight-legged or curved: `LineRouteExt`, the tab's Appearance.

use super::whole;

/// Whether new connectors are straight-legged or curved: `LineRouteExt`, the tab's Appearance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Appearance {
    /// 1, and 0 as the default.
    Straight,
    /// 2.
    Curved,
}

impl Appearance {
    /// The code a write gives it (a 0 that is read as straight is written as 1, as the Connectors menu writes it).
    pub const fn code(self) -> u8 {
        match self {
            Appearance::Straight => 1,
            Appearance::Curved => 2,
        }
    }

    pub const fn word(self) -> &'static str {
        match self {
            Appearance::Straight => "straight",
            Appearance::Curved => "curved",
        }
    }

    pub fn of(code: f64) -> Appearance {
        if whole(code) == Some(2) { Appearance::Curved } else { Appearance::Straight }
    }
}
