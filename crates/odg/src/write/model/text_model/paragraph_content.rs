//! The phases of writing the characters, elements, fields and marks of one paragraph.

use diacraft_sort::SharedSort as _;

use super::inside::Inside;
use super::{FieldAt, Tags};
use crate::write::WriteError;
use crate::write::elements::frame::Editor;
use crate::write::model::runs_model::ModelPara;
use crate::write::paragraphs::zero::Spaces;

/// An element round a stretch of a paragraph's characters, opened where the stretch starts and closed where it ends.
pub(super) struct Cover {
    pub(super) from: usize,
    pub(super) to: usize,
    pub(super) tags: Tags,
    /// The content of the element is plain text the reader takes as it stands (a field's).
    pub(super) raw: bool,
    /// The element is one the file held (a link, a span with an attribute), and not a run the model's own rows say: when it crosses another it is not written.
    pub(super) held: bool,
    /// The zero-width things at its two ends that stand inside it.
    pub(super) inside: Inside,
}

/// What the sweep of one paragraph has written and has open.
#[derive(Default)]
struct Sweep {
    out: String,
    /// The elements open, innermost last.
    opened: Vec<usize>,
    /// How many of them hold text the reader takes as it stands.
    raw_open: usize,
    next_cover: usize,
    /// How many of each list of zero-width things are written.
    written: [usize; 2],
}

/// The zero-width things of a paragraph as markup, each with its place: the elements of the file that show no character, then the marks of the text. At one place they are written in that order.
pub(super) type ZeroWidth = [Vec<(usize, String)>; 2];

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
    /// innermost is the first to end, and a cut is one look at the top of the stack and no scan of it. Gives the markup and how many of each list of zero-width things it holds.
    pub(super) fn paragraph_sweep(
        &mut self,
        para: &ModelPara<'_>,
        covers: &[Cover],
        zeros: &ZeroWidth,
        fields: &[FieldAt],
        cuts: &[usize],
        text_prefix: &str,
    ) -> Result<(String, [usize; 2]), WriteError> {
        let mut writer = Spaces::new(&para.chars, text_prefix, "");
        let mut chars = para.chars.char_indices().peekable();
        let mut sweep = Sweep::default();
        let mut next_field = 0usize;
        for (i, &a) in cuts.iter().enumerate() {
            self.put_place(&mut sweep, covers, zeros, a)?;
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
                self.put_field(&mut sweep.out, field, shown)?;
                // A field's shown text ends in no white space (`field_text_ok`): the next space is a character's.
                writer.shown(field.len);
                continue;
            }
            let piece = super::take(&para.chars, &mut chars, b - a)?;
            self.work.charge_copy(piece.len(), self.limits)?;
            if sweep.raw_open > 0 {
                sweep.out.push_str(&diacraft_container::xml::escape::minimal_text(piece));
                // The reader takes the content of such an element as it stands; the next space is a character's when this ends in none.
                if piece.chars().next_back().is_some_and(char::is_whitespace) { writer.field(b - a) } else { writer.shown(b - a) }
            } else {
                writer.text(piece, &mut sweep.out);
            }
        }
        for &c in sweep.opened.iter().rev() {
            if let Some(cover) = covers.get(c) {
                self.push_charged(&mut sweep.out, &cover.tags.close)?;
            }
        }
        Ok((sweep.out, sweep.written))
    }

    /// What stands at the place `a`: the end tags of the elements that end there, the start tags of those that start there, and the zero-width things, each between the tags of the elements it
    /// stands inside.
    fn put_place(&mut self, sweep: &mut Sweep, covers: &[Cover], zeros: &ZeroWidth, a: usize) -> Result<(), WriteError> {
        let first = zeros.each_ref().map(|list| list.partition_point(|z| z.0 < a));
        let end = zeros.each_ref().map(|list| list.partition_point(|z| z.0 <= a));
        // Close the elements that end here, each after what stands inside it.
        while let Some(&top) = sweep.opened.last() {
            let Some(cover) = covers.get(top).filter(|c| c.to <= a) else { break };
            if cover.to == a {
                let mut upto = cover.inside.last;
                for ((upto, first), end) in upto.iter_mut().zip(first).zip(end) {
                    if *upto > 0 {
                        *upto = first.saturating_add(*upto).min(end);
                    }
                }
                self.put_zeros(sweep, zeros, upto)?;
            }
            self.push_charged(&mut sweep.out, &cover.tags.close)?;
            sweep.raw_open = sweep.raw_open.saturating_sub(usize::from(cover.raw));
            sweep.opened.pop();
        }
        // Open the elements that start here, each after what stands outside it.
        while let Some(cover) = covers.get(sweep.next_cover) {
            if cover.from > a {
                break;
            }
            if cover.to > a {
                let inside = if cover.from == a { cover.inside.first } else { [0; 2] };
                let mut upto = end;
                for (upto, inside) in upto.iter_mut().zip(inside) {
                    *upto = upto.saturating_sub(inside);
                }
                self.put_zeros(sweep, zeros, upto)?;
                self.push_charged(&mut sweep.out, &cover.tags.open)?;
                sweep.raw_open = sweep.raw_open.saturating_add(usize::from(cover.raw));
                sweep.opened.push(sweep.next_cover);
            }
            sweep.next_cover += 1;
        }
        self.put_zeros(sweep, zeros, end)
    }

    /// Writes the zero-width things of each list that are not written yet, up to `upto`.
    fn put_zeros(&mut self, sweep: &mut Sweep, zeros: &ZeroWidth, upto: [usize; 2]) -> Result<(), WriteError> {
        for ((list, written), upto) in zeros.iter().zip(&mut sweep.written).zip(upto) {
            while *written < upto {
                let Some((_, text)) = list.get(*written) else { break };
                self.push_charged(&mut sweep.out, text)?;
                *written += 1;
            }
        }
        Ok(())
    }

    /// A field's element round what it shows, or round what the file's element held.
    fn put_field(&mut self, out: &mut String, field: &FieldAt, shown: &str) -> Result<(), WriteError> {
        self.push_charged(out, &field.tags.open)?;
        match &field.inside {
            Some(inside) => self.push_charged(out, inside)?,
            None => {
                self.work.charge_copy(shown.len(), self.limits)?;
                out.push_str(&diacraft_container::xml::escape::minimal_text(shown));
            }
        }
        self.push_charged(out, &field.tags.close)
    }

    /// The zero-width things left, at the end.
    pub(super) fn trailing_marks(&mut self, out: &mut String, zeros: &ZeroWidth, written: [usize; 2]) -> Result<(), WriteError> {
        for (list, written) in zeros.iter().zip(written) {
            for (_, text) in list.iter().skip(written) {
                self.push_charged(out, text)?;
            }
        }
        Ok(())
    }
}

