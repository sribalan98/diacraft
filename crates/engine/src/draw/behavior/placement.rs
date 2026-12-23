//! The Placement behavior list: what `ObjType` says of a two-dimensional shape.

use crate::draw::obstacle::{NEITHER, PLACEABLE, obj_kind};

/// The Placement behavior list: what `ObjType` says of a two-dimensional shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Placement {
    /// *Let the application decide*: `ObjType` 0, placeable once a connector is glued to the shape.
    Auto,
    /// *Lay out and route around*: `ObjType` 1, always placeable.
    RouteAround,
    /// *Do not lay out and route around*: `ObjType` 4, neither.
    None,
}

impl Placement {
    /// The three, in the order of the list.
    pub const ALL: [Placement; 3] = [Placement::Auto, Placement::RouteAround, Placement::None];

    /// The `ObjType` flags it writes: 0, 1 or 4.
    pub const fn flags(self) -> u8 {
        match self {
            Placement::Auto => 0,
            Placement::RouteAround => PLACEABLE,
            Placement::None => NEITHER,
        }
    }

    /// The word a command takes for it.
    pub const fn word(self) -> &'static str {
        match self {
            Placement::Auto => "auto",
            Placement::RouteAround => "route_around",
            Placement::None => "none",
        }
    }

    /// The choice a word names (`auto`, `route_around` or `none`, in any case, with `-` or a space for `_`).
    pub fn from_word(word: &str) -> Option<Placement> {
        let word = word.trim().to_ascii_lowercase().replace(['-', ' '], "_");
        Placement::ALL.into_iter().find(|p| p.word() == word)
    }

    /// The choice the flags of an `ObjType` show: 4 is none, and else 1 is route around. Everything else (0, 2, a group's 8 alone) is auto.
    pub(super) const fn of_flags(flags: u8) -> Placement {
        let kind = obj_kind(flags);
        if kind.neither {
            Placement::None
        } else if kind.placeable {
            Placement::RouteAround
        } else {
            Placement::Auto
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/behavior/placement/tests.rs"]
mod tests;
