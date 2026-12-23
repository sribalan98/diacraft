//! What the writing of one shape's cells shares.

use diacraft_doc::Cell as DocCell;

use super::Turned;
use crate::model::drawing::groups::Frame;
use crate::model::passes::builder::PageFacts;
use crate::model::passes::walk::Place;
use crate::read::cells::Cell;
use crate::style::{Direction, Key, Paints, Style};

/// What the writing of one shape's cells shares.
pub(super) struct Cx<'a> {
    pub(super) cell: &'a Cell,
    pub(super) style: &'a Style,
    pub(super) paints: Paints,
    pub(super) place: Place,
    pub(super) parent: Option<Frame>,
    pub(super) page: &'a PageFacts<'a>,
    pub(super) group: bool,
    pub(super) hidden: bool,
    /// How `direction` turns the shape's frame, for the one kind of shape that is turned so.
    pub(super) turned: Option<Turned>,
    /// The pin of a figure on a connector, which its box does not give.
    pub(super) figure: Option<(DocCell, DocCell)>,
}

impl Cx<'_> {
    /// The cell's size in px as its frame has it: its box, with the sides swapped for a frame turned a quarter.
    pub(super) fn frame_px(&self) -> (f64, f64) {
        let (w, h) = (self.place.rect.width, self.place.rect.height);
        self.turned.map_or((w, h), |turned| turned.size((w, h)))
    }

    /// The flips the frame holds: the file's `flipH` and `flipV`, changed about for a frame turned a quarter; none for a group, whose outline is mirrored.
    pub(super) fn flips(&self) -> (bool, bool) {
        if self.group {
            return (false, false);
        }
        let file = (self.style.flag(Key::FlipH), self.style.flag(Key::FlipV));
        self.turned.map_or(file, |turned| turned.flips(file))
    }

    /// The direction that turns the shape's outline inside its box: none for a shape whose frame is turned, which is built in the turned frame.
    pub(super) fn direction(&self) -> Direction {
        if self.turned.is_some() { Direction::East } else { self.style.direction() }
    }
}
