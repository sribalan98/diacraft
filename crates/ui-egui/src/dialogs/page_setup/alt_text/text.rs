//! One text of the page: what the box holds, what it held when the dialog opened, and why it takes no typing.

use diacraft_engine::draw::alt_text::Part;

use crate::panes::alt_text::{BOX_CHARS, GUARD_WORDS, first_chars, long_words, normalise};

/// One text of the page: what the box holds, what it held when the dialog opened, and why it takes no typing.
#[derive(Clone, Debug, Default)]
pub(super) struct Text {
    pub(super) shown: String,
    pub(super) was: String,
    pub(super) read_only: Option<String>,
    /// A formula makes the text: the box shows it.
    pub(super) formula: bool,
}

impl Text {
    pub(super) fn of(part: &Part) -> Text {
        let shown = match &part.formula {
            Some(formula) => formula.clone(),
            None => part.text.clone(),
        };
        let long = shown.chars().count() > BOX_CHARS || part.length > BOX_CHARS && part.formula.is_none();
        let read_only = if part.protected {
            Some(GUARD_WORDS.to_owned())
        } else if long {
            Some(long_words(part.length.max(shown.chars().count())))
        } else {
            None
        };
        let shown = first_chars(&shown, BOX_CHARS);
        Text { was: shown.clone(), shown, read_only, formula: part.formula.is_some() }
    }

    /// The text to send, when the person changed it.
    pub(super) fn changed(&self, one_line: bool) -> Option<String> {
        (self.read_only.is_none() && self.shown != self.was).then(|| normalise(&self.shown, one_line))
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/dialogs/page_setup/alt_text/text/tests.rs"]
mod tests;
