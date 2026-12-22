//! One of the two texts.

use diacraft_engine::doc::alt_text::AltText;
use diacraft_engine::draw::alt_text::{Part, Read};

use super::TITLE_FIELD;

pub(crate) const DESCRIPTION_FIELD: &str = "pane.alttext.description";

/// One of the two texts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Which {
    Title,
    Description,
}

impl Which {
    /// The word the engine's commands and the words of the section use.
    pub(crate) const fn word(self) -> &'static str {
        match self {
            Which::Title => "title",
            Which::Description => "description",
        }
    }

    /// The `User` row that holds the text.
    pub(super) const fn row(self) -> &'static str {
        match self {
            Which::Title => diacraft_engine::doc::alt_text::TITLE_ROW,
            Which::Description => diacraft_engine::doc::alt_text::DESCRIPTION_ROW,
        }
    }

    pub(super) const fn field(self) -> &'static str {
        match self {
            Which::Title => TITLE_FIELD,
            Which::Description => DESCRIPTION_FIELD,
        }
    }

    pub(super) fn part(self, read: &Read) -> &Part {
        match self {
            Which::Title => &read.title,
            Which::Description => &read.description,
        }
    }

    pub(super) fn master_text<'a>(self, text: &'a AltText<'a>) -> &'a str {
        match self {
            Which::Title => text.title.text,
            Which::Description => text.description.text,
        }
    }
}
