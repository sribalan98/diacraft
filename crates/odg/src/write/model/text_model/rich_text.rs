//! The phases of writing a shape's rich text from the model.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{OdfText, Row, Sheet};

use super::{Ctx, Facts, Held, Level};
use crate::write::elements::frame::Editor;
use crate::write::markup::emit::Pfx;
use crate::write::markup::scan::ScanPage;
use crate::write::model::runs_model::{ModelRows, ModelText};
use crate::write::{WriteError, WriteWork};

/// The state of the walk over a shape's paragraphs.
pub(super) struct ParagraphWalk<'a, 'm, 'r, 'h> {
    pub(super) model: &'a ModelText<'m>,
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
    /// The list the last paragraph was an item of that its row made, so that the paragraphs of one row at one place are the items of one list.
    pub(super) fn write_paragraphs(&mut self, walk: ParagraphWalk<'_, '_, '_, '_>) -> Result<(), WriteError> {
        let ParagraphWalk { model, matched, para_rows, char_rows, field_rows, page, pfx, facts, out, read, plain, stack } = walk;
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
            // The lists round it.
            let want = self.levels_for(h, pp_props, page, pfx, &mut made_list, limit)?;
            self.lists(out, stack, want, &pfx.text)?;
            if written.checked {
                read.push((k, para.chars.clone()));
            }
            out.push_str(&written.xml);
        }
        Ok(())
    }

    /// The lists still open are closed.
    pub(super) fn close_open_lists(&mut self, out: &mut String, stack: &mut Vec<Level>, text_prefix: &str) -> Result<(), WriteError> {
        self.lists(out, stack, Vec::new(), text_prefix)
    }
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
    let facts = Facts {
        native: !model.carriage_returns && !model.unsaid_parts && model.fields_as_text == 0,
        used_para: HashSet::new(),
        used_char: HashSet::new(),
        used_field: HashSet::new(),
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
