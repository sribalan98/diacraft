//! A shape's text as the model writer sees it: the paragraphs of a [`Text`] with the
//! rows its markers name, every one of them written, none refused for what a row holds.
//!
//! The splice writer refuses a text it cannot rewrite in place; the model writer has no file bytes to keep, so here a carriage return is a paragraph
//! break and the exact text is carried ([`ModelText::carriage_returns`]); a cell the file cannot say (a formula, a font number with no name) is left
//! out of the style and said ([`ModelRows::props`]), and the text is carried too; a field, or a mark the `.odg` reader kept, is an inline element of
//! the paragraph ([`Inline`]); held markup is matched to a paragraph by the stamp of its characters ([`characters_stamp`]).
//!
//! Every walk is counted in `steps` by the part it goes over, and the sizes are told before a character is copied.
mod builder;
mod slot_cursor;

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Digest, FormulaSlot, RawNode, Row, Sheet, Stamp, Text, TextPart, Value};

use diacraft_fonts::script::FontSlot;

use crate::write::paragraphs::runs::{Props, row_props, row_props_in, slot_number};
use builder::Builder;
pub(crate) use slot_cursor::SlotCursor;

/// The most characters of text the model writer holds beside the model's own (the same bound as a retext's).
pub(crate) const MOST_TEXT: usize = super::super::paragraphs::text::MOST_EDITED_TEXT;

/// The words of a refusal of a text with more characters than [`MOST_TEXT`].
pub(crate) const WORDS_TEXT_SIZE: &str = "a text of more than 16 MiB (a save writes at most that much text in one shape)";

/// An element inside a paragraph that is no run of characters.
#[derive(Clone, Debug)]
pub(crate) enum Inline<'t> {
    /// A field: it shows `len` characters from `at` (they are in the paragraph's characters, at `bytes`), and the `Field` row `ix` says what it is.
    Field { at: usize, len: usize, ix: u32, bytes: (usize, usize) },
    /// A zero-width node the `.odg` reader kept whole (a bookmark, a reference mark, a soft page break), at `at`.
    Mark { at: usize, node: &'t RawNode },
}

/// What a stretch of a paragraph's characters is, as the reader holds it, for the stamp of its characters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PieceKind {
    Text,
    Field,
    Mark,
}

/// One piece of a paragraph as the reader holds it: its bytes in the paragraph's characters, and the `Character` row it was read on.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Piece {
    pub kind: PieceKind,
    pub bytes: (usize, usize),
    pub row: u32,
}

/// A stretch of a paragraph under one `Character` row, in characters.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Stretch {
    pub start: usize,
    pub end: usize,
    pub row: u32,
}

/// A paragraph of the model path's text.
#[derive(Debug, Default)]
pub(crate) struct ModelPara<'t> {
    /// The characters, a field's shown text among them.
    pub chars: String,
    /// How many characters those are.
    pub count: usize,
    /// The `Paragraph` row in force at the paragraph's end (`pp`).
    pub pp: u32,
    /// The runs, by the `Character` row in force: a stretch for each change of row.
    pub stretches: Vec<Stretch>,
    pub inlines: Vec<Inline<'t>>,
    pub pieces: Vec<Piece>,
}

/// What the model path found in a text, besides its paragraphs.
#[derive(Debug, Default)]
pub(crate) struct ModelText<'t> {
    pub paras: Vec<ModelPara<'t>>,
    /// The text holds a carriage return (written as a paragraph break; the exact text is carried).
    pub carriage_returns: bool,
    /// The text holds a part a file has no place for: a tab stop marker, VSDX markup, markup a newer DiaCraft kept (the text is carried).
    pub unsaid_parts: bool,
    /// How many fields hold characters the field's element cannot show as the reader reads them back (white space or a line break in them): they are written as plain text.
    pub fields_as_text: usize,
}

