//! The text of one shape as the spelling check reads it: paragraphs, their spans of language, and the way back to the characters of the shape.
//!
//! A shape's text is what it shows, its own and when it holds none its master's. It is split at line ends. **A field splits the word it stands in**:
//! the check's text holds [`FIELD_SEPARATOR`](diacraft_proof::FIELD_SEPARATOR) where a field is, and [`Paragraph::editable`] leaves it out again, so that a finding is counted in the characters that
//! `shape.set_text` counts. Each run's language is [`diacraft_doc::lang::effective`] of the `LangID` its `Character` row resolves to.

mod builder;
mod paragraph;

pub(crate) use paragraph::Paragraph;

use builder::Builder;
use std::collections::HashMap;

use diacraft_doc::lang::{self, Effective, Tag};
use diacraft_doc::{CellAddr, Resolver, RowKey, ShapeRef, SheetRef, TextPart};
use diacraft_proof::{MAX_TEXT_CHARS_CHECKED, Span};

use super::passed::Place;
use crate::draw::shown_parts_with;

/// The text of one shape.
pub(crate) struct ShapeText {
    pub paragraphs: Vec<Paragraph>,
    /// The text was longer than [`MAX_TEXT_CHARS_CHECKED`] characters and the rest was not read.
    pub cut: bool,
    /// The bytes of the paragraphs' text.
    pub bytes: u64,
    /// Where the shape is, when the check knows it: the places Ignore passed over are of shapes.
    pub place: Option<Place>,
}

impl ShapeText {
    /// The text as the shape at `place` holds it.
    pub(crate) fn at(mut self, place: Place) -> ShapeText {
        self.place = Some(place);
        self
    }
}

/// The text of the shape at `at`, in a drawing whose language is `document`.
pub(crate) fn read(res: &Resolver<'_>, at: &ShapeRef, document: &Tag) -> ShapeText {
    let parts = shown_parts_with(res, at);
    let sheet = SheetRef::Shape(at.clone());
    let mut languages: HashMap<u32, Effective> = HashMap::new();
    let mut language_of = |row: u32| {
        languages
            .entry(row)
            .or_insert_with(|| {
                let cell = CellAddr::in_row("Character", None, RowKey::Ix(row), "LangID");
                lang::effective(lang::saved_value(res, &sheet, &cell), document)
            })
            .clone()
    };
    let mut builder = Builder::default();
    let mut row = 0;
    let mut cut = false;
    'parts: for part in parts.iter() {
        match part {
            TextPart::Cp(next) => row = *next,
            TextPart::Chars(chars) => {
                let language = language_of(row);
                for c in chars.chars() {
                    if builder.editable >= MAX_TEXT_CHARS_CHECKED {
                        cut = true;
                        break 'parts;
                    }
                    builder.character(c, &language);
                }
            }
            TextPart::Fld { .. } => builder.field(&language_of(row)),
            _ => {}
        }
    }
    builder.close();
    ShapeText { paragraphs: builder.paragraphs, cut, bytes: builder.bytes, place: None }
}

/// The text of a program's own `text` in the languages of `spans` (ranges of its characters, ascending and apart): what no span covers is in no language.
pub(crate) fn from_spans(text: &str, spans: &[Span]) -> ShapeText {
    let mut builder = Builder::default();
    let mut next = 0;
    let none = Effective::None;
    let mut cut = false;
    for (at, c) in text.chars().enumerate() {
        if at >= MAX_TEXT_CHARS_CHECKED {
            cut = true;
            break;
        }
        while spans.get(next).is_some_and(|span| span.range.end <= at) {
            next += 1;
        }
        let language = spans.get(next).filter(|span| span.range.start <= at).map_or(&none, |span| &span.language);
        builder.character(c, language);
    }
    builder.close();
    ShapeText { paragraphs: builder.paragraphs, cut, bytes: builder.bytes, place: None }
}
