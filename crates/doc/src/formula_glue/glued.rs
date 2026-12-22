//! Which cells of a shape a record is for: one end of a 1-D shape, the pin, or the angle.

use crate::parts::part::Connect;

/// `FromPart` of a 1-D shape's begin point.
pub const FROM_BEGIN: u32 = 9;

/// `FromPart` of a 1-D shape's end point.
pub const FROM_END: u32 = 12;

/// `FromPart` of a shape's angle.
pub(crate) const FROM_ANGLE: u32 = 13;

/// `FromPart` of a shape's pin.
pub(crate) const FROM_PIN: u32 = 14;

/// Which cells of a shape a record is for: one end of a 1-D shape, the pin, or the angle. A file's `Connect` row for one of them stops a record being derived for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Glued {
    Begin,
    End,
    Pin,
    Angle,
}

impl Glued {
    /// What a `FromCell` names, or `None` for a cell no derived record is made for (a control handle's, a guide's alignment).
    fn of_cell(cell: &str) -> Option<Glued> {
        match cell {
            "BeginX" | "BeginY" => Some(Glued::Begin),
            "EndX" | "EndY" => Some(Glued::End),
            "PinX" | "PinY" => Some(Glued::Pin),
            "Angle" => Some(Glued::Angle),
            _ => None,
        }
    }

    /// What a `FromPart` names, for a record with no `FromCell`: the begin point or either of its coordinates (9, 7, 8), the end point or either
    /// of its coordinates (12, 10, 11), the angle (13) and the pin (14). `None` for any other part.
    fn of_part(part: u32) -> Option<Glued> {
        match part {
            FROM_BEGIN | 7 | 8 => Some(Glued::Begin),
            FROM_END | 10 | 11 => Some(Glued::End),
            FROM_ANGLE => Some(Glued::Angle),
            FROM_PIN => Some(Glued::Pin),
            _ => None,
        }
    }

    /// What a record of the file is for: its `FromCell` says, and its `FromPart` where it has no `FromCell`.
    pub(super) fn of_record(connect: &Connect) -> Option<Glued> {
        match connect.from_cell.as_deref() {
            Some(cell) => Glued::of_cell(cell),
            None => Glued::of_part(connect.from_part?),
        }
    }

    pub(super) fn cell_name(self) -> &'static str {
        match self {
            Glued::Begin => "BeginX",
            Glued::End => "EndX",
            Glued::Pin => "PinX",
            Glued::Angle => "Angle",
        }
    }

    pub(super) fn part_code(self) -> u32 {
        match self {
            Glued::Begin => FROM_BEGIN,
            Glued::End => FROM_END,
            Glued::Pin => FROM_PIN,
            Glued::Angle => FROM_ANGLE,
        }
    }
}
