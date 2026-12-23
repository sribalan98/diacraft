//! Which end of a connector.

/// Which end of a connector.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Which {
    Begin,
    End,
}

impl Which {
    pub(in crate::draw) fn x_cell(self) -> &'static str {
        match self {
            Which::Begin => "BeginX",
            Which::End => "EndX",
        }
    }

    pub(in crate::draw) fn y_cell(self) -> &'static str {
        match self {
            Which::Begin => "BeginY",
            Which::End => "EndY",
        }
    }

    /// `FromPart` of the `Connect` row of this end (9 begin point, 12 end point).
    pub(super) fn part_code(self) -> u32 {
        match self {
            Which::Begin => 9,
            Which::End => 12,
        }
    }
}