/// The rows of one section of a sheet by `IX`, each as a [`Props`] **that leaves out what a file cannot say** and tells that it did.
pub(crate) struct ModelRows<'a> {
    rows: HashMap<u32, &'a Row>,
    paragraph: bool,
    palette: &'a dyn Fn(i64) -> Option<String>,
    fonts: &'a dyn Fn(i64) -> Option<String>,
    /// What each row comes to for each script type a run can be in (a row with no `LangID` comes to the same for all three).
    done: HashMap<(u32, u8), Made>,
    /// The cells of each row that a file can say, made once for a row however many script types it is asked for.
    kept: HashMap<u32, (Row, bool)>,
    stamps: HashMap<u32, Stamp>,
}

// ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ the languages

// ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ the rows

/// What a row comes to: its [`Props`] and whether it left a cell out, or `None` for a row the sheet does not have or one with no cell.
type Made = Option<(Arc<Props>, bool)>;

impl<'a> ModelRows<'a> {
    /// The rows of the sheet's `Character` (or, for `paragraph`, `Paragraph`) sections, the first row of each `IX` standing for it. `palette` names a colour by its index and `fonts` a
    /// face by its place in the document's table.
    pub(crate) fn of(
        sheet: &'a Sheet,
        paragraph: bool,
        palette: &'a dyn Fn(i64) -> Option<String>,
        fonts: &'a dyn Fn(i64) -> Option<String>,
        steps: &mut u64,
    ) -> ModelRows<'a> {
        let name = if paragraph { "Paragraph" } else { "Character" };
        let mut rows: HashMap<u32, &'a Row> = HashMap::new();
        for section in sheet.sections.iter().filter(|s| s.name.as_str() == name) {
            for row in section.rows.iter() {
                // A step for the row, and two for each cell: [`ModelRows::props`] tries each alone and then the row as it stays. **Charged here, before any row is made.**
                *steps = steps.saturating_add(1).saturating_add((row.cells.len() as u64).saturating_mul(2));
                if let Some(ix) = row.ix {
                    rows.entry(ix).or_insert(row);
                }
            }
        }
        ModelRows { rows, paragraph, palette, fonts, done: HashMap::new(), kept: HashMap::new(), stamps: HashMap::new() }
    }

    /// The stamp of row `ix` as [`diacraft_doc::stamp_text_row`] makes it (a row the sheet lacks stamps as one with no cell), **made once for each row**.
    pub(crate) fn stamp(&mut self, ix: u32) -> Stamp {
        if let Some(stamp) = self.stamps.get(&ix) {
            return *stamp;
        }
        let stamp = match self.rows.get(&ix) {
            Some(row) => diacraft_doc::stamp_text_row(row),
            None => diacraft_doc::stamp_text_row(&Row::default()),
        };
        self.stamps.insert(ix, stamp);
        stamp
    }

    /// The row `ix` of the section, when the sheet has it.
    pub(crate) fn row(&self, ix: u32) -> Option<&'a Row> {
        self.rows.get(&ix).copied()
    }

    /// The `IX` of every row that holds a cell, in no order: the rows a text could be using.
    pub(crate) fn ixs(&self) -> impl Iterator<Item = u32> + '_ {
        self.rows.iter().filter(|(_, row)| !row.cells.is_empty()).map(|(ix, _)| *ix)
    }

    /// Give a fitted block's text span its resolved size when its row has no explicit size. Only the display row an ODF style is made from changes.
    /// The original row and its formula remain on the model and in tier 2.
    pub(crate) fn supply_run_size(&mut self, ix: u32, resolve: impl FnOnce() -> Option<Cell>) -> Result<(), diacraft_doc::DocError> {
        if self.kept.contains_key(&ix) {
            return Ok(());
        }
        let row = self.row(ix);
        let (mut kept, mut lossy) = row.map(|r| lenient(r, false, self.palette, self.fonts)).unwrap_or_default();
        if !kept.cells.contains_key("Size")
            && let Some(cell) = resolve()
        {
            kept.put_cell(&CellName::new("Size"), cell)?;
            lossy = true;
        }
        self.kept.insert(ix, (kept, lossy));
        Ok(())
    }

    /// What row `ix` comes to for text of the Latin type (a paragraph's row, or a run's where only its faces are asked) and whether it left a cell out: `None` for a row the sheet does not
    /// have or one with no cell.
    pub(crate) fn props(&mut self, ix: u32) -> Option<(Arc<Props>, bool)> {
        self.props_in(ix, FontSlot::Latin)
    }

    /// What row `ix` comes to for a run whose letters are mostly of the script type `slot`, and whether it left a cell out: the run's language is written into the triplet of that type.
    pub(crate) fn props_in(&mut self, ix: u32, slot: FontSlot) -> Option<(Arc<Props>, bool)> {
        let at = (ix, slot_number(slot));
        if let Some(done) = self.done.get(&at) {
            return done.clone();
        }
        if !self.kept.contains_key(&ix)
            && let Some(row) = self.rows.get(&ix)
        {
            self.kept.insert(ix, lenient(row, self.paragraph, self.palette, self.fonts));
        }
        let made = self.kept.get(&ix).and_then(|(kept, lossy)| {
            let props = row_props_in(kept, self.paragraph, self.palette, Some(slot)).ok().flatten();
            // A row whose every cell was left out still says so: the text it formats is carried whole in DiaCraft's data.
            props.or_else(|| lossy.then(|| Arc::new(Props::nothing()))).map(|props| (props, *lossy))
        });
        self.done.insert(at, made.clone());
        made
    }
}

