//! The one action a finding offers.

/// The one action a finding offers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fix {
    /// Open the alt text of the shape or the page.
    AddAltText,
    /// Rename the page.
    RenamePage,
    /// Edit the shape's hyperlink.
    EditHyperlink,
}

impl Fix {
    /// The word the answer gives it.
    pub const fn word(self) -> &'static str {
        match self {
            Fix::AddAltText => "add_alt_text",
            Fix::RenamePage => "rename_page",
            Fix::EditHyperlink => "edit_hyperlink",
        }
    }
}
