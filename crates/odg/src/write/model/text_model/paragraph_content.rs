//! The phases of writing the characters, elements, fields and marks of one paragraph.

use diacraft_sort::SharedSort as _;

use super::{Cover, FieldAt};
use crate::write::WriteError;
use crate::write::elements::frame::Editor;
use crate::write::model::runs_model::ModelPara;
use crate::write::paragraphs::zero::Spaces;

impl Editor<'_, '_> {
    /// No cut is inside a field: its characters are written as one.
    pub(super) fn cuts_outside_fields(&mut self, cuts: Vec<usize>, fields: &[FieldAt]) -> Result<Vec<usize>, WriteError> {
        let mut kept: Vec<usize> = Vec::with_capacity(cuts.len());
        let mut walk = fields.iter().peekable();
        for c in cuts {
            while walk.peek().is_some_and(|f| f.at.saturating_add(f.len) <= c) {
                walk.next();
            }
            if walk.peek().is_some_and(|f| f.at < c) {
                continue;
            }
            kept.push(c);
        }
        self.work.charge_steps(kept.len())?;
        Ok(kept)
    }

    /// The elements open, innermost last, and how many of them hold text the reader takes as it stands. The covers nest (the ones that cross are left out: `drop_crossing`), so the
    /// innermost is the first to end, and a cut is one look at the top of the stack and no scan of it.
    pub(super) fn paragraph_sweep(
        &mut self,
        para: &ModelPara<'_>,
        covers: &[Cover],
        marks: &[(usize, String)],
        fields: &[FieldAt],
        cuts: &[usize],
        text_prefix: &str,
    ) -> Result<(String, usize), WriteError> {
        let mut out = String::new();
        let mut writer = Spaces::new(&para.chars, text_prefix, "");
        let mut chars = para.chars.char_indices().peekable();
        let mut opened: Vec<usize> = Vec::new();
        let mut raw_open = 0usize;
        let (mut next_cover, mut next_mark, mut next_field) = (0usize, 0usize, 0usize);
        for (i, &a) in cuts.iter().enumerate() {
            // Close the elements that end here.
            while let Some(&top) = opened.last() {
                let Some(cover) = covers.get(top).filter(|c| c.to <= a) else { break };
                self.push_charged(&mut out, &cover.tags.close)?;
                raw_open = raw_open.saturating_sub(usize::from(cover.raw));
                opened.pop();
            }
            // The marks at this place.
            while let Some((at, text)) = marks.get(next_mark) {
                if *at > a {
                    break;
                }
                self.push_charged(&mut out, text)?;
                next_mark += 1;
            }
            // The elements that start here.
            while let Some(cover) = covers.get(next_cover) {
                if cover.from > a {
                    break;
                }
                if cover.to > a {
                    self.push_charged(&mut out, &cover.tags.open)?;
                    raw_open = raw_open.saturating_add(usize::from(cover.raw));
                    opened.push(next_cover);
                }
                next_cover += 1;
            }
            let Some(&b) = cuts.get(i + 1) else { break };
            if b <= a {
                continue;
            }
            self.work.charge_steps(1)?;
            if let Some(field) = fields.get(next_field).filter(|f| f.at == a) {
                // A field is its element round the characters it shows.
                next_field += 1;
                let shown = para.chars.get(field.bytes.0..field.bytes.1).unwrap_or_default();
                super::take(&para.chars, &mut chars, field.len)?;
                self.push_charged(&mut out, &field.tags.open)?;
                self.work.charge_copy(shown.len(), self.limits)?;
                out.push_str(&diacraft_container::xml::escape::minimal_text(shown));
                self.push_charged(&mut out, &field.tags.close)?;
                // A field's shown text ends in no white space (`field_text_ok`): the next space is a character's.
                writer.shown(field.len);
                continue;
            }
            let piece = super::take(&para.chars, &mut chars, b - a)?;
            self.work.charge_copy(piece.len(), self.limits)?;
            if raw_open > 0 {
                out.push_str(&diacraft_container::xml::escape::minimal_text(piece));
                // The reader takes the content of such an element as it stands; the next space is a character's when this ends in none.
                if piece.chars().next_back().is_some_and(char::is_whitespace) { writer.field(b - a) } else { writer.shown(b - a) }
            } else {
                writer.text(piece, &mut out);
            }
        }
        for &c in opened.iter().rev() {
            if let Some(cover) = covers.get(c) {
                self.push_charged(&mut out, &cover.tags.close)?;
            }
        }
        Ok((out, next_mark))
    }

    /// Marks at the end.
    pub(super) fn trailing_marks(&mut self, out: &mut String, marks: &[(usize, String)], next_mark: usize) -> Result<(), WriteError> {
        for (_, text) in marks.iter().skip(next_mark) {
            self.push_charged(out, text)?;
        }
        Ok(())
    }
}

/// The cut points of a paragraph's covers, fields and marks, with the covers, marks and fields in their order.
pub(super) fn paragraph_cuts(
    para: &ModelPara<'_>,
    covers: &mut [Cover],
    marks: &mut [(usize, String)],
    fields: &mut [FieldAt],
) -> Result<Vec<usize>, WriteError> {
    let total = para.count;
    // Outer first: by place, the longer first, and the order they were made in (the sort is stable).
    covers.shared_sort_by(|a, b| a.from.cmp(&b.from).then(b.to.cmp(&a.to)));
    marks.shared_sort_by_key(|m| m.0);
    fields.shared_sort_by_key(|f| f.at);
    let mut cuts: Vec<usize> = Vec::new();
    cuts.try_reserve(2 + covers.len() * 2 + fields.len() * 2 + marks.len())
        .map_err(|_| WriteError::Limit { what: "memory for the runs of a paragraph", max: covers.len() as u64 })?;
    cuts.extend([0, total]);
    for c in covers {
        cuts.extend([c.from, c.to]);
    }
    for f in fields {
        cuts.extend([f.at, f.at.saturating_add(f.len)]);
    }
    cuts.extend(marks.iter().map(|m| m.0));
    cuts.retain(|c| *c <= total);
    cuts.sort_unstable();
    cuts.dedup();
    Ok(cuts)
}
