//! What a layout is asked.

use super::{Direction, Error, MAX_SIZE, Side};

/// Where a parent sits over its children in a hierarchy: with the first of them (`Start`: the left of a flow down or up, the top of one across), in the middle of
/// them, or with the last (`End`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Start,
    Center,
    End,
}

/// How the shapes are placed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    /// Layers of shapes along the flow, a connector pointing from one layer to a later one: the shapes ordered in their layers so that connectors cross as little
    /// as the pass finds, and set across so that connectors run straight where they can (`layered.rs`). A connector that passes a layer takes no room in
    /// it, and has a lane round its shapes (`lanes.rs`).
    Flowchart(Direction),
    /// A tree (the connectors from the shapes that nothing points to, each shape taken once): a parent over its children, which share the width their own subtrees need
    /// (`tree.rs`).
    Hierarchy(Direction, Align),
    /// A tree as an outline: the shapes of a parent's children one after another along `run`, each level set off from the one before along `level`, which is across
    /// `run`. `CompactTree { run: Down, level: Right }` is a list read down the page with each level indented to the right (`tree.rs`).
    CompactTree { run: Side, level: Side },
    /// A tree in rings about its root, a shape's children in the arc of the ring that its own subtree needs (`round.rs`).
    Radial,
    /// Every shape of a part of the diagram on one circle, joined shapes near each other (`round.rs`).
    Circular,
}

/// What a layout is asked.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub style: Style,
    /// The least space between two shapes across a layer or along an outline's run (`AvenueSizeX`) and the least between two layers (`AvenueSizeY`), for a flow
    /// along y; they swap for a flow along x. Each is a length of at least 0.
    pub gap_x: f64,
    pub gap_y: f64,
}

impl Settings {
    pub(crate) fn check(&self) -> Result<(), Error> {
        if !(self.gap_x.is_finite() && self.gap_y.is_finite() && self.gap_x >= 0.0 && self.gap_y >= 0.0) {
            return Err(Error::Invalid("the spaces between shapes must be numbers of at least 0".to_owned()));
        }
        if let Style::CompactTree { run, level } = self.style
            && run.is_vertical() == level.is_vertical()
        {
            return Err(Error::Invalid("a compact tree runs along one axis and sets its levels off along the other".to_owned()));
        }
        Ok(())
    }

    /// The gap that is used: cut to [`MAX_SIZE`].
    pub(crate) fn gaps(&self) -> (f64, f64) {
        (self.gap_x.min(MAX_SIZE), self.gap_y.min(MAX_SIZE))
    }
}
