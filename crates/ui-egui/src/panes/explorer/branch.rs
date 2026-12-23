//! A branch of the tree.

/// A branch of the tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Branch {
    ForegroundPages,
    BackgroundPages,
    Masters,
    Styles,
    FillPatterns,
    LinePatterns,
    LineEnds,
}

impl Branch {
    /// The branches in the order R20 lists them: foreground pages, background pages, styles, masters, fill patterns, line patterns and line ends.
    pub const ALL: [Branch; 7] = [
        Branch::ForegroundPages,
        Branch::BackgroundPages,
        Branch::Styles,
        Branch::Masters,
        Branch::FillPatterns,
        Branch::LinePatterns,
        Branch::LineEnds,
    ];

    /// The word the window command and `ui.elements` call it.
    pub const fn word(self) -> &'static str {
        match self {
            Branch::ForegroundPages => "foreground_pages",
            Branch::BackgroundPages => "background_pages",
            Branch::Masters => "masters",
            Branch::Styles => "styles",
            Branch::FillPatterns => "fill_patterns",
            Branch::LinePatterns => "line_patterns",
            Branch::LineEnds => "line_ends",
        }
    }

    pub const fn title(self) -> &'static str {
        match self {
            Branch::ForegroundPages => "Foreground Pages",
            Branch::BackgroundPages => "Background Pages",
            Branch::Masters => "Masters",
            Branch::Styles => "Styles",
            Branch::FillPatterns => "Fill Patterns",
            Branch::LinePatterns => "Line Patterns",
            Branch::LineEnds => "Line Ends",
        }
    }

    pub fn from_name(name: &str) -> Option<Branch> {
        let name = name.trim();
        Branch::ALL.into_iter().find(|b| b.word().eq_ignore_ascii_case(name) || b.title().eq_ignore_ascii_case(name))
    }

    /// Whether the branch is unfolded before the person has chosen: the pages are, the rest is not.
    pub(super) const fn unfolded_at_first(self) -> bool {
        matches!(self, Branch::ForegroundPages | Branch::BackgroundPages)
    }

    /// The branch a master with these pattern flags is listed under.
    pub(super) fn of_master(flags: Option<u32>) -> Branch {
        match flags {
            Some(1 | 65) => Branch::LinePatterns,
            Some(2 | 1026) => Branch::LineEnds,
            Some(4100 | 20484) => Branch::FillPatterns,
            _ => Branch::Masters,
        }
    }
}

impl Branch {
    /// Where the branch is in [`Branch::ALL`].
    pub(super) fn at(self) -> usize {
        Branch::ALL.iter().position(|b| *b == self).unwrap_or(0)
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/panes/explorer/branch/tests.rs"]
mod tests;
