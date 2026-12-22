//! The places of the Open page: Browse is a button, not a place.

/// The places of the Open page: Browse is a button, not a place.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OpenPlace {
    /// The list of recent drawings, its Drawings tab.
    #[default]
    Recent,
    /// This computer: a word and the Open dialog.
    ThisPc,
}

impl OpenPlace {
    /// The place's name, as the page shows it and as `window.state` says it.
    pub const fn name(self) -> &'static str {
        match self {
            OpenPlace::Recent => "Recent",
            OpenPlace::ThisPc => "This PC",
        }
    }
}
