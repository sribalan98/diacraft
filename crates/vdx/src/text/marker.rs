//! The kinds of marker, by the section each names a row of.

use diacraft_doc::TextPart;

use crate::sheet::SheetRows;

/// The kinds of marker, by the section each names a row of.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Marker {
    Character,
    Paragraph,
    Tabs,
}

impl Marker {
    pub(super) fn of(local: &str) -> Option<Marker> {
        match local {
            "cp" => Some(Marker::Character),
            "pp" => Some(Marker::Paragraph),
            "tp" => Some(Marker::Tabs),
            _ => None,
        }
    }

    pub(super) fn part(self, ix: u32) -> TextPart {
        match self {
            Marker::Character => TextPart::Cp(ix),
            Marker::Paragraph => TextPart::Pp(ix),
            Marker::Tabs => TextPart::Tp(ix),
        }
    }

    pub(super) fn rows(self, of: &SheetRows) -> &[u32] {
        match self {
            Marker::Character => &of.character,
            Marker::Paragraph => &of.paragraph,
            Marker::Tabs => &of.tabs,
        }
    }
}
