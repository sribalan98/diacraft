//! What a layout places: the x of a date in the timescale, from the frame's left.

use super::{COLUMNS, Chart, HEADER, ROW, days_between};
use jiff::civil::Date;

/// A primary scale cell: 6.3291 mm (the frame's `User.Scalar`).
const CELL: f64 = 6.3291 / 25.4;

/// What a layout places: the x of a date in the timescale, from the frame's left.
pub(super) struct Layout {
    pub(super) start: Date,
    per_day: f64,
    scale_left: f64,
    pub(super) scale_width: f64,
    pub(super) height: f64,
}

impl Layout {
    /// A primary unit is one cell wide: a day is a cell over the days in the unit.
    #[expect(clippy::cast_precision_loss, reason = "days are within jiff's years and tasks held to MAX_TASKS, exact in f64")]
    pub(super) fn of(chart: &Chart) -> Layout {
        let span = days_between(chart.options.start, chart.options.end).max(1) as f64;
        let per_day = CELL / chart.options.primary.days();
        Layout {
            start: chart.options.start,
            per_day,
            scale_left: data_width(),
            scale_width: span * per_day,
            height: HEADER + ROW * chart.tasks.len() as f64,
        }
    }

    /// The x of the start of `date`, from the frame's left.
    #[expect(clippy::cast_precision_loss, reason = "a date span is within jiff's years, exact in f64")]
    pub(super) fn x(&self, date: Date) -> f64 {
        self.scale_left + days_between(self.start, date) as f64 * self.per_day
    }

    pub(super) fn width(&self) -> f64 {
        self.scale_left + self.scale_width
    }

    /// The y of the middle of the row of task `k`, from the frame's top (downwards).
    #[expect(clippy::cast_precision_loss, reason = "a task row index is held to MAX_TASKS, exact in f64")]
    pub(super) fn row_y(k: usize) -> f64 {
        HEADER + ROW * (k as f64 + 0.5)
    }
}

fn data_width() -> f64 {
    COLUMNS.iter().map(|(_, w)| w).sum()
}
