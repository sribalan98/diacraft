//! Layers (S-R34).
//!
//! A page with one layer (all but 36 of the census's 2,468 pages) gets no `Layer` row and its shapes no `LayerMember`, unless the layer's wrapper holds data (`rows.rs`). A page with more gets one `Layer` row for each layer, in order,
//! with `Name` the layer's `value` (an empty one is `Layer N` for its place from 1), made unique as a page's name is, `Visible` 0 when the layer cell has `visible="0"`, `Lock` 1 when
//! its style has `locked=1`, and `Print` as `Visible`; every shape on the page, a group's members too, then names its layer's row in its `LayerMember`. The page's shapes are written
//! layer by layer, so the first layer's are first: the model's layers do not order drawing, and draw.io draws a later layer over an earlier one.
//!
//! **Several cells of one layer are one row.** A layer cell is a part of an earlier one when its id is that cell's id and `_N` for N of 2 or more, its name, its visibility and its lock
//! are that cell's, and it has no wrapper. A part gets no row, and its shapes name the earlier cell's: a save makes such parts to keep a page's stacking.
//!
//! **The five names an OpenDocument drawing reserves** (`layout`, `background`, `backgroundobjects`, `controls`, `measurelines`) are taken before any layer is named: a layer of one of
//! them would be lost in a save in that format, which reads them as no layer. The mapping spec does not say so; it is the rule the model's own layers keep.

pub(in crate::model) mod rows;

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Cell, MAX_NAME_CHARS, MAX_ROWS_PER_SECTION, Row, Section};

use super::pages::Names;
use crate::error::DrawioError;
use crate::model::Builder;
use crate::model::passes::cost;
use crate::read::cells::{Cell as FileCell, CellId, Graph};
use crate::report::{Reading, Unit};
use crate::style::{CellKind, Key};
use rows::holds_rows;

/// The names an OpenDocument drawing reserves for its own layers.
const RESERVED: [&str; 5] = ["layout", "background", "backgroundobjects", "controls", "measurelines"];

/// The layer cells of a page as rows.
pub(in crate::model) struct LayerRows {
    /// The layer cells that are no part of an earlier one, in order: one for each row.
    pub(in crate::model) firsts: Vec<CellId>,
    /// The row of each layer cell, in the order of the cells.
    pub(in crate::model) of_cells: Vec<u32>,
}

/// What the layers of a page came to.
pub(in crate::model) struct Plan {
    /// A sole layer has no row. When it is hidden, its shapes carry that visibility themselves.
    pub(in crate::model) hidden_sole_layer: bool,
    /// The `Layer` section, when the page has more than one layer.
    pub(in crate::model) section: Option<Arc<Section>>,
    /// What the section and its rows were charged as they were made: the page's sheet holds them, and its charge leaves them out.
    pub(in crate::model) charged: usize,
}

impl Builder {
    /// Which row each layer cell of the page is: a part of an earlier cell has that cell's row, and any other cell the next one.
    pub(in crate::model) fn layer_rows(&mut self, reading: &mut Reading<'_>, graph: &Graph) -> Result<LayerRows, DrawioError> {
        let mut rows = LayerRows { firsts: Vec::new(), of_cells: Vec::new() };
        let mut seen: HashMap<&str, u32> = HashMap::new();
        for id in graph.layers() {
            let cell = graph.cell(*id);
            let mut held = cell.and_then(|cell| whole_id(&cell.id)).and_then(|whole| seen.get(whole).copied());
            if let (Some(row), Some(part)) = (held, cell) {
                let first = rows.firsts.get(row as usize).and_then(|first| graph.cell(*first));
                if !self.is_part(reading, part, first)? {
                    held = None;
                }
            }
            let row = held.unwrap_or_else(|| {
                rows.firsts.push(*id);
                u32::try_from(rows.firsts.len() - 1).unwrap_or(u32::MAX)
            });
            rows.of_cells.push(row);
            if let Some(cell) = cell {
                seen.entry(&cell.id).or_insert(row);
            }
        }
        Ok(rows)
    }

