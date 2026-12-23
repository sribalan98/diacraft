//! Where on its node an edge ends: a compass point, a named port, or the whole node.

use crate::graph::Port;

/// The names of the compass points.
const NAMES: [(&str, Compass); 10] = [
    ("n", Compass::North),
    ("ne", Compass::NorthEast),
    ("e", Compass::East),
    ("se", Compass::SouthEast),
    ("s", Compass::South),
    ("sw", Compass::SouthWest),
    ("w", Compass::West),
    ("nw", Compass::NorthWest),
    ("c", Compass::Any),
    ("_", Compass::Any),
];

/// A compass point of a node's box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Compass {
    North,
    NorthEast,
    East,
    SouthEast,
    South,
    SouthWest,
    West,
    NorthWest,
    /// `c`, the centre, and `_`, any side: both leave the place to the drawing.
    Any,
}

/// What a port of an edge comes to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Spot<'a> {
    At(Compass),
    /// A port of the node by its name, which is glued to the whole node.
    Named(&'a str),
}

impl Compass {
    /// The point `name` names, in lower case as the language writes it.
    fn of(name: &str) -> Option<Compass> {
        NAMES.iter().find(|(known, _)| *known == name).map(|(_, point)| *point)
    }
}

impl Port {
    /// The port an attribute `headport` or `tailport` says.
    pub(crate) fn words(text: &str) -> (&str, Option<&str>) {
        text.split_once(':').map_or((text, None), |(first, second)| (first, Some(second)))
    }
}

/// `name` when it is the name of a compass point.
pub(crate) fn compass_name(name: &str) -> Option<&'static str> {
    NAMES.iter().find(|(known, _)| *known == name).map(|(known, _)| *known)
}

/// What `first` and `second`, the words of a port, name on a node whose label has the ports `own` with the names of compass points: those names are the node's ports there, and
/// compass points on any other node.
pub(crate) fn spot<'a>(first: &'a str, second: Option<&str>, own: &[&str]) -> Spot<'a> {
    match Compass::of(first) {
        Some(point) if second.is_none() && !own.contains(&first) => Spot::At(point),
        _ => Spot::Named(first),
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/dot/src/port/tests.rs"]
mod tests;
