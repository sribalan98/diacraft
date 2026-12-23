//! The `a:fillToRect` of an `a:path` gradient: the focus rectangle, as the insets of its left, top, right and bottom sides from the same sides of the shape's box, in 100000ths of the box (ECMA-376's percentages; an inset may be negative or past 100000, which puts the focus outside the box).

/// The `a:fillToRect` of an `a:path` gradient: the focus rectangle, as the insets of its left, top, right and bottom sides from the same sides of
/// the shape's box, in 100000ths of the box (ECMA-376's percentages; an inset may be negative or past 100000, which puts the focus outside the
/// box). An attribute the part does not state is 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct FillToRect {
    pub l: i64,
    pub t: i64,
    pub r: i64,
    pub b: i64,
}

impl FillToRect {
    /// The four insets at 50000: a focus rectangle shrunk to the box's centre.
    pub const CENTRE: FillToRect = FillToRect { l: 50_000, t: 50_000, r: 50_000, b: 50_000 };

    /// The focus, the centre of the rectangle, in 200000ths of the box from its top-left corner, x right and y down:
    /// x = `l` + 100000 − `r` and y = `t` + 100000 − `b`. Exact for every inset an `i64` holds.
    pub fn focus(self) -> (i128, i128) {
        (i128::from(self.l) + 100_000 - i128::from(self.r), i128::from(self.t) + 100_000 - i128::from(self.b))
    }
}
