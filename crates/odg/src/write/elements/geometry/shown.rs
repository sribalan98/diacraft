//! What a shape shows of its `Geometry` sections: a section or a row it deleted over its master's is in the sheet as a mark and draws nothing.

use std::borrow::Cow;
use std::sync::Arc;

use diacraft_doc::{Section, Sheet};
use diacraft_sort::SharedSort as _;

use crate::write::elements::geometry::NewOutline;

/// The path of a shape that shows no `Geometry` section: its frame, neither filled nor stroked.
const NO_OUTLINE: &str = "M 0 0 L 21600 0 21600 21600 0 21600 Z F S N";

/// The `Geometry` sections of a sheet in the order of their `IX`.
pub(super) fn geometry_sections(sheet: &Sheet) -> Vec<&Section> {
    let mut sections: Vec<&Section> = sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").map(|s| &**s).collect();
    sections.shared_sort_by_key(|s| s.ix);
    sections
}

/// Whether the sheet marks a `Geometry` section or row as deleted.
fn marked(sheet: &Sheet) -> bool {
    sheet.sections.iter().any(|s| s.name.as_str() == "Geometry" && (s.del || s.rows.iter().any(|r| r.del)))
}

/// The sheet without the `Geometry` sections and rows it deleted. A section whose every row is deleted draws nothing and goes too.
pub(crate) fn shown(sheet: &Sheet) -> Cow<'_, Sheet> {
    if !marked(sheet) {
        return Cow::Borrowed(sheet);
    }
    let mut out = sheet.clone();
    out.sections.retain(|s| s.name.as_str() != "Geometry" || (!s.del && (s.rows.is_empty() || s.rows.iter().any(|r| !r.del))));
    for section in out.sections.iter_mut().filter(|s| s.name.as_str() == "Geometry" && s.rows.iter().any(|r| r.del)) {
        let section = Arc::make_mut(section);
        section.rows = section.rows.iter().filter(|r| !r.del).cloned().collect();
    }
    Cow::Owned(out)
}

/// The outline `make` gives of what the shape shows. A shape that shows no section has the frame's, neither filled nor stroked.
pub(super) fn of_shown(sheet: &Sheet, make: impl FnOnce(&Sheet) -> Result<NewOutline, &'static str>) -> Result<NewOutline, &'static str> {
    if geometry_sections(&shown(sheet)).is_empty() {
        return Ok(NewOutline { path: NO_OUTLINE.to_owned(), subpaths: 1, reader_form: false, rows: 0, aligned: false });
    }
    of_the_rest(sheet, make)
}

/// The outline `make` gives of the sheet without what it deleted. Where the sheet holds a mark, no markup says it, so a read of the path gives none of the model's sections back and they are all carried.
pub(super) fn of_the_rest(sheet: &Sheet, make: impl FnOnce(&Sheet) -> Result<NewOutline, &'static str>) -> Result<NewOutline, &'static str> {
    let shown = shown(sheet);
    let made = make(&shown)?;
    if !marked(sheet) {
        return Ok(made);
    }
    Ok(NewOutline { reader_form: false, aligned: false, subpaths: made.subpaths.max(geometry_sections(&shown).len()), ..made })
}
