//! Finds the size of labels.

use super::super::cells::PER_INCH;
use super::{Letters, Paragraph, USUAL_LINE};
use diacraft_fonts::FontDb;
use diacraft_text::{BlockFormat, CharFormat, ParaFormat, Run, lay_out};
use std::sync::Arc;

/// Most characters of all the labels that are laid out to find their size, with one for the end of each line. The labels past them are taken for text of a usual width, so that a graph of thousands of long labels opens
/// without setting every letter of them.
const MOST_MEASURED: usize = 1_000_000;

/// How wide a letter and how high a line are taken to be, in sizes of the font, for a label that is not laid out.
const USUAL_LETTER: f64 = 0.6;

/// Finds the size of labels.
pub(crate) struct Ruler {
    pub(super) fonts: Arc<FontDb>,
    pub(super) left: usize,
}

impl Ruler {
    /// A ruler with the faces the evaluator measures text in, or the bundled ones when none is set.
    pub(crate) fn new() -> Ruler {
        Ruler { fonts: crate::measure::measure_fonts().unwrap_or_else(|| Arc::new(FontDb::bundled())), left: MOST_MEASURED }
    }

    /// The width of the widest line of `label` and the height of its lines, in inches.
    #[expect(clippy::cast_precision_loss, reason = "a label's characters and lines are held to MAX_LABEL_CHARS or MAX_TEXT_CHARS, exact in f64")]
    pub(crate) fn size(&mut self, label: &[Paragraph<'_>], letters: &Letters) -> (f64, f64) {
        let size = letters.size / PER_INCH;
        let lengths = label.iter().map(|paragraph| paragraph.text.chars().count());
        let characters = lengths.clone().fold(label.len(), usize::saturating_add);
        let Some(left) = self.left.checked_sub(characters) else {
            return (lengths.max().unwrap_or(0) as f64 * size * USUAL_LETTER, label.len() as f64 * size * USUAL_LINE);
        };
        self.left = left;
        let usual = CharFormat::default();
        let font = letters.family.clone().unwrap_or(usual.font);
        let format = CharFormat { font, size, style: letters.style, ..CharFormat::default() };
        let text = label.iter().map(|paragraph| paragraph.text).collect::<Vec<_>>().join("\n");
        let laid = lay_out(&[Run::new(text, Arc::new(format), Arc::new(ParaFormat::default()))], &BlockFormat::default(), None, &self.fonts);
        (laid.size.width, laid.size.height)
    }
}
