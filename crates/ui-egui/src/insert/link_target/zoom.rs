//! One item of the Zoom list.

/// One item of the Zoom list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Zoom {
    /// The follow keeps the view's zoom.
    Default,
    /// The follow shows the page at this percentage.
    Percent(u16),
    /// A choice whose `ExtraInfo` has not been read: listed greyed.
    NotRead(&'static str),
}

impl Zoom {
    pub(super) fn label(self) -> String {
        match self {
            Zoom::Default => "Default Zoom".to_owned(),
            Zoom::Percent(n) => format!("{n}%"),
            Zoom::NotRead(words) => words.to_owned(),
        }
    }

    pub(super) fn available(self) -> bool {
        !matches!(self, Zoom::NotRead(_))
    }
}
