//! One row of the `page` entry of DiaCraft's document file: a connection the file's markup does not say, or not as the drawing has it.

use std::sync::Arc;

use diacraft_container::xml::El;
use diacraft_doc::{Connect, RawAttrs};
use diacraft_sheetxml::passthrough::canonical_u32;

use super::OnPage;

/// The most a place may be off the one a row was written at, in millionths of an inch, and be it ([`FRAME_TOLERANCE`](crate::ext::tier3::FRAME_TOLERANCE)).
const NEAR: u64 = 800;

/// A connection kept in DiaCraft's data.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct KeptRow {
    pub row: Connect,
    /// The markup says the glue, and this row how the drawing spells it.
    pub by_element: bool,
    /// Whether the page lacked the shape the row is from and the one it is to when the row was written.
    pub missing: [bool; 2],
    /// Where the row held its shape then ([`OnPage::place`]).
    pub at: Option<(i64, i64)>,
}

impl KeptRow {
    /// The spelling of a row whose glue the markup says.
    pub(super) fn spelled(row: &Connect) -> KeptRow {
        KeptRow { row: bare(row), by_element: true, missing: [false; 2], at: None }
    }

    /// A row the markup says nothing of.
    pub(super) fn alone(row: &Connect, on_page: &OnPage<'_>) -> KeptRow {
        let missing = [row.from_sheet, row.to_sheet].map(|id| on_page.role(id).is_none());
        KeptRow { row: bare(row), by_element: false, missing, at: on_page.place(row) }
    }

    /// Whether the row ties two shapes of the page.
    pub(crate) fn ties(&self) -> bool {
        !self.by_element && self.missing == [false; 2]
    }

    /// Whether the page holds the shapes that it held when the row was written, and the shape the row is from stands where it stood: another program that moved the shape, or took one of the two away,
    /// ended what the row says.
    pub(crate) fn holds_on(&self, on_page: &OnPage<'_>) -> bool {
        let missing = [self.row.from_sheet, self.row.to_sheet].map(|id| on_page.role(id).is_none());
        missing == self.missing && near(self.at, on_page.place(&self.row))
    }

    /// Whether two rows are the same but for the rounding of a place.
    pub(crate) fn same(&self, other: &KeptRow) -> bool {
        super::same_row(&self.row, &other.row) && self.by_element == other.by_element && self.missing == other.missing && near(self.at, other.at)
    }

    /// The attributes of its element.
    pub(crate) fn attrs(&self) -> Vec<(String, String)> {
        let row = &self.row;
        let mut out = vec![("from".to_owned(), row.from_sheet.to_string()), ("to".to_owned(), row.to_sheet.to_string())];
        let cells = [("from-cell", &row.from_cell), ("to-cell", &row.to_cell)];
        out.extend(cells.into_iter().filter_map(|(name, cell)| Some((name.to_owned(), cell.as_deref()?.to_owned()))));
        let parts = [("from-part", row.from_part), ("to-part", row.to_part)];
        out.extend(parts.into_iter().filter_map(|(name, part)| Some((name.to_owned(), part?.to_string()))));
        if self.by_element {
            out.push(("by".to_owned(), "element".to_owned()));
        }
        match self.missing {
            [true, true] => out.push(("missing".to_owned(), "from to".to_owned())),
            [true, false] => out.push(("missing".to_owned(), "from".to_owned())),
            [false, true] => out.push(("missing".to_owned(), "to".to_owned())),
            [false, false] => {}
        }
        if let Some((x, y)) = self.at {
            out.push(("at".to_owned(), format!("{x} {y}")));
        }
        out
    }

    /// The row an element says; `None` for one that is not as [`KeptRow::attrs`] writes it.
    pub(crate) fn read(el: &El) -> Option<KeptRow> {
        let cell = |name: &str| el.attr(name).map(Arc::from);
        let part = |name: &str| el.attr(name).map_or(Some(None), |text| canonical_u32(text).map(Some));
        let row = Connect {
            from_sheet: canonical_u32(el.attr("from")?)?,
            from_cell: cell("from-cell"),
            from_part: part("from-part")?,
            to_sheet: canonical_u32(el.attr("to")?)?,
            to_cell: cell("to-cell"),
            to_part: part("to-part")?,
            ..Connect::default()
        };
        let by_element = match el.attr("by") {
            None => false,
            Some("element") => true,
            Some(_) => return None,
        };
        let missing = match el.attr("missing") {
            None => [false; 2],
            Some("from") => [true, false],
            Some("to") => [false, true],
            Some("from to") => [true, true],
            Some(_) => return None,
        };
        let at = match el.attr("at") {
            None => None,
            Some(text) => {
                let (x, y) = text.split_once(' ')?;
                Some((x.parse().ok()?, y.parse().ok()?))
            }
        };
        Some(KeptRow { row, by_element, missing, at })
    }
}

/// A row without what no field of it reads.
fn bare(row: &Connect) -> Connect {
    Connect { raw: RawAttrs::new(), ext: Default::default(), derived: false, ..row.clone() }
}

fn near(a: Option<(i64, i64)>, b: Option<(i64, i64)>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => a.0.abs_diff(b.0) <= NEAR && a.1.abs_diff(b.1) <= NEAR,
        (None, None) => true,
        _ => false,
    }
}
