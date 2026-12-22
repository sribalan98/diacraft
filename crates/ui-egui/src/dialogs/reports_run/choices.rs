//! What the step keeps from one run to the next, for the session.

use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq)]
pub struct Choices {
    /// CSV file, and not Table on the page.
    pub(crate) csv: bool,
    /// `comma`, `semicolon` or `tab`.
    pub(crate) separator: &'static str,
    /// All pages, and not This page.
    pub(crate) all_pages: bool,
    /// The folder the last report was written to.
    pub(crate) folder: Option<PathBuf>,
}

impl Default for Choices {
    fn default() -> Choices {
        Choices { csv: false, separator: "comma", all_pages: false, folder: None }
    }
}
