//! A closed form, in the mark's frame: x runs back along the line from the tip, y across it, both in units of `S`.

/// A closed form, in the mark's frame: x runs back along the line from the tip, y across it, both in units of `S`.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Form {
    /// A closed polygon.
    Poly(Vec<(f64, f64)>),
    /// A disc with its centre `x` back from the tip and this radius.
    Disc(f64, f64),
    /// A square with its centre `x` back from the tip and this half side.
    Square(f64, f64),
}

impl Form {
    /// How far back from the tip the form reaches.
    pub(super) fn back(&self) -> f64 {
        match self {
            Form::Poly(points) => points.iter().map(|p| p.0).fold(f64::MIN, f64::max),
            Form::Disc(x, r) | Form::Square(x, r) => x + r,
        }
    }
}