/// Whether a field's shown text can be written as the content of a field element and read back as it is: the reader takes the text of the element as it stands, and the splice
/// writer's own check collapses its white space, so a text with a line break, a tab, or two white space characters together, or one that starts or ends with one, is written as plain text.
fn field_text_ok(shown: &str) -> bool {
    let mut previous_white = true;
    for c in shown.chars() {
        let white = matches!(c, ' ' | '\t' | '\n' | '\r' | '\u{2028}');
        if white && (previous_white || c != ' ') {
            return false;
        }
        previous_white = white;
    }
    !shown.is_empty() && !previous_white
}

/// The paragraphs of `text`, one for each stretch between line breaks, **each built from the parts in one pass**. `Err` in words for a text past
/// [`MOST_TEXT`], one with a character XML does not allow, or one with more paragraphs than
/// [`MOST_PARAGRAPHS`](crate::write::paragraphs::runs::MOST_PARAGRAPHS). `steps` counts one for each part and each paragraph.
pub(crate) fn model_paragraphs<'t>(text: &'t Text, steps: &mut u64) -> Result<ModelText<'t>, &'static str> {
    let bytes: usize = text
        .parts
        .iter()
        .map(|p| match p {
            TextPart::Chars(c) => c.len(),
            TextPart::Fld { text, .. } => text.len(),
            _ => 0,
        })
        .fold(0usize, usize::saturating_add);
    if bytes > MOST_TEXT {
        return Err(WORDS_TEXT_SIZE);
    }
    let mut b = Builder {
        out: ModelText::default(),
        current: ModelPara::default(),
        closed: Vec::new(),
        pp: 0,
        cp: 0,
        run_start: 0,
        after_cr: false,
        steps: 0,
    };
    for part in &text.parts {
        b.steps = b.steps.saturating_add(1);
        match part {
            TextPart::Chars(chars) => {
                if super::super::splice::has_bad_char(chars) {
                    return Err(super::super::splice::WORDS_XML_CHAR);
                }
                b.chars(chars)?;
            }
            TextPart::Cp(ix) => {
                if b.current.count > b.run_start {
                    b.closed.push(Stretch { start: b.run_start, end: b.current.count, row: b.cp });
                }
                b.run_start = b.current.count;
                b.cp = *ix;
            }
            TextPart::Pp(ix) => b.pp = *ix,
            TextPart::Tp(_) | TextPart::Raw(_) | TextPart::NativeRaw(_) => b.out.unsaid_parts = true,
            TextPart::Fld { ix, text } => {
                if super::super::splice::has_bad_char(text) {
                    return Err(super::super::splice::WORDS_XML_CHAR);
                }
                b.after_cr = false;
                if !field_text_ok(text) {
                    // Its characters are plain text, broken into paragraphs where they hold a line break: the file has no element that shows them as they are.
                    b.out.fields_as_text = b.out.fields_as_text.saturating_add(1);
                    b.chars(text)?;
                    continue;
                }
                let at = b.current.count;
                let len = text.chars().count();
                let start = b.current.chars.len();
                b.current.chars.push_str(text);
                b.current.count = b.current.count.saturating_add(len);
                let bytes = (start, b.current.chars.len());
                b.current.inlines.push(Inline::Field { at, len, ix: *ix, bytes });
                b.current.pieces.push(Piece { kind: PieceKind::Field, bytes, row: b.cp });
            }
            TextPart::OdfRaw(node) => {
                b.after_cr = false;
                let at = b.current.count;
                b.current.inlines.push(Inline::Mark { at, node });
                let end = b.current.chars.len();
                b.current.pieces.push(Piece { kind: PieceKind::Mark, bytes: (end, end), row: b.cp });
            }
        }
    }
    b.finish()?;
    *steps = steps.saturating_add(b.steps);
    Ok(b.out)
}

