//! A text told paragraph by paragraph: its characters, and the stretches of them that each `Character`, `Paragraph` and `Tabs` row formats.
//!
//! A text's markers (`cp`, `pp`, `tp`) name a row for the characters after them. The rows are compared as cells of the sheet, so what is asked here is which characters each
//! formats: the rows of one place give a character one format, whatever their numbers.

use std::collections::HashMap;

use diacraft_doc::{CellAddr, RowKey, SectionKey, Sheet, SheetRef, Text, TextPart, ValueKind, cell_info, listed_cells};

use super::super::cells::{Same, is_default};
use super::super::class::Class;
use super::super::meter::Stop;
use super::{Compare, RESOLVE_STEPS, effective, text_bytes};

/// The sections whose rows the markers name, in the order of the rows of a [`Stretch`].
const MARKED: [&str; 3] = ["Character", "Paragraph", "Tabs"];

/// A paragraph: its characters and the stretches they make.
#[derive(Default)]
pub(super) struct Paragraph {
    pub(super) characters: String,
    stretches: Vec<Stretch>,
}

/// Characters that follow one another under the same three rows: how many, and the `IX` of the row of each section of [`MARKED`].
#[derive(Clone, Copy)]
struct Stretch {
    count: usize,
    rows: [u32; 3],
}

/// What a comparison of the rows of a shape's text works with: its sheets, and what each pair of rows was found to be.
struct Rows<'a> {
    sheets: &'a (SheetRef, SheetRef),
    local: (&'a Sheet, &'a Sheet),
    same: HashMap<(usize, u32, u32), bool>,
}

impl Paragraph {
    /// Adds characters formatted by `rows`.
    fn add(&mut self, characters: &str, rows: [u32; 3]) {
        if characters.is_empty() {
            return;
        }
        self.characters.push_str(characters);
        let count = characters.chars().count();
        match self.stretches.last_mut() {
            Some(last) if last.rows == rows => last.count = last.count.saturating_add(count),
            _ => self.stretches.push(Stretch { count, rows }),
        }
    }
}

impl Compare<'_> {
    /// The class a shape differs in because characters of its text are formatted otherwise in the file: a paragraph whose characters came back and whose rows give one of them
    /// another format. → as bits. A paragraph whose characters differ is told as text.
    pub(super) fn rows_of_characters(
        &mut self,
        sheets: &(SheetRef, SheetRef),
        local: (&Sheet, &Sheet),
        before: Option<&Text>,
        after: Option<&Text>,
    ) -> Result<u32, Stop> {
        let (Some(before), Some(after)) = (before, after) else { return Ok(0) };
        // Where neither text names a row but the first of its section, the same rows format every character of both.
        if !names_rows(before) && !names_rows(after) {
            return Ok(0);
        }
        let bytes = text_bytes(before).saturating_add(text_bytes(after));
        self.step(before.parts.len().saturating_add(after.parts.len()).saturating_add(bytes >> 6))?;
        let mut rows = Rows { sheets, local, same: HashMap::new() };
        for (at, (wanted, found)) in split(before).iter().zip(split(after).iter()).enumerate() {
            if wanted.characters == found.characters && !self.same_stretches(&mut rows, &wanted.stretches, &found.stretches)? {
                return Ok(self.flag(Class::TextFormatting, || format!("characters of the paragraph {at} are formatted by other rows")));
            }
        }
        Ok(0)
    }

    /// Whether two lists of stretches over the same characters give each of them one format. The rows of a paragraph and of its tabs are those at its start.
    fn same_stretches(&mut self, rows: &mut Rows<'_>, wanted: &[Stretch], found: &[Stretch]) -> Result<bool, Stop> {
        self.step(wanted.len().saturating_add(found.len()))?;
        let (mut wanted, mut found) = (wanted.iter().copied(), found.iter().copied());
        let (mut here, mut there) = (wanted.next(), found.next());
        let mut sections = MARKED.len();
        while let (Some(a), Some(b)) = (here, there) {
            for (section, (&x, &y)) in a.rows.iter().zip(&b.rows).enumerate().take(sections) {
                if x != y && !self.same_row_format(rows, section, x, y)? {
                    return Ok(false);
                }
            }
            sections = 1;
            let count = a.count.min(b.count);
            here = if a.count > count { Some(Stretch { count: a.count - count, ..a }) } else { wanted.next() };
            there = if b.count > count { Some(Stretch { count: b.count - count, ..b }) } else { found.next() };
        }
        Ok(true)
    }

    /// Whether the row `wanted` of the drawing and the row `found` of the file, of one section, give one format: every cell the section lists or either row holds, as the shape
    /// has it through its masters and style sheets. Worked out once for each pair of rows of a text.
    fn same_row_format(&mut self, rows: &mut Rows<'_>, section: usize, wanted: u32, found: u32) -> Result<bool, Stop> {
        if let Some(&same) = rows.same.get(&(section, wanted, found)) {
            return Ok(same);
        }
        let name = MARKED.get(section).copied().unwrap_or_default();
        let key = SectionKey::new(name, None);
        let held = |sheet: &Sheet, ix: u32| -> Vec<String> {
            let row = sheet.section(&key).and_then(|section| section.row(&RowKey::Ix(ix)));
            row.map(|row| row.cells.keys().map(|cell| cell.as_str().to_owned()).collect()).unwrap_or_default()
        };
        let listed = listed_cells().filter(|(of, _, _)| *of == Some(name)).map(|(_, cell, _)| cell.to_owned());
        let mut cells: Vec<String> = listed.chain(held(rows.local.0, wanted)).chain(held(rows.local.1, found)).collect();
        cells.sort_unstable();
        cells.dedup();
        let mut same = true;
        for cell in &cells {
            self.step(RESOLVE_STEPS.saturating_mul(2))?;
            let info = cell_info(Some(name), cell);
            let kind = if info.listed { info.kind } else { ValueKind::Scalar };
            let given = effective(self.resolver_before(), &rows.sheets.0, &CellAddr::in_row(name, None, RowKey::Ix(wanted), cell)).value;
            let has = effective(self.resolver_after(), &rows.sheets.1, &CellAddr::in_row(name, None, RowKey::Ix(found), cell)).value;
            same = match (given, has) {
                (Some(given), Some(has)) => self.same(kind, given, has)? != Same::No,
                (Some(one), None) | (None, Some(one)) => is_default(kind, one),
                (None, None) => true,
            };
            if !same {
                break;
            }
        }
        rows.same.insert((section, wanted, found), same);
        Ok(same)
    }
}

