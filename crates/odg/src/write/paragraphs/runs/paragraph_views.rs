//! The paragraphs of a text as views of the model: their rows, characters and runs.

use super::TextPart;
use diacraft_doc::Text;

use super::super::text::MOST_EDITED_TEXT;
use crate::lang::Letters;

use super::{MOST_PARAGRAPHS, Rows, Run, View, WORDS_FIELD, WORDS_PARAGRAPHS, key_of};
use crate::write::splice;

/// The paragraph being built, the marker in force, and the rows in force.
struct State<'a, 'c, 'p> {
    rows_c: &'a mut Rows<'c>,
    rows_p: &'a mut Rows<'p>,
    steps: &'a mut u64,
    out: Vec<View>,
    pp: u32,
    current: View,
    at: usize,
    run_start: usize,
    run_row: u32,
    letters: Letters,
    closed: Vec<(usize, usize, u32, Letters)>,
}

impl<'a, 'c, 'p> State<'a, 'c, 'p> {
    /// The row in force before the first marker is row 0.
    fn new(characters: &'a mut Rows<'c>, paragraphs: &'a mut Rows<'p>, steps: &'a mut u64) -> State<'a, 'c, 'p> {
        // The paragraph being built: its characters, its runs so far and where the run in force began.
        // The letters of the run in force, by script type: a run's language is written into the triplet of the type most of them belong to. A field's shown text is no part of
        // them, as the reader counts the text a run holds itself.
        State {
            rows_c: characters,
            rows_p: paragraphs,
            steps,
            out: Vec::new(),
            pp: 0,
            current: View::default(),
            at: 0,
            run_start: 0,
            run_row: 0,
            letters: Letters::default(),
            closed: Vec::new(),
        }
    }

    /// `close` ends the run in force at `at` and the paragraph with it when `last`.
    fn close(&mut self, last: bool) -> Result<(), &'static str> {
        if self.at > self.run_start {
            self.closed.push((self.run_start, self.at, self.run_row, self.letters));
        }
        if !last {
            return Ok(());
        }
        if self.out.len() >= MOST_PARAGRAPHS {
            return Err(WORDS_PARAGRAPHS);
        }
        *self.steps = self.steps.saturating_add(self.closed.len() as u64 + 1);
        let mut view = std::mem::take(&mut self.current);
        view.pp = self.rows_p.props(self.pp)?;
        if view.chars.is_empty() {
            view.empty = self.rows_c.props(self.run_row)?;
        }
        let mut runs: Vec<Run> = Vec::new();
        for (start, end, row, letters) in self.closed.drain(..) {
            let props = self.rows_c.props_in(row, letters.slot())?;
            match runs.last_mut() {
                Some(last) if key_of(&last.props) == key_of(&props) && last.end == start => last.end = end,
                _ => runs.push(Run { start, end, props }),
            }
        }
        if runs.iter().any(|r| r.props.is_some()) {
            view.runs = runs;
        }
        self.out.try_reserve(1).map_err(|_| "there is not the memory for the paragraphs of a retext")?;
        self.out.push(view);
        self.at = 0;
        self.run_start = 0;
        self.letters = Letters::default();
        Ok(())
    }

    /// One part of the text: its field, characters, break markers and paragraph markers.
    fn part(&mut self, part: &TextPart) -> Result<(), &'static str> {
        // A field that lies wholly in one paragraph is listed with it: where its characters are.
        if let TextPart::Fld { text: shown, .. } = part
            && !shown.is_empty()
            && !shown.contains('\n')
        {
            self.current.fields.try_reserve(1).map_err(|_| "there is not the memory for the paragraphs of a retext")?;
            let len = shown.chars().count();
            let from = self.current.chars.len();
            self.current.fields.push(super::super::zero::FieldAt { at: self.at, len, bytes: (from, from.saturating_add(shown.len())) });
        }
        match part {
            TextPart::Chars(chars) | TextPart::Fld { text: chars, .. } => {
                let own_letters = matches!(part, TextPart::Chars(_));
                for (i, piece) in chars.split('\n').enumerate() {
                    if i > 0 {
                        self.close(true)?;
                    }
                    self.current.chars.push_str(piece);
                    self.at += piece.chars().count();
                    if own_letters {
                        self.letters.add(piece);
                    }
                }
            }
            TextPart::Cp(ix) => {
                self.close(false)?;
                self.run_start = self.at;
                self.run_row = *ix;
                self.letters = Letters::default();
            }
            TextPart::Pp(ix) => self.pp = *ix,
            _ => {}
        }
        Ok(())
    }
}

/// The size is told before any of it is copied.
fn text_size(text: &Text) -> Result<(), &'static str> {
    let bytes: usize = text
        .parts
        .iter()
        .map(|p| if let TextPart::Chars(c) | TextPart::Fld { text: c, .. } = p { c.len() } else { 0 })
        .fold(0usize, usize::saturating_add);
    if bytes > MOST_EDITED_TEXT {
        return Err("a text of more than 16 MiB (a retext of it is not written)");
    }
    Ok(())
}

/// The parts of a text the writer writes: their characters are writable and a part of another format is refused in words.
fn writable_parts(text: &Text, steps: &mut u64) -> Result<(), &'static str> {
    for part in &text.parts {
        *steps = steps.saturating_add(1);
        match part {
            // A field's shown text is among the paragraph's characters, and its element stays where the file has it, as any field's.
            TextPart::Chars(c) | TextPart::Fld { text: c, .. } => {
                splice::writable_text(c)?;
            }
            // A node the reader kept whole (a bookmark) is zero-width and no part of the paragraph's characters.
            TextPart::Cp(_) | TextPart::Pp(_) | TextPart::OdfRaw(_) => {}
            _ => return Err(WORDS_FIELD),
        }
    }
    Ok(())
}

/// The paragraphs of `text` as views, `steps` counting what is walked.
pub(super) fn views(text: &Text, characters: &mut Rows<'_>, paragraphs: &mut Rows<'_>, steps: &mut u64) -> Result<Vec<View>, &'static str> {
    text_size(text)?;
    writable_parts(text, steps)?;
    let mut state = State::new(characters, paragraphs, steps);
    for part in &text.parts {
        state.part(part)?;
    }
    state.close(true)?;
    Ok(state.out)
}
