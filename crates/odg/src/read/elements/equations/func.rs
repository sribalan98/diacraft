//! One function of one argument, or two.

/// One function of one argument, or two.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Func {
    Abs,
    Sqrt,
    Sin,
    Cos,
    Tan,
    Atan,
    Min,
    Max,
    Atan2,
}

impl Func {
    pub(super) fn of(name: &str) -> Option<(Func, usize)> {
        Some(match name {
            "abs" => (Func::Abs, 1),
            "sqrt" => (Func::Sqrt, 1),
            "sin" => (Func::Sin, 1),
            "cos" => (Func::Cos, 1),
            "tan" => (Func::Tan, 1),
            "atan" => (Func::Atan, 1),
            "min" => (Func::Min, 2),
            "max" => (Func::Max, 2),
            "atan2" => (Func::Atan2, 2),
            _ => return None,
        })
    }

    /// The ShapeSheet function the translation calls.
    pub(super) fn shown(self) -> &'static str {
        match self {
            Func::Abs => "ABS",
            Func::Sqrt => "SQRT",
            Func::Sin => "SIN",
            Func::Cos => "COS",
            Func::Tan => "TAN",
            Func::Atan => "ATAN",
            Func::Min => "MIN",
            Func::Max => "MAX",
            Func::Atan2 => "ATAN2",
        }
    }
}
