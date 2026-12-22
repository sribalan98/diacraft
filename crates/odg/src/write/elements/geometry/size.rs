//! The `Width` and `Height` of the shape, where they are lengths above 0: what an arc, and a coordinate that is its value, are worked out in.

use crate::write::elements::geometry::PageWindow;
use diacraft_doc::Sheet;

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
}

impl Size {
    pub(super) fn of(sheet: &Sheet) -> Size {
        let get = |name: &str| sheet.cell(name).and_then(|c| c.value.as_ref()?.number()).filter(|v| v.is_finite() && *v > 0.0);
        Size { w: get("Width"), h: get("Height"), by_value: false, page: None }
    }

    pub(super) fn along(&self, axis: &str) -> Option<f64> {
        if axis == "Width" { self.w } else { self.h }
    }
}
