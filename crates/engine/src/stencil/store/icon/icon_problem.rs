//! Why an icon is not listed or answered.

/// Why an icon is not listed or answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconProblem {
    /// More text or more bytes than an icon may hold.
    TooLarge,
    /// Text that is not base64.
    NotBase64,
    /// Not looked at: the stencil's icons together are more text than a listing reads ([`MAX_ICON_SCAN`](crate::stencil::store::icon::MAX_ICON_SCAN)).
    Skipped,
    /// The master the icon is in could not be read from the stencil's file.
    MasterNotRead,
}

impl IconProblem {
    /// The words an answer gives for it: `too large` or `not base64`.
    pub fn words(self) -> &'static str {
        match self {
            IconProblem::TooLarge => "too large",
            IconProblem::NotBase64 => "not base64",
            IconProblem::Skipped => "not read, since the stencil holds more icon text than is read",
            IconProblem::MasterNotRead => "not read, since the master could not be read from the stencil's file",
        }
    }
}
