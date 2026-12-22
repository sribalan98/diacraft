//! The time scales of a timeline, with the codes `User.TimeScale` holds (ours; the masters' M12 read 5 for months).

use super::super::dates;
use jiff::civil::Date;

/// The time scales of a timeline, with the codes `User.TimeScale` holds (ours; the masters' M12 read 5 for months).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scale {
    Days,
    Weeks,
    Months,
    Quarters,
    Years,
}

impl Scale {
    pub const ALL: [Scale; 5] = [Scale::Days, Scale::Weeks, Scale::Months, Scale::Quarters, Scale::Years];

    pub fn code(self) -> u8 {
        match self {
            Scale::Days => 3,
            Scale::Weeks => 4,
            Scale::Months => 5,
            Scale::Quarters => 6,
            Scale::Years => 7,
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Scale::Days => "days",
            Scale::Weeks => "weeks",
            Scale::Months => "months",
            Scale::Quarters => "quarters",
            Scale::Years => "years",
        }
    }

    pub fn of_word(word: &str) -> Option<Scale> {
        Scale::ALL.into_iter().find(|s| s.word().eq_ignore_ascii_case(word.trim()))
    }

    pub(super) fn of_code(n: f64) -> Option<Scale> {
        Scale::ALL.into_iter().find(|s| (f64::from(s.code()) - n).abs() < 0.5)
    }

    /// The first day of the first unit after `date`, for weeks that begin on `first` and a fiscal year that begins in the month `fiscal`.
    pub(super) fn next(self, date: Date, first: u8, fiscal: u32) -> Option<Date> {
        match self {
            Scale::Days => dates::add_days(date, 1),
            Scale::Weeks => dates::week_start(date, first).and_then(|d| dates::add_days(d, 7)),
            Scale::Months => dates::next_month(date),
            Scale::Quarters | Scale::Years => {
                let step = if self == Scale::Quarters { 3 } else { 12 };
                let mut at = dates::first_of(i32::from(date.year()) - 1, fiscal.clamp(1, 12))?;
                while at <= date {
                    at = dates::add_months(at, step)?;
                }
                Some(at)
            }
        }
    }
}
