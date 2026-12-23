//! The rows of `Property` that take another name, and what a reference to one of them is written as.

use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use diacraft_doc::{CellAddr, RowKey, SheetRef};
use diacraft_formula::RefSpan;

/// The rows of `Property` that take another name, by the sheet that holds them.
#[derive(Clone, Debug, Default)]
pub(in crate::draw) struct RowRenames {
    pub sheets: HashMap<SheetRef, Names>,
}

/// The rows of one sheet that take another name: each old name with the new one.
type Names = Vec<(Arc<str>, Arc<str>)>;

impl RowRenames {
    /// How a reference to the cell `addr` of `sheet`, spelled as `span` says in `source`, is written now: `None` for a reference that names no renamed row.
    pub(super) fn edit(&self, sheet: &SheetRef, addr: &CellAddr, span: &RefSpan, source: &str) -> Option<(Range<usize>, String)> {
        let renames = self.sheets.get(sheet)?;
        if addr.section.as_ref()?.name.as_str() != "Property" {
            return None;
        }
        let Some(RowKey::Name(name)) = &addr.row else { return None };
        let (_, new) = renames.iter().find(|(old, _)| old.eq_ignore_ascii_case(name))?;
        // A path of one part (`Value`, inside the row's own cells) names no row: the second part of `Prop.<row>` or `Prop.<row>.<cell>` does.
        if span.reference.path.len() < 2 {
            return None;
        }
        let segment = span.segments.get(1)?;
        let written = source.get(segment.name.clone())?;
        let quoted = written.len() >= 2 && written.starts_with('\'') && written.ends_with('\'');
        let range = if quoted { segment.name.start.checked_add(1)?..segment.name.end.checked_sub(1)? } else { segment.name.clone() };
        Some((range, new.to_string()))
    }
}
