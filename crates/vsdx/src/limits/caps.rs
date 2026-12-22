//! The caps in force, with the document model's as the ceiling of the five it owns.

use diacraft_doc::{MAX_MASTERS, MAX_PAGES, MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, MAX_STYLES};

use super::Limits;

/// The caps in force, with the document model's as the ceiling of the five it owns.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Caps {
    pub pages: usize,
    pub styles: usize,
    pub masters: usize,
    pub shapes_per_part: usize,
    pub shape_depth: usize,
    pub shapes: usize,
}

impl Caps {
    pub(crate) fn of(limits: &Limits) -> Caps {
        Caps {
            pages: limits.max_pages.min(MAX_PAGES),
            styles: limits.max_styles.min(MAX_STYLES),
            masters: limits.max_masters.min(MAX_MASTERS),
            shapes_per_part: limits.max_shapes_per_part.min(MAX_SHAPES_PER_PAGE),
            shape_depth: limits.max_shape_depth.min(MAX_SHAPE_DEPTH),
            shapes: limits.max_shapes,
        }
    }

    /// The budgets the sheet codec takes: the cells, the items and the formula nodes of the document (`diacraft-sheetxml` charges them).
    pub(crate) fn sheets(limits: &Limits) -> diacraft_sheetxml::Caps {
        diacraft_sheetxml::Caps { cells: limits.max_cells, items: limits.max_items, formula_nodes: limits.max_formula_nodes }
    }
}
