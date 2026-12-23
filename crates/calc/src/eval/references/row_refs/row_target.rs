//! Whose rows a renumbering is about: shape `sheet`, and whether a reference with no qualifier is its (the formula is on its own sheet).

/// Whose rows a renumbering is about: shape `sheet`, and whether a reference with no qualifier is its (the formula is on its own sheet).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RowTarget {
    /// The shape's `ID`, which `Sheet.<id>!` names.
    pub sheet: u32,
    /// Whether a reference with no qualifier names this shape too: true for a formula of the shape's own sheet.
    pub unqualified: bool,
}

impl RowTarget {
    /// The rows of shape `sheet` in a formula of its own sheet: the references with no qualifier and those that name it.
    pub fn own(sheet: u32) -> RowTarget {
        RowTarget { sheet, unqualified: true }
    }

    /// The rows of shape `sheet` in a formula of another sheet: only the references that name it.
    pub fn of_sheet(sheet: u32) -> RowTarget {
        RowTarget { sheet, unqualified: false }
    }
}
