//! The phases of flattening what a shape shows through its master: its text, its picture, its text block and the rows of its text.

use super::super::Work;
use super::{Flattener, MAX_SECTIONS, Shown, section_over};
use diacraft_doc::{MasterStep, Rebind, RowKey, Section, Shape, ShapeRef, Sheet};
use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

impl Flattener<'_, '_, '_> {
    /// The text and the picture the shape shows, its own or its master's ([`Flattener::through_master`]).
    pub(super) fn master_shown(&self, at: &ShapeRef, shape: &Shape, master: &Shape) -> Shown {
        // The master's text with the shape's own field values in its fields: the copy holds what the shape shows.
        let text = shape.text.clone().or_else(|| master.text.as_ref().map(|m| diacraft_calc::inherited_text(&self.look.res, at, m)));
        let foreign =
            if shape.foreign.is_none() && shape.kind == diacraft_doc::ShapeType::Foreign { master.foreign.clone() } else { shape.foreign.clone() };
        (text, foreign)
    }

    /// The formula binding of the master's shapes, and the cells of the text block the master gives the copy ([`Flattener::through_master`]).
    pub(super) fn text_block_rebound(
        &self,
        at: &ShapeRef,
        shape: &Shape,
        master: &Shape,
        step: &MasterStep,
        sheet: &mut Sheet,
        work: &mut Work,
    ) -> Result<Rebind, String> {
        // A formula the copy takes from the master names the master's shapes: it must name the shapes of the page that stand for them ([`Flattener::rebound`]).
        let rebind = Rebind { instance: step.instance.clone(), master: step.master };
        self.text_block_through_master(at, shape, master, &rebind, sheet, work)?;
        Ok(rebind)
    }

    /// The rows of the master's text sections that the text names, laid under the shape's own rows ([`Flattener::through_master`]).
    pub(super) fn master_text_rows(
        &self,
        rebind: &Rebind,
        text: Option<&diacraft_doc::Text>,
        master: &Shape,
        sheet: &mut Sheet,
        work: &mut Work,
    ) -> Result<(), String> {
        // The rows the text names: a row of the master that no marker of the text reaches shows nothing, and the link to the master has it for the shape that is read again. Row 0 of the character and
        // paragraph rows is the one a text with no marker of its own is formatted by.
        let shown = text.map_or(&[][..], |t| &t.parts[..]);
        work.tick(shown.len() as u64)?;
        let (mut cp, mut pp, mut tp, mut fld): (BTreeSet<u32>, BTreeSet<u32>, BTreeSet<u32>, BTreeSet<u32>) = Default::default();
        cp.insert(0);
        pp.insert(0);
        for part in shown {
            match part {
                diacraft_doc::TextPart::Cp(ix) => cp.insert(*ix),
                diacraft_doc::TextPart::Pp(ix) => pp.insert(*ix),
                diacraft_doc::TextPart::Tp(ix) => tp.insert(*ix),
                diacraft_doc::TextPart::Fld { ix, .. } => fld.insert(*ix),
                _ => false,
            };
        }
        for (name, wanted) in [("Character", &cp), ("Paragraph", &pp), ("Tabs", &tp), ("Field", &fld)] {
            self.merge_text_section(name, wanted, master, rebind, sheet, work)?;
        }
        Ok(())
    }

    /// One kind of text-row section of the master laid under the shape's own ([`Flattener::master_text_rows`]).
    fn merge_text_section(
        &self,
        name: &str,
        wanted: &BTreeSet<u32>,
        master: &Shape,
        rebind: &Rebind,
        sheet: &mut Sheet,
        work: &mut Work,
    ) -> Result<(), String> {
        work.tick(master.sheet.sections.len() as u64)?;
        let inherited: Vec<&Arc<Section>> = master.sheet.sections.iter().filter(|s| s.name.as_str() == name).collect();
        if inherited.is_empty() {
            return Ok(());
        }
        if inherited.len() > MAX_SECTIONS {
            return Err(format!("a new shape has {} {name} sections, and an .odg save writes at most {MAX_SECTIONS}", inherited.len()));
        }
        // The sections of the copy that are the shape's own, taken out and put back with the rows of the master's that the text names laid under them.
        let mut kept: Vec<Arc<Section>> = Vec::new();
        let mut own_sections: Vec<Arc<Section>> = Vec::new();
        work.tick(sheet.sections.len() as u64)?;
        for section in std::mem::take(&mut sheet.sections) {
            if section.name.as_str() == name {
                own_sections.push(section);
            } else {
                kept.push(section);
            }
        }
        if own_sections.len() > MAX_SECTIONS {
            return Err(format!("a new shape has {} {name} sections, and an .odg save writes at most {MAX_SECTIONS}", own_sections.len()));
        }
        sheet.sections = kept;
        let by_ix: HashMap<Option<u32>, usize> = own_sections.iter().enumerate().rev().map(|(at, s)| (s.ix, at)).collect();
        let mut used = vec![false; own_sections.len()];
        for master_section in inherited {
            // Each row the text names is one look in the master's section (by key, through its table): the rows of the master that nothing names are not walked.
            work.tick(wanted.len() as u64)?;
            let mut picked = Section::new(name, master_section.ix);
            work.tick(master_section.cells.len() as u64)?;
            for (cell_name, cell) in &master_section.cells {
                picked.cells.insert(cell_name.clone(), self.rebound_cell(rebind, cell, work)?);
            }
            for ix in wanted {
                if let Some(row) = master_section.row(&RowKey::Ix(*ix)) {
                    picked.rows.push(self.rebound_row(rebind, row, work)?);
                }
            }
            let own = by_ix.get(&master_section.ix).and_then(|at| own_sections.get(*at).map(|own| (*at, own)));
            match own {
                Some((at, own)) => {
                    if let Some(flag) = used.get_mut(at) {
                        *flag = true;
                    }
                    sheet.sections.push(Arc::new(section_over(&picked, own, work)?));
                }
                None if picked.rows.is_empty() && picked.cells.is_empty() => {}
                None => sheet.sections.push(Arc::new(picked)),
            }
        }
        for (section, used) in own_sections.into_iter().zip(used) {
            if !used {
                sheet.sections.push(section);
            }
        }
        Ok(())
    }
}
