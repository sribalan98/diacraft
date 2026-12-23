//! What the fields hold.

use diacraft_units::Unit;

use crate::panes::measure::length_text;

/// How many rows and how many columns the dialog opens with.
const START_ROWS: &str = "2";
const START_COLUMNS: &str = "3";

/// The spacing the rows open with, in drawing inches: half an inch, or 10 mm on a metric page.
const START_ROW_SPACING_US: f64 = 0.5;
const START_ROW_SPACING_METRIC: f64 = 10.0 / 25.4;

/// The spacing the columns open with, in drawing inches: an inch, or 25 mm on a metric page.
const START_COLUMN_SPACING_US: f64 = 1.0;
const START_COLUMN_SPACING_METRIC: f64 = 25.0 / 25.4;

/// What the fields hold.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Draft {
    pub(super) rows: String,
    pub(super) columns: String,
    pub(super) row_spacing: String,
    pub(super) column_spacing: String,
    /// Between shape edges, else between shape centers.
    pub(super) edges: bool,
    pub(super) match_rotation: bool,
}

impl Draft {
    /// What the dialog opens with, the spacings in `unit` (`metric`: on a metric page).
    pub(super) fn starting(unit: Unit, metric: bool) -> Self {
        let spacing = |us: f64, metric_value: f64| length_text(if metric { metric_value } else { us }, unit);
        Self {
            rows: START_ROWS.to_owned(),
            columns: START_COLUMNS.to_owned(),
            row_spacing: spacing(START_ROW_SPACING_US, START_ROW_SPACING_METRIC),
            column_spacing: spacing(START_COLUMN_SPACING_US, START_COLUMN_SPACING_METRIC),
            edges: false,
            match_rotation: false,
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/features/array/draft/tests.rs"]
mod tests;
