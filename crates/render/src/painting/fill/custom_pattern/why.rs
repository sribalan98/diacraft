//! Why a pattern is not drawn: every reason but [`Why::Budget`] paints the plain fill or line, with the note.

use crate::painting::line::custom_end::Refusal;

/// Why a pattern is not drawn: every reason but [`Why::Budget`] paints the plain fill or line, with the note.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Why {
    /// The cell names no master, or none of the document has that name.
    NotFound,
    /// The master's flags are not that kind of pattern.
    NotThatKind,
    /// The annotate mode of a line pattern, which no source describes.
    Annotated,
    /// The master is past the caps, or has nothing to draw.
    Master(Refusal),
    /// The tile has no size, or a copy would be no number a target takes.
    Unusable,
    /// The line has no length a copy could lie on.
    NoLength,
    /// More copies than a shape or a frame draws.
    TooMany,
    /// The frame's work budget has no room: nothing is drawn.
    Budget,
}

impl Why {
    /// The words of the note.
    pub(crate) fn words(self) -> &'static str {
        match self {
            Why::NotFound => "no master of that name",
            Why::NotThatKind => "the master's PatternFlags are not that kind of pattern",
            Why::Annotated => "an annotated line pattern, drawn solid",
            Why::Master(Refusal::PastCaps) => "the master is past the caps of a pattern",
            Why::Master(_) => "the master has nothing to draw",
            Why::Unusable => "the master's page has no size the drawing can use",
            Why::NoLength => "the line has no length to lay the pattern along",
            Why::TooMany => "too many copies of the tile",
            Why::Budget => "the frame's work budget",
        }
    }
}
