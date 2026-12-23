//! Dates for the schedule builders, all through `jiff` (AGENTS.md): a date as the serial a cell holds (whole days from 30 December 1899), weekdays,
//! months and the words a calendar shows in the languages DiaCraft offers.

use jiff::civil::{Date, Weekday};
use jiff::{Span, ToSpan};

/// The day a serial counts from.
const EPOCH: Date = Date::constant(1899, 12, 30);

/// The languages a calendar's words are in (M10 of Thumbnail month and Year: the reference lists 269, DiaCraft its own seven): their names as the Shape Data list holds
/// them, the months and the days of the week from Monday.
pub(crate) const LANGUAGES: [(&str, [&str; 12], [&str; 7]); 7] = [
    (
        "English",
        ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"],
        ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"],
    ),
    (
        "Deutsch",
        ["Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September", "Oktober", "November", "Dezember"],
        ["Montag", "Dienstag", "Mittwoch", "Donnerstag", "Freitag", "Samstag", "Sonntag"],
    ),
    (
        "Español",
        ["enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto", "septiembre", "octubre", "noviembre", "diciembre"],
        ["lunes", "martes", "miércoles", "jueves", "viernes", "sábado", "domingo"],
    ),
    (
        "Français",
        ["janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre"],
        ["lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi", "dimanche"],
    ),
    (
        "Italiano",
        ["gennaio", "febbraio", "marzo", "aprile", "maggio", "giugno", "luglio", "agosto", "settembre", "ottobre", "novembre", "dicembre"],
        ["lunedì", "martedì", "mercoledì", "giovedì", "venerdì", "sabato", "domenica"],
    ),
    (
        "Nederlands",
        ["januari", "februari", "maart", "april", "mei", "juni", "juli", "augustus", "september", "oktober", "november", "december"],
        ["maandag", "dinsdag", "woensdag", "donderdag", "vrijdag", "zaterdag", "zondag"],
    ),
    (
        "Português",
        ["janeiro", "fevereiro", "março", "abril", "maio", "junho", "julho", "agosto", "setembro", "outubro", "novembro", "dezembro"],
        ["segunda-feira", "terça-feira", "quarta-feira", "quinta-feira", "sexta-feira", "sábado", "domingo"],
    ),
];

/// The English names of the weekdays from Monday, as a Shape Data list holds them (`Begin week on`).
pub(crate) const WEEKDAY_ITEMS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];

/// The serial of `date`: whole days from [`EPOCH`].
pub(crate) fn serial(date: Date) -> f64 {
    // A span of days between two civil dates is whole days; jiff counts it.
    date.since(EPOCH).map_or(0.0, |span| f64::from(span.get_days()))
}

/// The date a serial falls on (the whole days of it); `None` past the years jiff holds or for a serial that is no number.
pub(crate) fn date_of(serial: f64) -> Option<Date> {
    if !serial.is_finite() || serial.abs() > 3.0e6 {
        return None;
    }
    // The cast is exact: the serial is held to a few million days above.
    #[expect(clippy::cast_possible_truncation, reason = "the serial is held to a few million days just above")]
    let days = serial.floor() as i64;
    add_days(EPOCH, days)
}

/// The date `days` after `date` (before it when negative); `None` past the calendar or when `days` is too large for a span.
pub fn add_days(date: Date, days: i64) -> Option<Date> {
    date.checked_add(Span::new().try_days(days).ok()?).ok()
}

/// The first day of the month `month` (1 to 12) of `year`; `None` for a month or a year the calendar does not have.
pub(crate) fn first_of(year: i32, month: u32) -> Option<Date> {
    Date::new(i16::try_from(year).ok()?, i8::try_from(month).ok()?, 1).ok()
}

/// How many days the month of `date` has.
pub(crate) fn days_in_month(date: Date) -> i8 {
    date.days_in_month()
}

/// The first day of the month after the month of `date`.
pub(crate) fn next_month(date: Date) -> Option<Date> {
    date.first_of_month().checked_add(1.month()).ok()
}

