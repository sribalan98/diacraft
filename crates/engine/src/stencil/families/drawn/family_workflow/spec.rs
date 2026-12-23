//! How one master of the workflow stencils is written down: the fields of its spec that DiaCraft acts on. [`super::data`] holds one [`Def`] for each of the 290.

use super::glyphs::Glyph;
use super::pictures::Art;
use crate::stencil::Point;

/// What the heading of a frame of Workflow Stages and Steps carries besides its words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mark {
    /// A stage: the filled heading strip alone.
    None,
    /// A step: a heading strip closed by a thin line, with no fill of its own.
    Thin,
    /// An app step: a small shield in the heading.
    Shield,
    /// A loop with a condition: a round arrow.
    Loop,
    /// A loop that runs a count of times: the round arrow and a small n.
    LoopCount,
}

/// What draws a master, and how it behaves as a shape.
#[derive(Clone, Copy, Debug)]
pub(super) enum Kind {
    /// A flat pictogram of a work-flow stencil, with its name below it.
    Picture(Art),
    /// The same pictogram of a 3-D stencil: the one shared relief ([`super::relief`]), with no connection points and no layer.
    Relief(Art),
    /// The box of a workflow action: a glyph of its group at the left, its name inside.
    Action(Glyph),
    /// The box of an action of the earlier workflow notation.
    ClassicAction(Glyph),
    /// The box of a workflow condition: a small diamond at its left.
    Condition,
    /// The box of a condition of the earlier notation.
    ClassicCondition,
    /// The start or the end of a workflow of the earlier notation: a small circle with its name below.
    Terminator(Glyph),
    /// A stage, a step or a loop: a container with a heading.
    Frame(Mark),
    /// A stage drawn as one small box.
    SimpleStage,
    /// The start (`true`) or the end of a parallel block.
    Parallel(bool),
    /// The start of a workflow of the later notation.
    Start,
    /// The point a flow enters a stage by (`true`) or leaves it by: a hidden master.
    Endpoint(bool),
    /// A condition made of others: a hidden master.
    Compound,
    /// The self-routing line of a 3-D stencil.
    Connector,
}

/// One row of a master's `Actions` section, as the spec lists it.
#[derive(Clone, Copy, Debug)]
pub(super) struct MenuRow {
    pub row: &'static str,
    /// The text the spec gives, without the percent sign that puts an item at the bottom.
    pub menu: &'static str,
    pub begins_group: bool,
    pub at_bottom: bool,
    /// The item belongs to an action tag, which DiaCraft leaves out: it is held and on no menu.
    pub tagged: bool,
}

/// One master, as its spec gives it (fields M1 to M18 where DiaCraft acts on them).
#[derive(Clone, Copy, Debug)]
pub(super) struct Def {
    /// The ordinal of the master in its stencil: DiaCraft's order, which the spec's key ends in. Never reused.
    pub at: u16,
    pub id: &'static str,
    pub name: &'static str,
    pub hidden: bool,
    /// The size on drop in millimetres, the file the tester opened; for a line, its length and 0.
    pub mm: (f64, f64),
    pub kind: Kind,
    /// Connection points, as shares of the box.
    pub points: &'static [Point],
    /// The names of the first points, where the spec names them.
    pub point_names: &'static [&'static str],
    /// The line weight in points.
    pub line_pt: f64,
    /// The protection cells that hold 1.
    pub locks: &'static [&'static str],
    /// `ObjType`: 0 writes none (the program decides).
    pub obj: u8,
    /// `GlueType`: 0 writes none.
    pub glue: u8,
    /// The layers a drop puts the shape on (field M14): one, or none for a 3-D pictogram.
    pub layers: &'static [&'static str],
    /// The text the shape shows when it is dropped; empty for none.
    pub text: &'static str,
    pub menu: &'static [MenuRow],
}

impl Def {
    /// Whether the master is a line: it has a length and no height.
    pub(super) const fn is_line(&self) -> bool {
        matches!(self.kind, Kind::Connector)
    }
}

pub(super) const fn menu(row: &'static str, menu: &'static str, begins_group: bool, at_bottom: bool, tagged: bool) -> MenuRow {
    MenuRow { row, menu, begins_group, at_bottom, tagged }
}
