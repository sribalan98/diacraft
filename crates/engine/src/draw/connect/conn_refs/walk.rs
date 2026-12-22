//! The walk over a page's formulas: whose rows moved, how, and what it has cost.

use diacraft_calc::row_refs::{self, CONNECTIONS, RowTarget};
use diacraft_doc::{Cell, CellName, FormulaSlot, Sheet};

use super::{At, Edit, RowMap, ScanWork, Spot, Text, last_point_words, refused, renumber_text};
use crate::draw::{Problem, Which};

/// The walk over a page's formulas: whose rows moved, how, and what it has cost.
pub(super) struct Walk<'a> {
    pub(super) map: &'a RowMap,
    pub(super) target: u32,
    pub(super) work: &'a mut ScanWork,
    /// The cells of a connector's end that were rewritten.
    pub(super) end_cells: usize,
}

impl Walk<'_> {
    /// The formulas of one sheet that name a row that moves, rewritten. `owner` is the shape whose sheet it is, `None` for the page's.
    pub(super) fn sheet(&mut self, sheet: &Sheet, owner: Option<u32>) -> Result<Vec<Edit>, Problem> {
        let mut edits = Vec::new();
        for (name, cell) in &sheet.cells {
            self.cell(&mut edits, &At { spot: Spot::Direct, section: None, row: None }, name, cell, owner)?;
        }
        for (si, section) in sheet.sections.iter().enumerate() {
            if section.del {
                continue;
            }
            for (name, cell) in &section.cells {
                self.cell(&mut edits, &At { spot: Spot::Section(si), section: Some(section.as_ref()), row: None }, name, cell, owner)?;
            }
            for (ri, row) in section.rows.iter().enumerate() {
                if row.del {
                    continue;
                }
                for (name, cell) in &row.cells {
                    self.cell(
                        &mut edits,
                        &At { spot: Spot::Row(si, ri), section: Some(section.as_ref()), row: Some(row.as_ref()) },
                        name,
                        cell,
                        owner,
                    )?;
                }
            }
        }
        Ok(edits)
    }

    /// One cell: counted, and its formula rewritten if it names a row of the shape that moves.
    pub(super) fn cell(&mut self, edits: &mut Vec<Edit>, at: &At<'_>, name: &CellName, cell: &Cell, owner: Option<u32>) -> Result<(), Problem> {
        let FormulaSlot::Local(formula) = &cell.formula else { return Ok(()) };
        let own = owner == Some(self.target);
        // The marker is a list, which the renumbering of the page reads on its own.
        if own && at.is_marker(name) {
            return Ok(());
        }
        let text: &str = &formula.source;
        self.work.charge_cell(text.len())?;
        if !row_refs::mentions(text, CONNECTIONS) {
            return Ok(());
        }
        // The cells of an end of a connector are the ones an end that chose its own row speaks for.
        let end = match (at.spot, owner, name.as_str()) {
            (Spot::Direct, Some(id), "BeginX" | "BeginY") => Some((id, Which::Begin)),
            (Spot::Direct, Some(id), "EndX" | "EndY") => Some((id, Which::End)),
            _ => None,
        };
        let target = RowTarget { sheet: self.target, unqualified: own };
        let rewritten = renumber_text(self.map, self.work, text, target, end);
        let of = || {
            let reference = diacraft_calc::reference_name(&at.address(name)).unwrap_or_else(|| name.to_string());
            let reference = match (&at.section, reference.strip_suffix(".Value")) {
                (Some(section), Some(short)) if section.name.as_str() == "User" => short.to_owned(),
                _ => reference,
            };
            match owner {
                Some(id) => format!("Sheet.{id}!{reference}"),
                None => format!("the page's {reference}"),
            }
        };
        match rewritten {
            Ok(Text::Same) => {}
            Ok(Text::New(formula)) => {
                self.end_cells = self.end_cells.saturating_add(usize::from(end.is_some()));
                edits.push(Edit { spot: at.spot, name: name.clone(), formula });
            }
            Ok(Text::Gone) => return Err(Problem::failed(last_point_words(self.target, &format!("the formula of {}", of())))),
            Err(error) => return Err(refused(error, self.target, &of())),
        }
        Ok(())
    }
}
