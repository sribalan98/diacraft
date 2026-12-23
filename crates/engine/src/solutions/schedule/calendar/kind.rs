//! The kinds of calendar the masters build.

/// The kinds of calendar the masters build.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Month,
    Week,
    MultipleWeek,
    Day,
    Thumbnail,
    Year,
    Appointment,
    Event,
}

impl Kind {
    /// The kind of the master `id`; `None` for a master that builds nothing.
    pub(crate) fn of(id: &str) -> Option<Kind> {
        Some(match id {
            "calendar.month" => Kind::Month,
            "calendar.week" => Kind::Week,
            "calendar.multiple-week" => Kind::MultipleWeek,
            "calendar.day" => Kind::Day,
            "calendar.thumbnail-month" => Kind::Thumbnail,
            "calendar.year" => Kind::Year,
            "calendar.appointment" => Kind::Appointment,
            "calendar.multi-day-event" => Kind::Event,
            _ => return None,
        })
    }
}
