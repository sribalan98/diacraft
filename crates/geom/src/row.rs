//! The rows of a `Geometry` section, as evaluated numbers (the table of the 15 row types).
//!
//! `geom` takes numbers already evaluated by the formula engine: `V` of each cell, in inches for a length, radians for an angle,
//! and a share for a cell of a relative row. The fields are named for what the spec says the cell means; the doc of each row
//! gives the cell letters.

mod nurbs;
mod polyline;

pub use nurbs::{Nurbs, NurbsPoint};
pub use polyline::Polyline;

use crate::error::GeomError;

/// The most points a `POLYLINE` or `NURBS` constructor may hold. The most in files are 490 pairs and 773 tuples.
pub const MAX_CONSTRUCTOR_POINTS: usize = 50_000;

/// The longest constructor text read (the `V` of an `A` or `E` cell).
pub const MAX_CONSTRUCTOR_TEXT: usize = 4 << 20;

/// One row of a `Geometry` section.
#[derive(Clone, Debug, PartialEq)]
pub enum GeomRow {
    /// `X`, `Y`: where the pen goes, with no mark.
    MoveTo { x: f64, y: f64 },
    /// `X`, `Y` as shares of `Width` and `Height`.
    RelMoveTo { x: f64, y: f64 },
    /// `X`, `Y`: a straight segment from the pen.
    LineTo { x: f64, y: f64 },
    /// `X`, `Y` as shares of `Width` and `Height`.
    RelLineTo { x: f64, y: f64 },
    /// `X`, `Y`: the end; `A`: the bow, how far the arc's middle stands from the chord's, signed.
    ArcTo { x: f64, y: f64, bow: f64 },
    /// `X`, `Y`: the end; `A`, `B`: a point the arc passes through; `C`: the angle of the axis the ratio is along, in radians;
    /// `D`: the ratio of that axis to the other.
    EllipticalArcTo { x: f64, y: f64, mid_x: f64, mid_y: f64, angle: f64, ratio: f64 },
    /// As [`GeomRow::EllipticalArcTo`] with `X`, `Y`, `A` and `B` as shares of `Width` and `Height`; `C` and `D` are not scaled.
    RelEllipticalArcTo { x: f64, y: f64, mid_x: f64, mid_y: f64, angle: f64, ratio: f64 },
    /// `X`, `Y`: the end; `A`: the `POLYLINE` constructor, `None` when it cannot be read.
    PolylineTo { x: f64, y: f64, polyline: Option<Polyline> },
    /// `X`, `Y`: the last control point; `A`: the second-to-last knot; `B`: the last weight; `C`: the first knot; `D`: the first
    /// weight; `E`: the `NURBS` constructor, `None` when it cannot be read.
    NurbsTo { x: f64, y: f64, second_last_knot: f64, last_weight: f64, first_knot: f64, first_weight: f64, nurbs: Option<Nurbs> },
    /// `X`, `Y`: the second control point; `A`: the second knot; `B`: the first knot; `C`: the last knot; `D`: the degree.
    SplineStart { x: f64, y: f64, second_knot: f64, first_knot: f64, last_knot: f64, degree: f64 },
    /// `X`, `Y`: the next control point; `A`: its knot.
    SplineKnot { x: f64, y: f64, knot: f64 },
    /// `X`, `Y`: the end; `A`, `B`: the first control point; `C`, `D`: the second; all shares.
    RelCubBezTo { x: f64, y: f64, c1_x: f64, c1_y: f64, c2_x: f64, c2_y: f64 },
    /// `X`, `Y`: the end; `A`, `B`: the control point; all shares.
    RelQuadBezTo { x: f64, y: f64, c_x: f64, c_y: f64 },
    /// `X`, `Y`: the centre; `A`, `B`: the first point; `C`, `D`: the second point. Alone in its section.
    Ellipse { x: f64, y: f64, first_x: f64, first_y: f64, second_x: f64, second_y: f64 },
    /// `X`, `Y`: the first point; `A`, `B`: the second point. Alone in its section.
    InfiniteLine { x: f64, y: f64, other_x: f64, other_y: f64 },
}

/// The numbers of a call `NAME(n1,n2,...)` in the text of a cell's value: the name in any case, white space anywhere between tokens,
/// and plain finite numbers (formula-language R16) as the arguments. At most `max_args` arguments are read.
fn call_arguments(text: &str, name: &'static str, max_args: usize) -> Result<Vec<f64>, GeomError> {
    let bad = |problem| GeomError::BadConstructor { name, problem };
    if text.len() > MAX_CONSTRUCTOR_TEXT {
        return Err(bad("the text is too long"));
    }
    let text = text.trim();
    let head = text.get(..name.len()).ok_or_else(|| bad("it is not a call of that name"))?;
    if !head.eq_ignore_ascii_case(name) {
        return Err(bad("it is not a call of that name"));
    }
    let rest = text.get(name.len()..).unwrap_or_default().trim_start();
    let inner = rest.strip_prefix('(').and_then(|r| r.strip_suffix(')')).ok_or_else(|| bad("it is not a parenthesised list"))?;
    if inner.trim().is_empty() {
        return Ok(Vec::new());
    }
    let mut args = Vec::new();
    for piece in inner.split(',') {
        if args.len() >= max_args {
            return Err(bad("it holds too many arguments"));
        }
        match piece.trim().parse::<f64>() {
            Ok(number) if number.is_finite() => args.push(number),
            _ => return Err(bad("an argument is not a finite number")),
        }
    }
    Ok(args)
}