/// The paragraphs of a text: the characters and the shown text of its fields, split at every line break (a carriage return is a paragraph break), the empty paragraphs at the
/// end left off.
pub(super) fn split(text: &Text) -> Vec<Paragraph> {
    let mut list: Vec<Paragraph> = vec![Paragraph::default()];
    let mut rows = [0_u32; 3];
    // A carriage return and a line feed after it are one break.
    let mut after_return = false;
    for part in &text.parts {
        let chars: &str = match part {
            TextPart::Chars(chars) => chars,
            TextPart::Fld { text, .. } => text,
            TextPart::Cp(ix) => {
                rows[0] = *ix;
                continue;
            }
            TextPart::Pp(ix) => {
                rows[1] = *ix;
                continue;
            }
            TextPart::Tp(ix) => {
                rows[2] = *ix;
                continue;
            }
            TextPart::Raw(_) | TextPart::OdfRaw(_) | TextPart::NativeRaw(_) => continue,
        };
        // The text is copied once, in slices between the breaks (the breaks are ASCII, so a slice ends where a character does).
        let mut start = 0;
        for (at, byte) in chars.bytes().enumerate() {
            if byte != b'\r' && byte != b'\n' {
                continue;
            }
            if let (Some(last), Some(slice)) = (list.last_mut(), chars.get(start..at)) {
                last.add(slice, rows);
            }
            // (A slice that is empty after a return that a line feed follows is no break of its own.)
            let continues_return = byte == b'\n' && after_return && start == at;
            if !continues_return {
                list.push(Paragraph::default());
            }
            after_return = byte == b'\r';
            start = at.saturating_add(1);
        }
        if let (Some(last), Some(slice)) = (list.last_mut(), chars.get(start..)) {
            if !slice.is_empty() {
                after_return = false;
            }
            last.add(slice, rows);
        }
    }
    while list.last().is_some_and(|paragraph| paragraph.characters.is_empty()) {
        list.pop();
    }
    list
}

/// Whether a text names a row other than the first of its section for any characters.
fn names_rows(text: &Text) -> bool {
    text.parts.iter().any(|part| matches!(part, TextPart::Cp(ix) | TextPart::Pp(ix) | TextPart::Tp(ix) if *ix != 0))
}
