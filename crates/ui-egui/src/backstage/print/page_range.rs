//! What to print: the Print view's Print What.

/// What to print: the Print view's Print What.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PageRange {
    /// Print All Pages: every page that prints, in file order.
    All,
    /// Print Current Page: the page on view.
    Current,
    /// Current View: the part of the page on view that the drawing area shows.
    View,
    /// Print Selection: the shapes selected on the page on view.
    Selection,
    /// Custom Print: the pages from [`PrintChoices::from`](crate::backstage::print::PrintChoices::from) to
    /// [`PrintChoices::to`](crate::backstage::print::PrintChoices::to).
    Custom,
}

impl PageRange {
    pub const ALL: [PageRange; 5] = [PageRange::All, PageRange::Current, PageRange::View, PageRange::Selection, PageRange::Custom];

    /// The word `print.set` takes and gives, and the last part of the choice's element name.
    pub const fn word(self) -> &'static str {
        match self {
            PageRange::All => "all",
            PageRange::Current => "current",
            PageRange::View => "view",
            PageRange::Selection => "selection",
            PageRange::Custom => "custom",
        }
    }

    /// What the Print view calls it.
    pub const fn label(self) -> &'static str {
        match self {
            PageRange::All => "Print All Pages",
            PageRange::Current => "Print Current Page",
            PageRange::View => "Current View",
            PageRange::Selection => "Print Selection",
            PageRange::Custom => "Custom Print",
        }
    }

    /// What the choice prints, for its tip.
    pub const fn says(self) -> &'static str {
        match self {
            PageRange::All => "Print every page, in the order of the page tabs",
            PageRange::Current => "Print the page on view",
            PageRange::View => "Print the part of the page on view that the drawing area shows",
            PageRange::Selection => "Print only the shapes selected on the page on view",
            PageRange::Custom => "Print the pages from Pages to to, counted from 1",
        }
    }

    pub(super) fn from_word(word: &str) -> Option<PageRange> {
        PageRange::ALL.into_iter().find(|r| r.word().eq_ignore_ascii_case(word))
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/backstage/print/page_range/tests.rs"]
mod tests;