    /// Whether `part` has the name, the visibility and the lock of `first` and no wrapper.
    fn is_part(&mut self, reading: &mut Reading<'_>, part: &FileCell, first: Option<&FileCell>) -> Result<bool, DrawioError> {
        let Some(first) = first else { return Ok(false) };
        let alike = part.user.is_none() && part.label.as_deref().unwrap_or_default() == first.label.as_deref().unwrap_or_default();
        if !alike || part.visible != first.visible {
            return Ok(false);
        }
        let lock = self.styles.resolve(Some(&part.style), CellKind::Shape, reading)?.flag(Key::Locked);
        Ok(lock == self.styles.resolve(Some(&first.style), CellKind::Shape, reading)?.flag(Key::Locked))
    }

    /// The layers of a page: a `Layer` section of a row for each when there are two or more, or when the only one holds data. Each row is charged to the model before it is kept.
    pub(in crate::model) fn plan_layers(&mut self, reading: &mut Reading<'_>, graph: &Graph, layers: &[CellId]) -> Result<Plan, DrawioError> {
        let only_with_data =
            layers.len() == 1 && layers.first().and_then(|id| graph.cell(*id)).and_then(|c| c.user.as_deref()).is_some_and(holds_rows);
        if layers.len() <= 1 && !only_with_data {
            let hidden_sole_layer = layers.first().and_then(|id| graph.cell(*id)).is_some_and(|cell| !cell.visible);
            return Ok(Plan { hidden_sole_layer, section: None, charged: 0 });
        }
        if layers.len() > MAX_ROWS_PER_SECTION {
            return Err(DrawioError::too_complex(format!(
                "The page \"{}\" has {} layers, more than the {MAX_ROWS_PER_SECTION} that DiaCraft reads.",
                crate::error::shown(&self.label, crate::report::NAME_CHARS),
                layers.len()
            )));
        }
        let mut names = Names::with_taken(&RESERVED);
        let mut section = Section::new("Layer", None);
        section.rows.reserve(layers.len());
        let mut charged = 0usize;
        for (ix, id) in layers.iter().enumerate() {
            reading.charge(Unit::ModelCells, 1)?;
            let Some(cell) = graph.cell(*id) else { continue };
            let style = self.styles.resolve(Some(&cell.style), CellKind::Shape, reading)?;
            let name = names.unique(layer_name(cell.label.as_deref(), ix + 1), reading)?;
            let on = |yes: bool| Cell::number(if yes { 1.0 } else { 0.0 });
            let layer = Row::indexed(
                u32::try_from(ix).unwrap_or(u32::MAX),
                None,
                vec![
                    ("Name", Cell::text_constant(&name)),
                    ("NameUniv", Cell::text_constant(&name)),
                    ("Visible", on(cell.visible)),
                    ("Print", on(cell.visible)),
                    ("Lock", on(style.flag(Key::Locked))),
                ],
            );
            let (bytes, items) = cost::row(&layer);
            reading.charge(Unit::ModelItems, u64::try_from(items).unwrap_or(u64::MAX))?;
            self.tally.charge(bytes)?;
            charged = charged.saturating_add(bytes);
            section.rows.push(layer);
        }
        let own = cost::section(section.rows.capacity());
        self.tally.charge(own)?;
        Ok(Plan { hidden_sole_layer: false, section: Some(Arc::new(section)), charged: charged.saturating_add(own) })
    }
}

/// The id that the id of a part is made from: `id` less `_` and a number of 2 or more with no leading zero.
fn whole_id(id: &str) -> Option<&str> {
    let (whole, number) = id.rsplit_once('_')?;
    let digits = !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit());
    (digits && !number.starts_with('0') && number != "1").then_some(whole)
}

/// The name a layer is given before it is made unique: its `value` with the white space at its ends taken off and a control character made a space, cut to the model's 255
/// characters, or `Layer N` for its place N counting from 1 when it has none.
pub(in crate::model) fn layer_name(value: Option<&str>, position: usize) -> String {
    let cut: String = value.unwrap_or_default().chars().map(|c| if c.is_control() { ' ' } else { c }).take(MAX_NAME_CHARS).collect();
    let trimmed = cut.trim();
    if trimmed.is_empty() { format!("Layer {position}") } else { trimmed.to_owned() }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/mxfile/src/model/drawing/layers/tests.rs"]
mod tests;