/// The date `months` months after the first day of the month of `date`.
pub(crate) fn add_months(date: Date, months: i64) -> Option<Date> {
    date.first_of_month().checked_add(months.months()).ok()
}

/// The date of `text` written `YYYY-MM-DD` (a time after it is left); `None` for anything else.
pub(crate) fn parse(text: &str) -> Option<Date> {
    let day = text.trim().split(['T', ' ']).next()?;
    Date::strptime("%Y-%m-%d", day).ok()
}

/// The date as `YYYY-MM-DD`.
pub(crate) fn iso(date: Date) -> String {
    date.strftime("%Y-%m-%d").to_string()
}

/// The day of the week of `date`, from 0 for Monday to 6 for Sunday.
pub(crate) fn weekday_index(date: Date) -> u8 {
    u8::try_from(date.weekday().to_monday_zero_offset()).unwrap_or(0)
}

/// The column of `date` in a week that begins on the day `first` (0 Monday to 6 Sunday), from 0.
pub(crate) fn column(date: Date, first: u8) -> u8 {
    (weekday_index(date) + 7 - first % 7) % 7
}

/// Whether `date` is a Saturday or a Sunday.
pub(crate) fn weekend(date: Date) -> bool {
    matches!(date.weekday(), Weekday::Saturday | Weekday::Sunday)
}

/// The first day of the week (0 Monday to 6 Sunday) that holds `date`, for weeks that begin on `first`.
pub(crate) fn week_start(date: Date, first: u8) -> Option<Date> {
    add_days(date, -i64::from(column(date, first)))
}

/// Today's date by the clock `now` gives (seconds since 1970, UTC); `None` with no clock.
pub(crate) fn today(now: Option<i64>) -> Option<Date> {
    let days = now?.div_euclid(86_400);
    add_days(Date::constant(1970, 1, 1), days)
}

/// The language named `name` (letter case aside), else English.
pub(crate) fn language(name: &str) -> usize {
    LANGUAGES.iter().position(|(known, ..)| known.eq_ignore_ascii_case(name.trim())).unwrap_or(0)
}

/// The name of the month of `date` in the language `lang`.
pub(crate) fn month_name(lang: usize, date: Date) -> &'static str {
    let (_, months, _) = LANGUAGES.get(lang).unwrap_or(&LANGUAGES[0]);
    months.get(usize::try_from(date.month() - 1).unwrap_or(0)).copied().unwrap_or("")
}

/// The name of the weekday `index` (0 Monday) in the language `lang`.
pub(crate) fn weekday_name(lang: usize, index: u8) -> &'static str {
    let (_, _, days) = LANGUAGES.get(lang).unwrap_or(&LANGUAGES[0]);
    days.get(usize::from(index % 7)).copied().unwrap_or("")
}

/// The first `n` characters of `word`: a heading's short form.
pub(crate) fn short(word: &str, n: usize) -> String {
    word.chars().take(n).collect()
}

/// The weekday (0 Monday) a list item or a number names: a name (English, letter case aside), or `User.BeginWeekOn`'s 1 for Sunday to 7 for Saturday.
pub(crate) fn weekday_named(text: &str) -> Option<u8> {
    let t = text.trim();
    if let Some(at) = WEEKDAY_ITEMS.iter().position(|d| d.eq_ignore_ascii_case(t)) {
        return u8::try_from(at).ok();
    }
    let n: u8 = t.parse().ok()?;
    // 1 is Sunday and 2 is Monday (S-R7: BeginWeekOn 2 is Monday by our reading).
    (1..=7).contains(&n).then(|| (n + 5) % 7)
}

/// `User.BeginWeekOn`'s number for the weekday `first` (0 Monday): 1 Sunday to 7 Saturday.
pub(crate) fn begin_week_on(first: u8) -> u8 {
    (first % 7 + 1) % 7 + 1
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/solutions/schedule/dates/tests.rs"]
mod tests;
