//! One of the two ends of the line.

/// One of the two ends of the line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum End {
    Begin,
    End,
}

impl End {
    pub(super) fn x(self) -> &'static str {
        match self {
            End::Begin => "BeginX",
            End::End => "EndX",
        }
    }

    pub(super) fn y(self) -> &'static str {
        match self {
            End::Begin => "BeginY",
            End::End => "EndY",
        }
    }

    pub(super) fn other(self) -> End {
        match self {
            End::Begin => End::End,
            End::End => End::Begin,
        }
    }
}
