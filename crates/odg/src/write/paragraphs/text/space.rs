//! What a white space element of a paragraph is, and how white space is written (item 6).
//!
//! A first space is written as itself, each further space of a row as `text:s` with `text:c` (at most the reader's bound, `MOST_SPACES`, in one
//! element: a longer run is several), a leading or trailing space too, U+0009 as `text:tab` and U+2028 as `text:line-break`. In a paragraph with no
//! element a run is written alone, so a space at its edge is `text:s`; in one with elements the characters are written in one pass (`zero::Spaces`),
//! and a space is `text:s` where a plain one would not read back.
//!
//! **What a count stands for is never built** (a security finding): a `text:s` is a count, clamped to 1 to `MOST_SPACES` as the reader clamps it, and
//! the tokens of a paragraph that stand for much more than the model's paragraph are refused before their characters are built
//! (`stands_for_too_much`).

/// What a white space element of a paragraph is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Space {
    /// `text:s` of this many spaces, clamped as the reader clamps it.
    Spaces(usize),
    Tab,
    LineBreak,
}

impl Space {
    /// How many characters it stands for.
    pub(super) fn len(self) -> usize {
        match self {
            Space::Spaces(n) => n,
            _ => 1,
        }
    }

    pub(super) fn push_to(self, out: &mut String) {
        match self {
            Space::Spaces(n) => out.extend(std::iter::repeat_n(' ', n)),
            Space::Tab => out.push('\t'),
            Space::LineBreak => out.push('\u{2028}'),
        }
    }
}
