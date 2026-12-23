//! What a drawing holds of languages and of kinds of text, read once a revision.
//!
//! **What is read.** Every shape of the pages and of the masters, once ([`Held::read`]): the letters of its text by their script (East Asian, complex
//! script and right to left), the cells that make a group of controls worth showing for a received file ([`Held`]'s fields name them), and the
//! language tags its `Character` rows and its own `LangID` hold. **Budgets**: at most `KINDS_BUDGET` characters, [`MAX_SHAPES_READ`] shapes and
//! `MAX_ROWS_READ` rows are read, and at most `MAX_DOC_LANGUAGES` tags kept; a reading cut at any of them says so ([`Held::cut`],
//! [`Held::more_tags`]) and holds what it found until then.
//!
//! **A session reads it once a revision** ([`Kept`]): the commands that ask for the kinds or for the drawing's own tags answer from what was kept
//! while the drawing is as it was.

mod kept;
mod reading;

pub(crate) use kept::Kept;

use reading::Reading;
use std::collections::BTreeSet;

use diacraft_doc::Document;
use diacraft_doc::lang::{self, Tag};

/// Most shapes one reading visits, the pages' and the masters'.
const MAX_SHAPES_READ: u64 = 2_000_000;

/// What a drawing holds. A face or a number is **at its default** when its cell is empty or 0, or is the call that gives the theme's face
/// (`THEMEVAL`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Held {
    /// The drawing holds East Asian text, or a `TextDirection` or an `AsianFont` away from the default.
    pub asian: bool,
    /// It holds text of a complex script, or a `ComplexScriptFont` away from the default.
    pub complex: bool,
    /// It holds right-to-left text, or a paragraph `Flags` away from the default.
    pub rtl: bool,
    /// The language tags it holds, sorted, at most [`MAX_DOC_LANGUAGES`](reading::MAX_DOC_LANGUAGES).
    pub tags: Vec<Tag>,
    /// A budget of text, shapes or rows ended the reading before its last shape.
    pub cut: bool,
    /// The drawing holds more languages than [`MAX_DOC_LANGUAGES`](reading::MAX_DOC_LANGUAGES), and the list has the first it met.
    pub more_tags: bool,
}

impl Held {
    /// Reads `doc`: the shapes of its pages and masters, once.
    pub(crate) fn read(doc: &Document) -> Held {
        let mut reading = Reading { found: Held::default(), tags: BTreeSet::new(), document: lang::reading_language(doc), chars: 0, rows_read: 0 };
        for text in [doc.sheet.cell("DocLangID"), doc.styles.iter().find(|style| style.id == 0).and_then(|style| style.sheet.cell("LangID"))]
            .into_iter()
            .flatten()
            .filter_map(|cell| cell.value.as_ref())
            .map(|value| value.text())
            .chain(doc.props.language.as_deref())
        {
            reading.tag(text);
        }
        let walked = crate::across::hold::each_shape_within(doc, true, MAX_SHAPES_READ, |shape| reading.shape(shape));
        let mut found = reading.found;
        found.cut |= walked.is_err();
        found.tags = reading.tags.into_iter().collect();
        found
    }
}
