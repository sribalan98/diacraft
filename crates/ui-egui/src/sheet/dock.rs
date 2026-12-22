//! Where the sheet area sits.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dock {
    /// Below the drawing (the default).
    Below,
    /// At the right of the drawing, left of the task panes.
    Beside,
    /// The whole middle band.
    Fill,
}

impl Dock {
    /// The word the commands and the window state call it.
    pub const fn word(self) -> &'static str {
        match self {
            Dock::Below => "below",
            Dock::Beside => "beside",
            Dock::Fill => "fill",
        }
    }

    pub fn from_word(word: &str) -> Option<Dock> {
        [Dock::Below, Dock::Beside, Dock::Fill].into_iter().find(|d| d.word().eq_ignore_ascii_case(word.trim()))
    }
}
