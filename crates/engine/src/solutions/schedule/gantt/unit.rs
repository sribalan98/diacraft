//! The units a timescale counts in, with the codes the frame's `User.PriScaleUnitsType` and `User.SecScaleUnitsType` hold (ours, after the frame's M12: 3 days, 5 weeks).

use super::super::dates;
use jiff::civil::Date;

/// The units a timescale counts in, with the codes the frame's `User.PriScaleUnitsType` and `User.SecScaleUnitsType` hold (ours, after the frame's M12: 3 days, 5 weeks).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Days,
    Weeks,
    Months,
    Years,
}

impl Unit {
    pub fn code(self) -> u8 {
        match self {
            Unit::Days => 3,
            Unit::Weeks => 5,
            Unit::Months => 6,
            Unit::Years => 8,
        }
    }

    pub fn of_code(code: f64) -> Option<Unit> {
        [Unit::Days, Unit::Weeks, Unit::Months, Unit::Years].into_iter().find(|u| (f64::from(u.code()) - code).abs() < 0.5)
    }

    pub fn word(self) -> &'static str {
        match self {
            Unit::Days => "days",
            Unit::Weeks => "weeks",
            Unit::Months => "months",
            Unit::Years => "years",
        }
    }

    pub fn of_word(word: &str) -> Option<Unit> {
        [Unit::Days, Unit::Weeks, Unit::Months, Unit::Years].into_iter().find(|u| u.word().eq_ignore_ascii_case(word.trim()))
    }

    /// The first day of the unit that holds `date`.
    pub(super) fn start_of(self, date: Date) -> Date {
        match self {
            Unit::Days => date,
            Unit::Weeks => dates::week_start(date, 0).unwrap_or(date),
            Unit::Months => date.first_of_month(),
            Unit::Years => date.first_of_year(),
        }
    }

    /// The first day of the next unit after the one that begins on `date`.
    pub(super) fn next(self, date: Date) -> Option<Date> {
        match self {
            Unit::Days => dates::add_days(date, 1),
            Unit::Weeks => dates::add_days(date, 7),
            Unit::Months => dates::next_month(date),
            Unit::Years => dates::add_months(date, 12),
        }
    }

    /// Its length in days, as a timescale lays it out.
    pub(super) fn days(self) -> f64 {
        match self {
            Unit::Days => 1.0,
            Unit::Weeks => 7.0,
            Unit::Months => 30.4375,
            Unit::Years => 365.25,
        }
    }
}
