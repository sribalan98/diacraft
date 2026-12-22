//! Which markers a split is about.

use diacraft_doc::TextPart;
use std::collections::{HashMap, HashSet};

/// Which markers a split is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    /// `cp`, a run: a row of `Character`.
    Run,
    /// `pp`, a paragraph: a row of `Paragraph`.
    Paragraph,
}

impl Kind {
    pub(crate) fn section(self) -> &'static str {
        match self {
            Kind::Run => "Character",
            Kind::Paragraph => "Paragraph",
        }
    }

    pub(crate) fn marker(self, ix: u32) -> TextPart {
        match self {
            Kind::Run => TextPart::Cp(ix),
            Kind::Paragraph => TextPart::Pp(ix),
        }
    }

    /// The row a part names, if it is a marker of this kind.
    pub(crate) fn ix(self, part: &TextPart) -> Option<u32> {
        match (self, part) {
            (Kind::Run, TextPart::Cp(ix)) | (Kind::Paragraph, TextPart::Pp(ix)) => Some(*ix),
            _ => None,
        }
    }
}

/// The rows a text names with markers of a kind, in order, once each. A set beside the list: a text of many runs is not walked once for each.
pub(crate) fn rows_named(parts: &[TextPart], kind: Kind) -> Vec<u32> {
    let mut seen: HashSet<u32> = HashSet::new();
    parts.iter().filter_map(|p| kind.ix(p)).filter(|ix| seen.insert(*ix)).collect()
}

/// The row of the last marker of a kind in the text, row 0 when there is none: the run or paragraph in force at the end of the text.
pub(crate) fn last_row(parts: &[TextPart], kind: Kind) -> u32 {
    parts.iter().rev().find_map(|p| kind.ix(p)).unwrap_or(0)
}

/// Gives the rows the markers of a kind name the numbers 0, 1, 2 and so on **in the order they first appear in the text**, which is how a file
/// numbers them, and gives each marker the number of its row: *rows* are renumbered, not markers, so markers that name one row
/// go on naming one row, and the numbers stay within the rows there are, however many markers a text holds. `named` is `rows_named(parts, kind)`.
pub(crate) fn number_rows_in_text_order(parts: &mut [TextPart], kind: Kind, named: &[u32]) {
    let new_of: HashMap<u32, u32> = named.iter().zip(0_u32..).map(|(row, new)| (*row, new)).collect();
    for part in parts.iter_mut() {
        if let Some(new) = kind.ix(part).and_then(|row| new_of.get(&row).copied()) {
            *part = kind.marker(new);
        }
    }
}
