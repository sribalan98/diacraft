//! What a call numbers again, in one section of one sheet.

use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use diacraft_doc::{CellAddr, RowKey, SheetRef, ix_to_row_number};
use diacraft_formula::{RefSpan, SegmentSpan};

use super::Fate;

/// What a call numbers again, in one section of one sheet.
#[derive(Clone, Debug)]
pub(in crate::draw) struct Remap {
    /// The sheet that holds the section.
    pub sheet: SheetRef,
    /// The section's name in a file (`Geometry`, `Scratch`, `Connection`).
    pub name: Arc<str>,
    /// The sections of that name that go or take another `IX`, by `IX` (`None` for the one section of any name but Geometry).
    pub sections: HashMap<Option<u32>, Fate>,
    /// The section whose rows are numbered again, and what becomes of each row by its `IX`.
    pub rows_of: Option<Option<u32>>,
    pub rows: HashMap<u32, Fate>,
    /// The named rows of that section that take another place, by the row's name: the place it takes (for `Fate::To`) or that it goes.
    pub named_rows: HashMap<Arc<str>, Fate>,
    /// The same named rows by their old place, for the `Connect` rows that name a connection point by its number.
    pub named_places: HashMap<u32, Fate>,
}

impl Remap {
    pub(in crate::draw) fn new(sheet: SheetRef, name: &str) -> Remap {
        Remap {
            sheet,
            name: Arc::from(name),
            sections: HashMap::new(),
            rows_of: None,
            rows: HashMap::new(),
            named_rows: HashMap::new(),
            named_places: HashMap::new(),
        }
    }

    /// Whether nothing is numbered again.
    pub(in crate::draw) fn is_empty(&self) -> bool {
        self.sections.is_empty() && self.rows.is_empty() && self.named_rows.is_empty() && self.named_places.is_empty()
    }

    /// How a reference to the cell `addr` of `sheet`, spelled as `span` says in `source`, is written now: `None` for a reference that is as it was.
    pub(super) fn edit(&self, sheet: &SheetRef, addr: &CellAddr, span: &RefSpan, source: &str) -> Option<(Range<usize>, String)> {
        if *sheet != self.sheet {
            return None;
        }
        let key = addr.section.as_ref()?;
        if key.name.as_str() != self.name.as_ref() {
            return None;
        }
        let geometry = self.name.as_ref() == "Geometry";
        match self.sections.get(&key.ix) {
            Some(Fate::Goes) => return Some((span.start..span.end, "REF()".to_owned())),
            Some(Fate::To(ix)) => return renumbered(source, span.segments.first()?, ix.checked_add(1)?, false),
            None => {}
        }
        if self.rows_of == Some(key.ix) {
            if let Some(RowKey::Ix(row)) = addr.row {
                return match self.rows.get(&row)? {
                    Fate::Goes => Some((span.start..span.end, "REF()".to_owned())),
                    Fate::To(ix) => {
                        // The number a reference spells for the new `IX`: a Geometry row's is the `IX`, any other's one more.
                        let number = ix_to_row_number(geometry, *ix)?;
                        renumbered(source, span.segments.get(1)?, number, true)
                    }
                };
            }
            if let Some(RowKey::Name(name)) = &addr.row
                && let Some(fate) = self.named_rows.get(name)
            {
                let segment = numbered_row_segment(span, name)?;
                return match fate {
                    Fate::Goes => Some((span.start..span.end, "REF()".to_owned())),
                    Fate::To(place) => {
                        let number = ix_to_row_number(geometry, *place)?;
                        renumbered(source, segment, number, true)
                    }
                };
            }
        }
        None
    }
}

/// The segment of a reference that spells a row's number, in `Controls`, `Connections` or `Actions`: `None` for a reference that spells the row's name instead, which stays.
fn numbered_row_segment<'a>(span: &'a RefSpan, row_name: &str) -> Option<&'a SegmentSpan> {
    if span.reference.path.len() != 2 {
        return None;
    }
    let second = span.reference.path.get(1)?;
    let segment = span.segments.get(1)?;
    if second.index.is_none() && second.name.eq_ignore_ascii_case(row_name) {
        return None;
    }
    Some(segment)
}

/// The edit that puts `number` where a segment of a path holds one: the digits in its `[index]`, the digits that end its name (`X4`, `Geometry3`), or, for a row's name with
/// none (`Scratch.A` is row 1), the number added after the name. `row` is false for a section's name, which always ends in its number.
fn renumbered(source: &str, segment: &SegmentSpan, number: u32, row: bool) -> Option<(Range<usize>, String)> {
    if let Some(digits) = &segment.index {
        return Some((digits.clone(), number.to_string()));
    }
    let name = source.get(segment.name.clone())?;
    let end = if name.len() >= 2 && name.starts_with('\'') && name.ends_with('\'') { segment.name.end.checked_sub(1)? } else { segment.name.end };
    let inner = source.get(segment.name.start..end)?;
    let digits = inner.bytes().rev().take_while(u8::is_ascii_digit).count();
    if digits == 0 && !row {
        return None;
    }
    Some((end.checked_sub(digits)?..end, number.to_string()))
}
