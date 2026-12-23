//! The rows and the parts a label comes to as they are made.

use std::sync::Arc;

use diacraft_doc::{Cell, Row};

use super::Parts;
use crate::error::DrawioError;
use crate::model::contents::placeholders::{Expander, Kind, Piece};
use crate::model::passes::fixups::What;
use crate::model::{Builder, contents::data, passes::cost};
use crate::report::{Reading, Unit};

/// The rows and the parts a label comes to as they are made.
pub(super) struct Emit<'a> {
    pub(super) parts: Parts,
    pub(super) fields: Vec<Arc<Row>>,
    pub(super) expander: Option<Expander<'a>>,
    pub(super) props: &'a data::Props,
    pub(super) page: u32,
    pub(super) shape: u32,
}

impl Emit<'_> {
    /// A run's text: as it is, or with its placeholders read.
    pub(super) fn text(&mut self, b: &mut Builder, reading: &mut Reading<'_>, s: &str) -> Result<(), DrawioError> {
        let Some(expander) = self.expander.as_mut() else {
            self.parts.chars(s);
            return Ok(());
        };
        for piece in expander.run(reading, &mut b.lookups, s)? {
            match piece {
                Piece::Text(t) => self.parts.chars(&t),
                Piece::Field(kind, shown) => self.field(b, reading, kind, &shown)?,
            }
        }
        Ok(())
    }

    /// A field: its row of `Field` and its `fld`. A property whose row was dropped for want of room in the section has no field to read, and its text stands.
    fn field(&mut self, b: &mut Builder, reading: &mut Reading<'_>, kind: Kind, shown: &str) -> Result<(), DrawioError> {
        let (source, kind_type, number) = match kind {
            Kind::Prop(i) => match self.props.rows.get(i).and_then(Option::as_deref) {
                Some(row) => (format!("Prop.{row}"), 0.0, false),
                None => {
                    self.parts.chars(shown);
                    return Ok(());
                }
            },
            Kind::PageName => ("PAGENAME()".to_owned(), 0.0, false),
            Kind::PageNumber => ("PAGENUMBER()".to_owned(), 2.0, true),
            Kind::PageCount => ("PAGECOUNT()".to_owned(), 2.0, true),
            Kind::FileName => ("FILENAME()".to_owned(), 0.0, false),
        };
        reading.charge(Unit::ModelItems, 1)?;
        // The text the field's value caches is held in full beside the text it shows: charged as it is (a sheet's cells are counted by an eighth of their text).
        b.tally.charge(cost::text_bytes(shown.len()))?;
        let ix = u32::try_from(self.fields.len()).unwrap_or(u32::MAX);
        let cell =
            if number { b.forms().formula(&source, shown.parse::<f64>().unwrap_or(0.0), None)? } else { b.forms().text_formula(&source, shown)? };
        let picture = Cell::text_constant(if number { "esc(0)" } else { "@" }).with_unit("STR");
        self.fields.push(Row::indexed(ix, None, vec![("Value", cell), ("Format", picture), ("Type", Cell::number(kind_type))]));
        self.parts.field(ix, shown);
        if kind == Kind::PageCount {
            b.wait_for(self.page, self.shape, What::PageCount(ix))?;
        }
        Ok(())
    }
}
