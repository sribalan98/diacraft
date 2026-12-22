//! The cells of one page, repaired into a tree.

use std::collections::HashMap;

use super::{Cell, CellId};
use crate::read::geom::Pt;

/// The cells of one page, repaired into a tree.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Graph {
    /// Every cell, in document order.
    pub cells: Vec<Cell>,
    /// The page's root cell, if it has one.
    pub root: Option<CellId>,
    pub(super) child_start: Vec<u32>,
    pub(super) child_list: Vec<CellId>,
    pub(super) ids: HashMap<String, CellId>,
}

impl Graph {
    /// The number of cells, the ones left out included.
    pub fn len(&self) -> usize {
        self.cells.len()
    }

    /// Whether the page has no cell.
    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    /// The cell `id` names.
    pub fn cell(&self, id: CellId) -> Option<&Cell> {
        self.cells.get(id.index())
    }

    /// Every cell, in document order, as its id and the cell.
    pub fn iter(&self) -> impl Iterator<Item = (CellId, &Cell)> {
        self.cells.iter().enumerate().filter_map(|(i, c)| CellId::at(i).map(|id| (id, c)))
    }

    /// The children of a cell in drawing order: the file's order, then the cells moved into the first layer by and the depth cap, in document order. A later cell is drawn
    /// over the earlier ones.
    pub fn children(&self, id: CellId) -> &[CellId] {
        let i = id.index();
        let (Some(&from), Some(&to)) = (self.child_start.get(i), self.child_start.get(i + 1)) else { return &[] };
        self.child_list.get(from as usize..to as usize).unwrap_or(&[])
    }

    /// The layers, in order: the children of the root.
    pub fn layers(&self) -> &[CellId] {
        self.root.map_or(&[], |root| self.children(root))
    }

    /// The cell whose id is `id`: the first cell that has it as the file wrote it (references to a repeated id mean this one), or the cell that was given it.
    pub fn by_id(&self, id: &str) -> Option<CellId> {
        self.ids.get(id).copied()
    }

    /// `p`, a point in the coordinates of the cell's geometry (a waypoint, an end), as a point on the page: the cell's `frame` plus `p`.
    pub fn page_point(&self, id: CellId, p: Pt) -> Option<Pt> {
        let cell = self.cell(id)?;
        Some(Pt { x: cell.frame.x + p.x, y: cell.frame.y + p.y })
    }
}
