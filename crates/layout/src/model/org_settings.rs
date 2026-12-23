//! What an org chart layout is asked: the way the chart flows, how each shape's reports are set out, and the spaces between shapes.

use super::{Direction, Error, MAX_SIZE};

/// How a manager's reports are set out in an org chart (`org.rs`), in the flow's frame: across is the way a row of shapes runs, to the right of a flow down the page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Spread {
    /// The reports side by side under the manager, which is over the middle of them.
    #[default]
    Across,
    /// The reports in a column under the manager, a space to the **right** of its middle line (for a flow down the page; the side of the frame's across axis).
    After,
    /// The reports in a column under the manager, a space to the **left** of its middle line.
    Before,
}

/// What an org chart layout is asked: the way the chart flows, how each shape's reports are set out, and the spaces between shapes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OrgSettings<'a> {
    pub direction: Direction,
    /// The [`Spread`] of each shape, by its number in the graph; a shape past the end of the list is [`Spread::Across`].
    pub spreads: &'a [Spread],
    /// As [`Settings`](crate::Settings): the least space along the page's x and along its y, each a length of at least 0.
    pub gap_x: f64,
    pub gap_y: f64,
}

impl OrgSettings<'_> {
    pub(crate) fn check(&self) -> Result<(), Error> {
        if !(self.gap_x.is_finite() && self.gap_y.is_finite() && self.gap_x >= 0.0 && self.gap_y >= 0.0) {
            return Err(Error::Invalid("the spaces between shapes must be numbers of at least 0".to_owned()));
        }
        Ok(())
    }

    /// The gap that is used: cut to [`MAX_SIZE`].
    pub(crate) fn gaps(&self) -> (f64, f64) {
        (self.gap_x.min(MAX_SIZE), self.gap_y.min(MAX_SIZE))
    }
}
