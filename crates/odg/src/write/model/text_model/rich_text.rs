//! The phases of writing a shape's rich text from the model.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{OdfText, Row, Sheet, Text};

use super::lists::{Level, beside_paragraphs};
use super::{Ctx, Facts, Held};
use crate::write::elements::frame::Editor;
use crate::write::markup::emit::Pfx;
use crate::write::markup::scan::ScanPage;
use crate::write::model::last_line;
use crate::write::model::runs_model::{ModelRows, ModelText, model_paragraphs};
use crate::write::{WriteError, WriteWork};

/// The state of the walk over a shape's paragraphs.
pub(super) struct ParagraphWalk<'a, 'm, 'r, 'h> {
    pub(super) model: &'a ModelText<'m>,
    /// How many paragraphs the file's text had.
    pub(super) held_paragraphs: usize,
    pub(super) matched: &'a [Option<Held<'h>>],
    pub(super) para_rows: &'a mut ModelRows<'r>,
    pub(super) char_rows: &'a mut ModelRows<'r>,
    pub(super) field_rows: &'a HashMap<u32, &'r Row>,
    pub(super) page: &'a ScanPage,
    pub(super) pfx: &'a Pfx,
    pub(super) facts: &'a mut Facts,
    pub(super) out: &'a mut String,
    pub(super) read: &'a mut Vec<(usize, String)>,
    pub(super) plain: &'a mut String,
    pub(super) stack: &'a mut Vec<Level>,
}

impl Editor<'_, '_> {
    /// The paragraphs, each with the lists round it, and what the file's element held beside them (`self.kept.beside`) at its place: before the paragraph it stood before.
    pub(super) fn write_paragraphs(&mut self, walk: ParagraphWalk<'_, '_, '_, '_>) -> Result<(), WriteError> {
        let ParagraphWalk { model, held_paragraphs, matched, para_rows, char_rows, field_rows, page, pfx, facts, out, read, plain, stack } = walk;
        // The list the last paragraph was an item of that its row made, so that the paragraphs of one row at one place are the items of one list.
        let mut made_list: Option<String> = None;
        let limit = self.list_limit();
        for (k, para) in model.paras.iter().enumerate() {
            self.work.charge_steps(1 + para.stretches.len() + para.inlines.len())?;
            let h = matched.get(k).and_then(Option::as_ref);
            if k > 0 {
                plain.push('\n');
            }
            // The paragraph's characters are copied twice more, for what the file reads as and for the check of the bytes made.
            self.work.charge_copy(para.chars.len().saturating_mul(2), self.limits)?;
            plain.push_str(&para.chars);
            // The row of the paragraph, and whether the file said what the model says of it.
            let pp = para_rows.props(para.pp);
            facts.used_para.insert(para.pp);
            facts.native &= !pp.as_ref().is_some_and(|(_, lossy)| *lossy);
            if pp.is_some() && !h.is_some_and(|h| h.row_holds) {
                facts.native = false;
            }
            let pp_props = pp.as_ref().map(|(p, _)| p);
            let list_depth = match h.filter(|h| h.row_holds) {
                Some(h) => h.para.levels.len(),
                None => usize::from(pp_props.is_some_and(|p| p.bullet)),
            };
            let written = self.paragraph(
                &Ctx { para, held: h, pp: pp_props, pp_row: para_rows.row(para.pp), page, pfx, text_prefix: &pfx.text, list_depth },
                char_rows,
                field_rows,
                facts,
            )?;
            // What stood before it, which no list goes round. A paragraph that is none of the file's is taken for the one at its place while the text has as many as the file's.
            if let Some(at) = h.map(|h| h.at).or((model.paras.len() == held_paragraphs).then_some(k)) {
                while let Some(child) = self.kept.beside.next_before(Some(at)) {
                    self.lists(out, stack, Vec::new(), &pfx.text)?;
                    made_list = None;
                    self.push_charged(out, &child)?;
                }
            }
            // The lists round it.
            let want = self.levels_for(h, pp_props, page, pfx, &mut made_list, limit)?;
            self.lists(out, stack, want, &pfx.text)?;
            if let Some(level) = stack.last_mut() {
                level.next_paragraph(out);
            }
            if written.checked {
                read.push((k, para.chars.clone()));
            }
            out.push_str(&written.xml);
        }
        Ok(())
    }

