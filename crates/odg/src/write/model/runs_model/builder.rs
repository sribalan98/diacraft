//! The paragraphs being built from a text's parts.

use crate::write::model::runs_model::ModelPara;
use crate::write::model::runs_model::ModelText;
use crate::write::model::runs_model::Piece;
use crate::write::model::runs_model::PieceKind;
use crate::write::model::runs_model::Stretch;
use crate::write::paragraphs::runs::{MOST_PARAGRAPHS, WORDS_PARAGRAPHS};

/// The paragraphs being built from a text's parts.
pub(super) struct Builder<'t> {
    pub(super) out: ModelText<'t>,
    pub(super) current: ModelPara<'t>,
    pub(super) closed: Vec<Stretch>,
    /// The rows in force: a `pp` holds until the next, and so does a `cp`, across paragraphs; the first paragraph and run are on row 0.
    pub(super) pp: u32,
    pub(super) cp: u32,
    /// Where the run in force began in the paragraph being built, in characters.
    pub(super) run_start: usize,
    /// The last character was a carriage return, which a line feed that comes next is the end of.
    pub(super) after_cr: bool,
    pub(super) steps: u64,
}

impl<'t> Builder<'t> {
    /// Ends the paragraph being built: its last run is closed at its end.
    pub(super) fn finish(&mut self) -> Result<(), &'static str> {
        if self.out.paras.len() >= MOST_PARAGRAPHS {
            return Err(WORDS_PARAGRAPHS);
        }
        if self.current.count > self.run_start {
            self.closed.push(Stretch { start: self.run_start, end: self.current.count, row: self.cp });
        }
        self.steps = self.steps.saturating_add(self.closed.len() as u64 + 1);
        let mut para = std::mem::take(&mut self.current);
        para.pp = self.pp;
        for stretch in self.closed.drain(..) {
            match para.stretches.last_mut() {
                Some(last) if last.row == stretch.row && last.end == stretch.start => last.end = stretch.end,
                _ => para.stretches.push(stretch),
            }
        }
        self.out.paras.push(para);
        self.run_start = 0;
        Ok(())
    }

    /// Characters on the row in force, **a line feed and a carriage return each ending the paragraph** (`CR LF` is one end).
    pub(super) fn chars(&mut self, chars: &str) -> Result<(), &'static str> {
        let mut rest: &str = chars;
        // A `CR LF` that two parts of the text divide is one break.
        if self.after_cr && rest.starts_with('\n') {
            rest = rest.get(1..).unwrap_or_default();
        }
        self.after_cr = false;
        loop {
            let Some(at) = rest.find(['\n', '\r']) else {
                push_text(&mut self.current, rest, self.cp);
                return Ok(());
            };
            push_text(&mut self.current, rest.get(..at).unwrap_or_default(), self.cp);
            let carriage = rest.as_bytes().get(at) == Some(&b'\r');
            rest = rest.get(at + 1..).unwrap_or_default();
            if carriage {
                self.out.carriage_returns = true;
                if rest.starts_with('\n') {
                    rest = rest.get(1..).unwrap_or_default();
                } else if rest.is_empty() {
                    self.after_cr = true;
                }
            }
            self.finish()?;
        }
    }
}

/// Puts `piece` (no line break in it) on the end of `para`, as part of the piece the reader holds for the row `row`: one piece for a run of text on one row.
fn push_text(para: &mut ModelPara<'_>, piece: &str, row: u32) {
    if piece.is_empty() {
        return;
    }
    let start = para.chars.len();
    para.chars.push_str(piece);
    para.count = para.count.saturating_add(piece.chars().count());
    match para.pieces.last_mut() {
        Some(last) if last.kind == PieceKind::Text && last.row == row && last.bytes.1 == start => last.bytes.1 = para.chars.len(),
        _ => para.pieces.push(Piece { kind: PieceKind::Text, bytes: (start, para.chars.len()), row }),
    }
}
