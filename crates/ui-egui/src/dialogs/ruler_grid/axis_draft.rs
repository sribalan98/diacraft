//! One axis of the dialog: what each field holds.

use diacraft_engine::draw::ruler_grid::{self, GridKind, LengthField, Subdivisions};
use diacraft_units::Unit;
use serde_json::{Value, json};

use crate::panes::measure::length_text;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct AxisDraft {
    pub(super) grid: GridKind,
    pub(super) min_spacing: String,
    pub(super) grid_origin: String,
    pub(super) subdivisions: Subdivisions,
    pub(super) ruler_zero: String,
}

impl AxisDraft {
    pub(super) fn of(a: &ruler_grid::AxisSettings, unit: Unit) -> AxisDraft {
        AxisDraft {
            grid: a.grid,
            min_spacing: length_text(a.min_spacing, unit),
            grid_origin: length_text(a.grid_origin, unit),
            subdivisions: a.subdivisions,
            ruler_zero: length_text(a.ruler_zero, unit),
        }
    }

    pub(super) fn json(&self) -> Value {
        json!({
            "grid": self.grid.word(),
            "min_spacing": self.min_spacing,
            "grid_origin": self.grid_origin,
            "subdivisions": self.subdivisions.word(),
            "ruler_zero": self.ruler_zero,
        })
    }

    pub(super) fn text(&self, field: LengthField) -> &str {
        match field {
            LengthField::MinSpacing => &self.min_spacing,
            LengthField::GridOrigin => &self.grid_origin,
            LengthField::RulerZero => &self.ruler_zero,
        }
    }
}
