//! The `Width` and `Height` of the shape, where they are lengths above 0: what an arc, and a coordinate that is its value, are worked out in. With them,
//! where the section being read begins, which a row that closes it may name.

use crate::write::elements::geometry::{PageWindow, coordinate, share_point};
use diacraft_doc::{Cell, Section, Sheet};

/// The `Width` and `Height` of the shape, where they are lengths above 0: what an arc, and a coordinate that is its value, are worked out in.
#[derive(Clone, Copy)]
pub(super) struct Size {
    pub(super) w: Option<f64>,
    pub(super) h: Option<f64>,
    /// **A coordinate that has no share of its own is the share its saved value is** (the figure a group draws itself, `drawn_outline`): a path that draws what the rows draw now, for
    /// an element whose rows another carrier gives back. A coordinate has its share from its own formula first, whether or not a value is saved (`coordinate`): zero, the axis, or the axis times a
    /// number (`Width*0.5`, `Width*(0.5)`). A saved value that disagrees with such a formula is not used: taking the value first would lose a cell that has no saved value.
    pub(super) by_value: bool,
    /// Where the shape stands, for a line that has no end (an `InfiniteLine` row): no such row is written without it.
    pub(super) page: Option<PageWindow>,
    /// The first row of the section being read, once [`Size::of_section`] has placed it: the numbers a formula names it by (the section's and the
    /// row's), and where it stands as shares of the frame.
    pub(super) start: Option<(u32, u32, (f64, f64))>,
}

impl Size {
    pub(super) fn of(sheet: &Sheet) -> Size {
        let get = |name: &str| sheet.cell(name).and_then(|c| c.value.as_ref()?.number()).filter(|v| v.is_finite() && *v > 0.0);
        Size { w: get("Width"), h: get("Height"), by_value: false, page: None, start: None }
    }

    /// This size for the rows of `section`, with the place of its first row where that row moves there.
    pub(super) fn of_section(self, section: &Section) -> Size {
        let start = section.rows.first().and_then(|first| {
            let at = match first.row_type.as_deref()? {
                "RelMoveTo" => share_point(first)?,
                "MoveTo" => (coordinate(first.cells.get("X"), "Width", &self).ok()?.0, coordinate(first.cells.get("Y"), "Height", &self).ok()?.0),
                _ => return None,
            };
            Some((section.ix?.checked_add(1)?, first.ix?, at))
        });
        Size { start, ..self }
    }

    /// The share along `axis` of a cell that names the `X` or the `Y` of the section's first row: the start point's own, so that the row ends where
    /// the section began, whatever its saved value rounds to.
    pub(super) fn start_share(&self, cell: Option<&Cell>, axis: &str) -> Option<f64> {
        let (section, row, at) = self.start?;
        let (name, share) = if axis == "Width" { ("X", at.0) } else { ("Y", at.1) };
        let formula = cell?.formula.text()?.trim().trim_start_matches('=').trim();
        formula.eq_ignore_ascii_case(&format!("Geometry{section}.{name}{row}")).then_some(share)
    }

    pub(super) fn along(&self, axis: &str) -> Option<f64> {
        if axis == "Width" { self.w } else { self.h }
    }
}
