//! Where a fill cell (`FillPattern`, `FillGradientEnabled`) of a shape that holds none of its own is found: the drawing's style sheets by `ID`, indexed the first time one is asked for (a restyle of a colour on a shape whose styles state no fill), with each sheet looked at counted in the steps the comparison is held to.

use diacraft_doc::Document;
use std::collections::HashMap;

/// The most style sheets a fill cell is looked for through for one shape.
const MOST_STYLE_STEPS: usize = 64;

/// Where a fill cell (`FillPattern`, `FillGradientEnabled`) of a shape that holds none of its own is found: the drawing's style sheets by `ID`, indexed the first
/// time one is asked for (a restyle of a colour on a shape whose styles state no fill), with each sheet looked at counted in the steps the comparison is held to.
pub(crate) struct Fills<'a> {
    pub(super) document: &'a Document,
    by_id: std::cell::OnceCell<HashMap<u32, usize>>,
}

impl<'a> Fills<'a> {
    pub(crate) fn new(document: &'a Document) -> Fills<'a> {
        Fills { document, by_id: std::cell::OnceCell::new() }
    }

    /// The colour an index of the fixed palette or of the document's table names, as `#rrggbb`.
    pub(crate) fn palette(&self, index: i64) -> Option<String> {
        self.document.color(index).map(|c| format!("#{}", c.hex().to_ascii_lowercase()))
    }

    /// The number the model draws a shape with in the fill cell `cell` when its own sheet holds none: the first of its fill style sheet, that sheet's parent and
    /// so on that holds one, ending at the root (style 0). `None` when no sheet in the chain does, or the chain is longer than [`MOST_STYLE_STEPS`] (a cycle).
    /// The index costs one step for each style sheet, once, and each sheet looked at one.
    pub(crate) fn number(&self, sheet: &diacraft_doc::Sheet, cell: &str, steps: &mut u64) -> Option<f64> {
        self.chain_number(sheet, cell, steps, |links| links.fill)
    }

    /// [`Fills::number`] for a cell of the line family (a line end's, the weight): found through the `LineStyle` link and the sheets above it.
    pub(crate) fn line_number(&self, sheet: &diacraft_doc::Sheet, cell: &str, steps: &mut u64) -> Option<f64> {
        self.chain_number(sheet, cell, steps, |links| links.line)
    }

    fn chain_number(
        &self,
        sheet: &diacraft_doc::Sheet,
        cell: &str,
        steps: &mut u64,
        link_of: fn(&diacraft_doc::Links) -> Option<u32>,
    ) -> Option<f64> {
        let index = self.by_id.get_or_init(|| {
            *steps = steps.saturating_add(self.document.styles.len() as u64);
            self.document.styles.iter().enumerate().map(|(at, style)| (style.id, at)).collect()
        });
        let number = |s: &diacraft_doc::Sheet| s.cell(cell).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number);
        let mut link = link_of(&sheet.links).unwrap_or(0);
        for _ in 0..MOST_STYLE_STEPS {
            *steps = steps.saturating_add(1);
            let style = index.get(&link).and_then(|at| self.document.styles.get(*at))?;
            if let Some(n) = number(&style.sheet) {
                return Some(n);
            }
            if link == 0 {
                return None;
            }
            link = link_of(&style.sheet.links).unwrap_or(0);
        }
        None
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/changes/compare/fills/tests.rs"]
mod tests;
