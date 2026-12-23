//! A shape of a link write: where it is, its rows and the row of the data set it is linked to.

use diacraft_doc::{Document, ShapeRef};

use crate::draw::shapedata::{self, SeenRow};
use crate::draw::{Problem, require_shape_indexed};

/// A shape of a link write: where it is, its rows and the row of the data set it is linked to.
pub(super) struct Target {
    pub(super) shape: u32,
    pub(super) row: u32,
    pub(super) at: ShapeRef,
    pub(super) rows: Vec<SeenRow>,
}

impl Target {
    pub(super) fn read(doc: &Document, page: u32, shape: u32, row: u32) -> Result<Target, Problem> {
        let at = require_shape_indexed(doc, page, shape)?;
        let rows = shapedata::seen_rows(doc, &at)?;
        Ok(Target { shape, row, at, rows })
    }

    /// Reads the rows again, after a write changed them. They are a reading of the shape, not a list of the drawing.
    pub(super) fn read_again(&mut self, doc: &Document) -> Result<(), Problem> {
        let Target { at, rows, .. } = self;
        *rows = shapedata::seen_rows(doc, at)?;
        Ok(())
    }
}
