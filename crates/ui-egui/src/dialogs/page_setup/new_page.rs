//! The kind of page a dialog for a page **not made yet** makes on OK: `window.pageSetup`'s `new`.

/// The kind of page a dialog for a page **not made yet** makes on OK: `window.pageSetup`'s `new`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NewPage {
    Background,
    Foreground,
}

impl NewPage {
    /// The word `window.pageSetup` takes and the window state tells.
    pub const fn word(self) -> &'static str {
        match self {
            NewPage::Background => "background",
            NewPage::Foreground => "foreground",
        }
    }

    /// The kind named `word`, in any case.
    pub fn from_word(word: &str) -> Option<NewPage> {
        [NewPage::Background, NewPage::Foreground].into_iter().find(|kind| kind.word().eq_ignore_ascii_case(word.trim()))
    }
}
