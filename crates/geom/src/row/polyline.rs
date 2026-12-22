//! The `POLYLINE(xType, yType, x1, y1, ...)` constructor of a `PolylineTo` row.

use crate::error::GeomError;

use super::{MAX_CONSTRUCTOR_POINTS, call_arguments};

/// The `POLYLINE(xType, yType, x1, y1, ...)` constructor of a `PolylineTo` row.
#[derive(Clone, Debug, PartialEq)]
pub struct Polyline {
    /// `xType` of 0: every x is a share of `Width`. Any other value: a length in the shape's frame.
    pub x_is_share: bool,
    /// `yType` of 0: every y is a share of `Height`.
    pub y_is_share: bool,
    /// The vertices, before the last one that `X` and `Y` give.
    pub points: Vec<(f64, f64)>,
}

impl Polyline {
    const NAME: &'static str = "POLYLINE";

    /// The constructor from its arguments: two types, then pairs. An odd count gives an error (`POLYLINE(0,0,0.25)` is `#VALUE!`),
    /// and so does an argument that is not a finite number, or more points than [`MAX_CONSTRUCTOR_POINTS`].
    pub fn from_args(args: &[f64]) -> Result<Polyline, GeomError> {
        let bad = |problem| GeomError::BadConstructor { name: Self::NAME, problem };
        let Some((types, rest)) = args.split_first_chunk::<2>() else { return Err(bad("it needs two types before the pairs")) };
        let (pairs, odd) = rest.as_chunks::<2>();
        if !odd.is_empty() {
            return Err(bad("the points are not in pairs"));
        }
        if pairs.len() > MAX_CONSTRUCTOR_POINTS {
            return Err(bad("it holds too many points"));
        }
        if args.iter().any(|v| !v.is_finite()) {
            return Err(bad("an argument is not a finite number"));
        }
        let [x_type, y_type] = *types;
        let points = pairs.iter().map(|&[x, y]| (x, y)).collect();
        Ok(Polyline { x_is_share: x_type == 0.0, y_is_share: y_type == 0.0, points })
    }

    /// The constructor from the text a cell's `V` holds (`POLYLINE(0,0,0.5,0.5)`: plain numbers).
    pub fn from_text(text: &str) -> Result<Polyline, GeomError> {
        Polyline::from_args(&call_arguments(text, Self::NAME, 2 + 2 * MAX_CONSTRUCTOR_POINTS)?)
    }
}