/// The stamp of a paragraph's characters as the reader made it (`read/elements/text.rs`, `characters_stamp`): the count, each piece, then where each of the file's spans began and ended.
/// `spans` are the places the held paragraph gives (`OdfRun::from` and `to`), so that the stamp is the one the file's paragraph had when the model's is the same text.
pub(crate) fn characters_stamp(para: &ModelPara<'_>, spans: impl Iterator<Item = (u32, u32)>) -> Stamp {
    let mut digest = Digest::new("characters");
    digest.bytes(&u64::try_from(para.count).unwrap_or(u64::MAX).to_le_bytes());
    for piece in &para.pieces {
        let text = para.chars.get(piece.bytes.0..piece.bytes.1).unwrap_or_default();
        match piece.kind {
            PieceKind::Text => {
                digest.text(text);
            }
            PieceKind::Field => {
                digest.bytes(&[1]).text(text);
            }
            PieceKind::Mark => {
                digest.bytes(&[2]);
            }
        }
    }
    for (from, to) in spans {
        digest.bytes(&u64::from(from).to_le_bytes()).bytes(&u64::from(to).to_le_bytes());
    }
    digest.finish()
}

/// The cells of `row` that a file can say, as a row of its own, and whether any was left out or said less than the model's. A cell stands or goes **alone**: a cell is tried as the
/// only cell of a row, so that one that has no attribute, a value its attribute cannot hold, or a font the table has no name for does not take the others with it. A formula's cell is
/// written as its cached value (and the row is told to have said less: the formula is carried).
#[expect(clippy::cast_possible_truncation, reason = "a font index is checked whole and below 1e9")]
fn lenient(row: &Row, paragraph: bool, palette: &dyn Fn(i64) -> Option<String>, fonts: &dyn Fn(i64) -> Option<String>) -> (Row, bool) {
    let mut kept = Row { ix: row.ix, ..Row::default() };
    let mut lossy = false;
    for (name, cell) in &row.cells {
        let mut candidate: Cell = cell.clone();
        if !matches!(candidate.formula, FormulaSlot::Absent | FormulaSlot::NoFormula) {
            lossy = true;
            candidate.formula = FormulaSlot::Absent;
        }
        if candidate.extra.is_some() || !candidate.raw.is_empty() || candidate.error.is_some() {
            lossy = true;
        }
        // A face given by its place in the document's table is the family the table names.
        if matches!(name.as_str(), "Font" | "AsianFont" | "ComplexScriptFont" | "BulletFont")
            && let Some(n) = candidate.value.as_ref().and_then(Value::number)
            && n != 0.0
        {
            match (n.fract() == 0.0 && n.abs() < 1e9).then(|| fonts(n as i64)).flatten() {
                Some(family) => candidate.value = Some(Value::from_text(&family)),
                None => {
                    lossy = true;
                    continue;
                }
            }
        }
        if candidate.value.is_none() {
            lossy = true;
            continue;
        }
        let mut alone = Row::default();
        alone.cells.insert(CellName::new(name.as_str()), candidate.clone());
        if row_props(&alone, paragraph, palette).is_err() {
            lossy = true;
            continue;
        }
        kept.cells.insert(name.clone(), candidate);
    }
    (kept, lossy)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/model/runs_model/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/odg/src/write/model/runs_model/kani_proofs.rs"]
mod kani_proofs;
