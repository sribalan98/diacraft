//! Why a spline cannot be drawn (no usable constructor, a weight of 0 or less, knots that fall, or control points no more than the degree; and the hostile cases).

/// Why a spline cannot be drawn (no usable constructor, a weight of 0 or less, knots that fall, or control points no more
/// than the degree; and the hostile cases).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CurveProblem {
    /// The rows given are not a `NURBSTo` row, or not a `SplineStart` followed by `SplineKnot` rows.
    NotASplineRow,
    /// The `NURBSTo` row has no readable `E`.
    NoConstructor,
    /// The degree is not a whole number from 1 to 25 (a degree of 0 is no curve).
    BadDegree,
    /// The control points are no more than the degree.
    TooFewPoints,
    /// The weights or knots are not as many as the points need.
    CountMismatch,
    /// A weight is not a number above 0.
    BadWeight,
    /// The knots fall by more than rounding.
    KnotsFall,
    /// The first and last knots of the domain are equal: nothing to draw.
    EmptyDomain,
    /// More control points than a constructor may hold.
    TooLarge,
    /// A point or a knot is not a finite number.
    NotFinite,
    /// The section has spent the work it may on splines.
    TooMuchWork,
}

impl CurveProblem {
    /// The reason in words, for a warning.
    pub fn reason(self) -> &'static str {
        match self {
            CurveProblem::NotASplineRow => "the rows are not a spline",
            CurveProblem::NoConstructor => "the row has no readable NURBS constructor",
            CurveProblem::BadDegree => "the degree is not a whole number from 1 to 25",
            CurveProblem::TooFewPoints => "there are no more control points than the degree",
            CurveProblem::CountMismatch => "the weights or knots are not as many as the points need",
            CurveProblem::BadWeight => "a weight is not a number above 0",
            CurveProblem::KnotsFall => "the knots fall",
            CurveProblem::EmptyDomain => "the knots span nothing",
            CurveProblem::TooLarge => "there are too many control points",
            CurveProblem::NotFinite => "a point or a knot is not a finite number",
            CurveProblem::TooMuchWork => "the section has spent the work it may on splines",
        }
    }
}
