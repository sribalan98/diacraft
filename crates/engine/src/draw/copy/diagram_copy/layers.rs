//! A page's layers as draw.io's layer cells (M-OUT-LAYER): one for each `Layer` row, in order, a first one with no name for the shapes on no layer, and the
//! layer each shape is written on. Where the page's stacking needs it, a layer has further cells (`stacking.rs`).

pub(super) mod rows;
mod table_rows;

use std::collections::HashMap;

use diacraft_doc::{Document, Shape, SheetRef};
use diacraft_mxfile::write_file::Layer;

use super::stacking::PartCell;
use crate::draw::Problem;
use crate::draw::layers::{MemberBudget, read_layers, shape_layers_worked};
use crate::draw::read::Reader;
use crate::drawiofile::Written;
use crate::shown;
use table_rows::TableRows;

/// The layers of a page as the file writes them.
pub(super) struct Layers {
    /// The layer cells, in order; empty for a page with no `Layer` row.
    pub cells: Vec<Layer>,
    /// The place in `cells` of each `Layer` row, by its number.
    by_row: HashMap<u32, usize>,
    budget: MemberBudget,
}

impl Layers {
    /// The layers of page `page` whose top-level shapes are `tops`.
    pub(super) fn read(
        doc: &Document,
        reader: &Reader<'_>,
        page: u32,
        tops: &[(SheetRef, &Shape)],
        written: &mut Written,
        page_name: &str,
    ) -> Result<Layers, Problem> {
        let table = read_layers(doc, page)?;
        let mut budget = MemberBudget::default();
        let mut unnamed = false;
        if !table.is_empty() {
            let rows = TableRows::new(table.iter().map(|l| l.ix));
            for (sheet, shape) in tops {
                let list = shape_layers_worked(reader.worked(), || sheet.clone(), shape, &mut budget)?;
                if rows.names_none(&list) {
                    unnamed = true;
                    break;
                }
            }
        }
        let mut cells = Vec::new();
        let mut by_row = HashMap::new();
        let id = |n: usize| if n == 0 { "1".to_owned() } else { format!("L{}", n + 1) };
        if unnamed {
            cells.push(Layer { id: id(0), visible: true, ..Layer::default() });
        }
        for layer in &table {
            let at = cells.len();
            by_row.insert(layer.ix, at);
            // The settings the file has no place for, which a new layer does not have.
            let own = !layer.print || layer.active || !layer.snap || !layer.glue || layer.colour.is_some() || layer.transparency != 0.0;
            if own {
                let name = shown(&layer.name, 64);
                written.note("drawio_write_layer_settings", || format!("{page_name}: {name}"));
            }
            cells.push(Layer { id: id(at), name: layer.name.clone(), visible: layer.visible, locked: layer.lock, ..Layer::default() });
        }
        // A page of no `Layer` row has one layer, which the writer makes.
        Ok(Layers { cells, by_row, budget: MemberBudget::default() })
    }

    /// The place of the layer that the shape is written on, and whether it names several.
    pub(super) fn of(&mut self, reader: &Reader<'_>, sheet: &SheetRef, shape: &Shape) -> Result<(usize, bool), Problem> {
        if self.cells.is_empty() {
            return Ok((0, false));
        }
        let list = shape_layers_worked(reader.worked(), || sheet.clone(), shape, &mut self.budget)?;
        let mut places: Vec<usize> = list.iter().filter_map(|ix| self.by_row.get(ix).copied()).collect();
        places.sort_unstable();
        let first = places.first().copied().unwrap_or(0);
        Ok((first, places.len() > 1))
    }

    /// Puts the layer cells as `stacked` orders them: a layer's first cell as it was, and each part of it a plain cell with the same name and settings, `_2`, `_3` and so on
    /// after its id.
    pub(super) fn stack(&mut self, stacked: &[PartCell]) {
        let held = std::mem::take(&mut self.cells);
        self.cells = stacked
            .iter()
            .filter_map(|cell| {
                let layer = held.get(cell.layer)?;
                if cell.part == 1 {
                    return Some(layer.clone());
                }
                let id = format!("{}_{}", layer.id, cell.part);
                Some(Layer { id, name: layer.name.clone(), visible: layer.visible, locked: layer.locked, ..Layer::default() })
            })
            .collect();
    }

    /// The cell id a top-level shape on the layer cell at `place` has for its parent.
    pub(super) fn parent(&self, place: usize) -> String {
        self.cells.get(place).map_or_else(|| "1".to_owned(), |l| l.id.clone())
    }
}
