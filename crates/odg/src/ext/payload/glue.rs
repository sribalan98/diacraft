//! One end glued to a connector or a line: the markup cannot say such glue, so the end is written free and its `Connect` row is carried in DiaCraft's data.

use super::names::{self};
use diacraft_sheetxml::passthrough::canonical_u32;
use std::sync::Arc;

/// A carried place is below this many millionths of an inch, so that the float a reader compares it as holds it exactly.
const MOST_AT: u64 = 1_000_000_000_000_000;

/// One end glued to a connector or a line: the markup cannot say such glue, so the end is written free and its `Connect` row is carried in DiaCraft's data. The row is
/// the form the engine makes for an end glued to a connection point (`from_cell` `BeginX` or `EndX`, `to_cell` `Connections.X<n>`), with the parts its two cells have.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Glue {
    /// The end: the begin, or the end.
    pub begin: bool,
    /// The `ID` of the shape the end is glued to.
    pub to_sheet: u32,
    /// The part of the glued shape's cell, and of the end's own.
    pub to_part: Option<u32>,
    pub from_part: Option<u32>,
    /// The glued shape's cell the end is glued to (`Connections.X2`).
    pub to_cell: String,
    /// Where the end was written, on the page in millionths of an inch (y up): the markup cannot say the glue, so the glue holds only while the markup still puts the end there.
    pub at: (i64, i64),
}

impl Glue {
    /// The `Connect` row of the end of the shape `from` that this says.
    pub(crate) fn connect(&self, from: u32) -> diacraft_doc::Connect {
        diacraft_doc::Connect {
            from_sheet: from,
            from_cell: Some(Arc::from(if self.begin { "BeginX" } else { "EndX" })),
            from_part: self.from_part,
            to_sheet: self.to_sheet,
            to_cell: Some(Arc::from(self.to_cell.as_str())),
            to_part: self.to_part,
            raw: diacraft_doc::RawAttrs::new(),
            ext: Default::default(),
            derived: false,
        }
    }

    pub(crate) fn token(&self) -> String {
        let part = |p: Option<u32>| p.map_or_else(|| "_".to_owned(), |p| p.to_string());
        let (x, y) = self.at;
        format!(
            "{}{}:{}:{}:{}:{x}:{y}",
            if self.begin { 'b' } else { 'e' },
            self.to_sheet,
            part(self.to_part),
            part(self.from_part),
            names::escape(&self.to_cell)
        )
    }

    pub(crate) fn parse(token: &str) -> Option<Glue> {
        let (begin, rest) = match token.split_at_checked(1)? {
            ("b", rest) => (true, rest),
            ("e", rest) => (false, rest),
            _ => return None,
        };
        let mut parts = rest.split(':');
        let (to_sheet, to_part, from_part, to_cell) = (parts.next()?, parts.next()?, parts.next()?, parts.next()?);
        let place = |p: &str| p.parse::<i64>().ok().filter(|v| v.unsigned_abs() < MOST_AT);
        let at = (place(parts.next()?)?, place(parts.next()?)?);
        if parts.next().is_some() {
            return None;
        }
        let part = |p: &str| if p == "_" { Some(None) } else { canonical_u32(p).map(Some) };
        Some(Glue {
            begin,
            to_sheet: canonical_u32(to_sheet)?,
            to_part: part(to_part)?,
            from_part: part(from_part)?,
            to_cell: names::unescape(to_cell).filter(|c| !c.is_empty())?,
            at,
        })
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/ext/payload/glue/tests.rs"]
mod tests;
