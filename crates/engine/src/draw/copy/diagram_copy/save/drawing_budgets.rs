//! The drawing's budgets of rows for one write: the most `Geometry`, `Connection` and `Prop` rows the write may read in all.

use super::super::outline;

/// The drawing's budgets of rows for one write: the most `Geometry`, `Connection` and `Prop` rows
/// the write may read in all.
#[doc(hidden)]
#[derive(Clone, Copy, Debug)]
pub struct DrawingBudgets {
    pub geometry: usize,
    pub points: usize,
    pub data: usize,
}

impl Default for DrawingBudgets {
    fn default() -> DrawingBudgets {
        DrawingBudgets { geometry: outline::DRAWING_ROWS, points: outline::DRAWING_POINT_ROWS, data: outline::DRAWING_DATA_ROWS }
    }
}