/// The cut points of a paragraph's covers, fields and zero-width things, with each of those in its order.
pub(super) fn paragraph_cuts(
    para: &ModelPara<'_>,
    covers: &mut [Cover],
    zeros: &mut ZeroWidth,
    fields: &mut [FieldAt],
) -> Result<Vec<usize>, WriteError> {
    let total = para.count;
    // Outer first: by place, the longer first, and the order they were made in (the sort is stable).
    covers.shared_sort_by(|a, b| a.from.cmp(&b.from).then(b.to.cmp(&a.to)));
    count_inner_first(covers);
    for list in zeros.iter_mut() {
        list.shared_sort_by_key(|z| z.0);
    }
    fields.shared_sort_by_key(|f| f.at);
    let mut cuts: Vec<usize> = Vec::new();
    cuts.try_reserve(2 + covers.len() * 2 + fields.len() * 2 + zeros.iter().map(Vec::len).sum::<usize>())
        .map_err(|_| WriteError::Limit { what: "memory for the runs of a paragraph", max: covers.len() as u64 })?;
    cuts.extend([0, total]);
    for c in covers {
        cuts.extend([c.from, c.to]);
    }
    for f in fields {
        cuts.extend([f.at, f.at.saturating_add(f.len)]);
    }
    cuts.extend(zeros.iter().flatten().map(|z| z.0));
    cuts.retain(|c| *c <= total);
    cuts.sort_unstable();
    cuts.dedup();
    Ok(cuts)
}

/// What stands inside an element at its first place stands inside every element round it that starts there too: the count of each takes in those of the elements that start at its place further
/// in. `covers` are in order, outer first.
fn count_inner_first(covers: &mut [Cover]) {
    let mut inner = (0usize, [0usize; 2]);
    for cover in covers.iter_mut().rev().filter(|c| c.to > c.from) {
        if cover.from == inner.0 {
            for (own, further_in) in cover.inside.first.iter_mut().zip(inner.1) {
                *own = (*own).max(further_in);
            }
        }
        inner = (cover.from, cover.inside.first);
    }
}
