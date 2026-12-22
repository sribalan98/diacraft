//! What a call changes on one axis; `None` leaves a field as it is.

use super::{GridKind, Subdivisions};

/// What a call changes on one axis; `None` leaves a field as it is. Lengths are drawing inches.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AxisChange {
    pub grid: Option<GridKind>,
    pub min_spacing: Option<f64>,
    pub grid_origin: Option<f64>,
    pub subdivisions: Option<Subdivisions>,
    pub ruler_zero: Option<f64>,
}

impl AxisChange {
    pub fn is_empty(&self) -> bool {
        *self == AxisChange::default()
    }
}