    /// The lists still open are closed, and what stood after the last paragraph is written.
    pub(super) fn close_open_lists(&mut self, out: &mut String, stack: &mut Vec<Level>, text_prefix: &str) -> Result<(), WriteError> {
        self.lists(out, stack, Vec::new(), text_prefix)?;
        while let Some(child) = self.kept.beside.next_before(None) {
            self.push_charged(out, &child)?;
        }
        Ok(())
    }
}

/// The paragraphs of `text` that the file shows: **the line break that ends the text has none**, unless the file the text was read from has one there, an empty paragraph that
/// another program draws. A row that the line after the last line break alone is on is said by the text, which is carried whole.
pub(super) fn shown_paragraphs<'t>(text: &'t Text, steps: &mut u64) -> Result<ModelText<'t>, &'static str> {
    let mut model = model_paragraphs(text, steps)?;
    let ends = model.paras.len() > 1 && model.paras.last().is_some_and(|last| last.chars.is_empty() && last.inlines.is_empty());
    if ends
        && !last_line::is_the_files(text, &model.paras, steps)
        && let Some(last) = model.paras.pop()
    {
        model.unsaid_parts |= model.paras.last().is_none_or(|before| before.pp != last.pp);
    }
    Ok(model)
}

/// A text of one empty paragraph is no text: the plain path writes the one empty paragraph.
pub(super) fn has_only_empty_paragraph(model: &ModelText<'_>) -> bool {
    model.paras.len() == 1 && model.paras.first().is_none_or(|p| p.chars.is_empty() && p.inlines.is_empty())
}

/// The `Field` rows by `IX`, once for the shape: a field finds its row by one probe.
pub(super) fn field_rows<'s>(sheet: &'s Sheet, steps: &mut u64, work: &mut WriteWork) -> Result<HashMap<u32, &'s Row>, WriteError> {
    let mut field_rows: HashMap<u32, &Row> = HashMap::new();
    for section in sheet.sections.iter().filter(|s| s.name.as_str() == "Field") {
        for row in section.rows.iter() {
            *steps = steps.saturating_add(1);
            if let Some(ix) = row.ix {
                field_rows.entry(ix).or_insert(row);
            }
        }
    }
    work.charge_steps(usize::try_from(*steps).unwrap_or(usize::MAX))?;
    Ok(field_rows)
}

/// Which paragraph of the model is which paragraph of the file.
pub(super) fn matched_paragraphs<'h>(
    model: &ModelText<'_>,
    held: Option<&'h OdfText>,
    para_rows: &mut ModelRows<'_>,
    work: &mut WriteWork,
) -> Result<(Vec<Option<Held<'h>>>, Facts), WriteError> {
    let mut ignored_runs = 0usize;
    let matched = super::match_held(&model.paras, held, para_rows, work, &mut ignored_runs)?;
    // What the lists of the file's paragraphs held beside them goes with the lists: where a paragraph is not written in its own, it is left out. (The match charged the paragraphs.)
    let paragraphs = held.map_or(&[][..], |odf| odf.paragraphs.as_slice());
    work.charge_steps(paragraphs.iter().map(|para| para.levels.len()).fold(0, usize::saturating_add))?;
    let in_place: HashSet<usize> = matched.iter().flatten().filter(|held| held.row_holds).map(|held| held.at).collect();
    let outside = paragraphs.iter().enumerate().filter(|(at, _)| !in_place.contains(at)).map(|(_, para)| beside_paragraphs(&para.levels)).sum();
    ignored_runs = ignored_runs.saturating_add(outside);
    let facts = Facts {
        native: !model.carriage_returns && !model.unsaid_parts && model.fields_as_text == 0,
        used_para: HashSet::new(),
        used_char: HashSet::new(),
        used_field: HashSet::new(),
        said: HashMap::new(),
        as_text: model.fields_as_text,
        crossing: ignored_runs,
    };
    Ok((matched, facts))
}

/// Every row of the three sections is one a paragraph, run or field uses, or the file does not say all of the text.
pub(super) fn all_rows_used(facts: &mut Facts, para_rows: &ModelRows<'_>, char_rows: &ModelRows<'_>, field_rows: &HashMap<u32, &Row>) {
    facts.native &= para_rows.ixs().all(|ix| facts.used_para.contains(&ix));
    facts.native &= char_rows.ixs().all(|ix| facts.used_char.contains(&ix));
    facts.native &= field_rows.keys().all(|ix| facts.used_field.contains(ix));
}
