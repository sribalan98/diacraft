//! The `NURBS(knotLast, degree, xType, yType, x1, y1, knot1, weight1, ...)` constructor of a `NURBSTo` row.

use crate::error::GeomError;

use super::{MAX_CONSTRUCTOR_POINTS, call_arguments};

/// One tuple of a `NURBS` constructor: a control point, its knot and its weight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NurbsPoint {
    pub x: f64,
    pub y: f64,
    pub knot: f64,
    pub weight: f64,
}

/// The `NURBS(knotLast, degree, xType, yType, x1, y1, knot1, weight1, ...)` constructor of a `NURBSTo` row.
#[derive(Clone, Debug, PartialEq)]
pub struct Nurbs {
    /// The last knot of the list.
    pub last_knot: f64,
    /// The degree as the constructor holds it. It must be a whole number from 1 to 25 for the row to draw.
    pub degree: f64,
    /// `xType` of 0: every x of the tuples is a share of `Width` (`X` of the row is a length either way).
    pub x_is_share: bool,
    /// `yType` of 0: every y of the tuples is a share of `Height`.
    pub y_is_share: bool,
    /// The middle control points with their knots and weights.
    pub points: Vec<NurbsPoint>,
}

impl Nurbs {
    const NAME: &'static str = "NURBS";

    /// The constructor from its arguments: four, then groups of four. Seven arguments give an error (E-V2: `#VALUE!`), as does an
    /// argument that is not a finite number or more tuples than [`MAX_CONSTRUCTOR_POINTS`].
    pub fn from_args(args: &[f64]) -> Result<Nurbs, GeomError> {
        let bad = |problem| GeomError::BadConstructor { name: Self::NAME, problem };
        let Some((head, rest)) = args.split_first_chunk::<4>() else { return Err(bad("it needs four leading arguments")) };
        let (groups, odd) = rest.as_chunks::<4>();
        if !odd.is_empty() {
            return Err(bad("the tuples are not in groups of four"));
        }
        if groups.len() > MAX_CONSTRUCTOR_POINTS {
            return Err(bad("it holds too many points"));
        }
        if args.iter().any(|v| !v.is_finite()) {
            return Err(bad("an argument is not a finite number"));
        }
        let [last_knot, degree, x_type, y_type] = *head;
        let points = groups.iter().map(|&[x, y, knot, weight]| NurbsPoint { x, y, knot, weight }).collect();
        Ok(Nurbs { last_knot, degree, x_is_share: x_type == 0.0, y_is_share: y_type == 0.0, points })
    }

    /// The constructor from the text a cell's `V` holds (`NURBS(1,3,1,1,1,2,0,1,3,2,0,1)`: plain numbers).
    pub fn from_text(text: &str) -> Result<Nurbs, GeomError> {
        Nurbs::from_args(&call_arguments(text, Self::NAME, 4 + 4 * MAX_CONSTRUCTOR_POINTS)?)
    }
}
