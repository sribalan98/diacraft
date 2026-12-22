//! One paragraph of a shape's text.

use diacraft_proof::Span;

/// One paragraph of a shape's text.
pub(crate) struct Paragraph {
    /// The characters of the paragraph, with [`FIELD_SEPARATOR`](diacraft_proof::FIELD_SEPARATOR) where a field stands.
    pub text: String,
    /// The language of each stretch of `text`, counted in its characters.
    pub spans: Vec<Span>,
    /// The character of the shape's editable text the paragraph starts at.
    pub(super) start: usize,
    /// The characters of `text` that stand for a field, ascending.
    pub(super) fields: Vec<usize>,
}

impl Paragraph {
    /// The character of the shape's editable text that character `at` of [`Paragraph::text`] is (or, for the end of a range, the one it ends before).
    pub(crate) fn editable(&self, at: usize) -> usize {
        self.start.saturating_add(at).saturating_sub(self.fields.partition_point(|&field| field < at))
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/language/proof/shape_text/paragraph/tests.rs"]
mod tests;
