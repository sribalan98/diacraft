//! A section of the Fill & Line tab, top to bottom.

/// A section of the Fill & Line tab, top to bottom.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FillLineSection {
    Fill,
    Line,
}

impl FillLineSection {
    pub(crate) const ALL: [FillLineSection; 2] = [FillLineSection::Fill, FillLineSection::Line];

    /// The name the heading shows and `format.options` takes.
    pub(crate) const fn name(self) -> &'static str {
        match self {
            FillLineSection::Fill => "Fill",
            FillLineSection::Line => "Line",
        }
    }

    /// The section named `name`, in any case.
    pub(crate) fn from_name(name: &str) -> Option<FillLineSection> {
        FillLineSection::ALL.into_iter().find(|s| s.name().eq_ignore_ascii_case(name.trim()))
    }

    /// Its place from the top.
    pub(super) const fn place(self) -> usize {
        self as usize
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/panes/section_folds/fill_line_section/tests.rs"]
mod tests;
