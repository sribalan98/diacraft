//! Lays out the text of shapes of one drawing as the renderer does, for a command that fits words to their blocks (see [`with_text_measurer`](crate::with_text_measurer)).

use diacraft_fonts::FontDb;
use diacraft_text::{Laid, Run, lay_out};

use crate::cells::read::Cx;

use super::{MAX_BLOCK_CHARS, TextFit, block_format, build_runs, text_of};

/// Lays out the text of shapes of one drawing as the renderer does, for a command that fits words to their blocks (see [`with_text_measurer`](crate::with_text_measurer)).
pub struct TextMeasurer<'x, 'a, 'c> {
    pub(super) cx: &'x Cx<'a, 'c>,
    pub(super) fonts: &'x FontDb,
}

impl TextMeasurer<'_, '_, '_> {
    /// How the text of the shape at `at` lies in its block, with the `Size` (paper inches) of each `Character` row in `sizes` taken from there. `scale` takes a drawing unit to a
    /// paper inch. `None` for a shape that shows no text.
    pub fn fit(&self, at: &diacraft_doc::ShapeRef, sizes: &[(u32, f64)], scale: f64) -> Option<TextFit> {
        let cx = self.cx;
        let text = text_of(cx, at)?;
        let sheet = crate::cells::read::sheet_of(at);
        let (runs, chars, cut) = build_runs(cx, &sheet, &text, None, sizes, MAX_BLOCK_CHARS, None);
        if chars == 0 {
            return None;
        }
        let (width, height) = (cx.num(&sheet, "TxtWidth") * scale, cx.num(&sheet, "TxtHeight") * scale);
        let block = block_format(cx, &sheet, height.is_finite().then_some(height));
        let laid = lay_out(&runs, &block, width.is_finite().then_some(width), self.fonts);
        Some(TextFit { overflow: laid.overflow || cut, broken_word: breaks_a_word(&runs, &laid) })
    }
}

/// Whether a letter or a digit is part of a word that spaces set apart: an ideograph and a Hangul syllable may end a line wherever it stands.
fn in_a_word(c: char) -> bool {
    c.is_alphanumeric() && !matches!(c, '\u{2e80}'..='\u{9fff}' | '\u{ac00}'..='\u{d7af}' | '\u{f900}'..='\u{faff}' | '\u{20000}'..)
}

/// Whether a line of a paragraph ends between two characters of one word. A line holds the spaces at its end, so a break at a space is not one.
fn breaks_a_word(runs: &[Run], laid: &Laid) -> bool {
    let chars: Vec<char> = runs.iter().flat_map(|run| run.text.chars()).collect();
    laid.lines.windows(2).any(|pair| {
        let [above, below] = pair else { return false };
        let at = below.chars.start;
        let word = |i: usize| chars.get(i).copied().is_some_and(in_a_word);
        above.paragraph == below.paragraph && above.chars.end == at && at.checked_sub(1).is_some_and(word) && word(at)
    })
}
