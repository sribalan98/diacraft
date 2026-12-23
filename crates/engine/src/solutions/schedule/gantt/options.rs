//! The chart's options (the frame's `User` rows) as a call or the dialog gives them.

use super::super::dates;
use super::Unit;
use jiff::civil::Date;

/// The chart's options (the frame's `User` rows) as a call or the dialog gives them.
#[derive(Clone, Debug, PartialEq)]
pub struct Options {
    pub start: Date,
    pub end: Date,
    /// Monday to Sunday.
    pub working: [bool; 7],
    pub day_start: f64,
    pub day_end: f64,
    pub primary: Unit,
    pub secondary: Unit,
    /// The unit a duration is written in (days or weeks).
    pub duration: Unit,
}

impl Options {
    /// The defaults (the frame's M12): working days Monday to Friday, 8 to 16 hours, from `today` to two weeks on, in days and weeks.
    pub fn defaults(today: Date) -> Options {
        Options {
            start: today,
            end: dates::add_days(today, 14).unwrap_or(today),
            working: [true, true, true, true, true, false, false],
            day_start: 8.0,
            day_end: 16.0,
            primary: Unit::Days,
            secondary: Unit::Weeks,
            duration: Unit::Days,
        }
    }
}
