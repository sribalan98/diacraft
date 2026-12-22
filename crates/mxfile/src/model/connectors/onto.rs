//! A connector's end whose terminal is another connector: **point glue to a connection point the reader adds** on that connector.
//!
//! * **The place** is draw.io's, from the other connector's points as the reader placed them, before anything is routed: a fixed end at those shares of the
//!   points' box plus its `Dx` and `Dy` px (a connector has no flip and no outline), a floating end half way along the path through them.
//! * **The row** is appended to the other connector's `Connection` section as a share of its length and a distance to the left of it, so that a stretch or a
//!   turn keeps it; a floating end's row is the middle of the path ([`MIDDLE_X`], [`MIDDLE_Y`]), so that it stays there when the connector is routed again. An end
//!   within half a px of a row of its kind takes that row; past [`MOST_ROWS`](crate::model::connectors::onto::target::MOST_ROWS) rows, an end is free.
//! * **The order** ([`Rounds`]): the connectors that end on none are made first, then each round places every end whose terminal has both its ends placed, until
//!   a round places none. An end still waiting is on a loop of connectors, and is free.
//! * **Work.** Each end is charged before it is placed, a connector's points are measured once, and the rows are charged before they are made.

mod axes;
mod rounds;
mod target;

pub use target::{MIDDLE_X, MIDDLE_Y};

pub(in crate::model) use axes::Axes;
use diacraft_doc::Shape;
pub(in crate::model) use rounds::Rounds;
use std::sync::Arc;
pub(in crate::model) use target::Target;

use crate::error::DrawioError;
use crate::model::{Builder, passes::cost};
use crate::report::{Reading, Unit};

impl Builder {
    /// Gives the made connector `shape` the rows the ends on it added, charged to the work and the memory of the model as every section is (its place in the sheet's list was paid with
    /// the sheet).
    pub(in crate::model) fn add_rows(&mut self, reading: &mut Reading<'_>, target: &Target, shape: &mut Arc<Shape>) -> Result<(), DrawioError> {
        let Some(section) = target.section(&mut self.forms())? else { return Ok(()) };
        let (mut bytes, mut items) = (cost::section(section.rows.capacity()), 1usize);
        for row in &section.rows {
            let (b, n) = cost::row(row);
            bytes = bytes.saturating_add(b);
            items = items.saturating_add(n);
        }
        reading.charge(Unit::ModelItems, u64::try_from(items).unwrap_or(u64::MAX))?;
        self.tally.charge(bytes)?;
        match self.let_go.as_mut() {
            // A read that only counts keeps no sheet whole: the rows are let go, as the sections of the shape were.
            Some(gone) => *gone = gone.saturating_add(u64::try_from(bytes).unwrap_or(u64::MAX)),
            None => Arc::make_mut(&mut Arc::make_mut(shape).sheet).sections.push(Arc::new(section)),
        }
        Ok(())
    }
}
