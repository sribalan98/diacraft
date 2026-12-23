//! The calendar command (`calendar.configure`, S-R7): a calendar's period, first weekday, weekend shading, title and language, and the cells they make, built as the
//! calendar group's members in one undo step; an appointment's and a multi-day event's dates, and their place on a calendar's days.
//!
//! * Our rule: Month, Week, Multiple week and Day build their grid from a month and a year, a range of dates or one date; Thumbnail month and Year from a month, a year, a first
//!   weekday and a language. The members are a title band (when `User.TitleVisible` is 1), a heading for each weekday and **one cell for each day of the period**, which shows its day number
//!   and holds its date (`User.CalDay`, a serial). A day of a Saturday or a Sunday is tinted when `User.ShadeWeekends` is 1. Configure builds again from what the shape holds and what the call
//!   changes; the members a build made before are replaced.
//! * Our rule: a range holds at most [`MAX_DAYS`] days; a longer one is refused in words and nothing is written.
//! * Our rule: an appointment or a multi-day event dropped on a day of a calendar takes that day for its date (`Prop.Date`, or `Prop.StartDate` and `Prop.EndDate`), and a
//!   multi-day event as wide as the days it spans there; one dropped anywhere else takes today's date.

mod kind;

pub(crate) use kind::Kind;

use std::sync::Arc;

use diacraft_doc::{Document, Owner, Shape, ShapeRef};
use jiff::civil::Date;

use super::dates::{self, LANGUAGES};
use super::parts::{self, Cellbox, Writes, prop, user};
use crate::draw::{self, Problem};

/// The most days a calendar's range holds: a year and a week.
const MAX_DAYS: i64 = 371;

/// What a call asks: each `None` keeps what the shape holds (or the default of a new one).
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Request {
    pub month: Option<u32>,
    pub year: Option<i32>,
    pub start: Option<Date>,
    pub end: Option<Date>,
    pub date: Option<Date>,
    /// The first day of the week, 0 Monday to 6 Sunday.
    pub first: Option<u8>,
    pub shade_weekends: Option<bool>,
    pub title: Option<bool>,
    pub language: Option<String>,
    pub subject: Option<String>,
    pub location: Option<String>,
    /// A time of day as minutes from midnight.
    pub start_time: Option<u32>,
    pub end_time: Option<u32>,
}

/// What a build made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Built {
    pub kind: &'static str,
    /// How many day cells.
    pub days: usize,
    /// The first and the last day, `YYYY-MM-DD`.
    pub first: String,
    pub last: String,
}

/// What a calendar holds now: its settings and its period.
struct Settings {
    first: u8,
    shade: bool,
    title: bool,
    lang: usize,
    start: Date,
    end: Date,
}

impl Request {
    /// The period a calendar dropped today is built for: this month, this year, the week that holds today (from Monday) or today.
    pub(crate) fn of_today(kind: Kind, today: Date) -> Request {
        let month = u32::try_from(today.month()).ok();
        let year = Some(i32::from(today.year()));
        match kind {
            Kind::Month | Kind::Thumbnail => Request { month, year, ..Request::default() },
            Kind::Year => Request { year, ..Request::default() },
            Kind::Week | Kind::MultipleWeek => Request { start: dates::week_start(today, 0), ..Request::default() },
            _ => Request { date: Some(today), ..Request::default() },
        }
    }
}

/// Builds the calendar or the event `id` of `page`, a shape of the master kind `kind`, from what it holds and `ask`; `today` is the default date.
pub(crate) fn configure(doc: &mut Document, page: u32, id: u32, kind: Kind, ask: &Request, today: Date) -> Result<Built, Problem> {
    match kind {
        Kind::Appointment | Kind::Event => event(doc, page, id, kind, ask, today),
        _ => calendar(doc, page, id, kind, ask, today),
    }
}

/// The number a `User` row of the calendar holds.
fn user_number(doc: &Document, page: u32, id: u32, row: &str) -> Option<f64> {
    parts::number_of(doc, page, id, &user(row))
}

/// The text a Shape Data row of the calendar holds.
fn prop_text(doc: &Document, page: u32, id: u32, row: &str) -> Option<String> {
    parts::text_of(doc, page, id, &prop(row)).map(|(text, _)| text)
}

/// The month and year the shape holds (`Prop.Month` "02-February", `Prop.Year`), where it holds a built period.
fn held_month(doc: &Document, page: u32, id: u32) -> Option<Date> {
    let month: u32 = prop_text(doc, page, id, "Month")?.get(..2)?.parse().ok()?;
    let year = parts::number_of(doc, page, id, &prop("Year"))?;
    #[expect(clippy::cast_possible_truncation, reason = "a year the list holds is a whole number of four digits, checked by the calendar just after")]
    dates::first_of(year as i32, month)
}

/// The settings of the calendar: the call's, else what the shape holds, else the defaults.
fn settings_asked(doc: &Document, page: u32, id: u32, kind: Kind, ask: &Request, today: Date) -> Result<Settings, Problem> {
    let thumb = matches!(kind, Kind::Thumbnail | Kind::Year);
    let held_first = if thumb {
        prop_text(doc, page, id, "BeginWeekOn").and_then(|t| dates::weekday_named(&t))
    } else {
        user_number(doc, page, id, "BeginWeekOn").and_then(|n| dates::weekday_named(&n.to_string()))
    };
    let first = ask.first.or(held_first).unwrap_or(0) % 7;
    let shade = ask.shade_weekends.unwrap_or_else(|| user_number(doc, page, id, "ShadeWeekends").is_none_or(|n| n != 0.0));
    let title = ask.title.unwrap_or_else(|| user_number(doc, page, id, "TitleVisible").is_none_or(|n| n != 0.0));
    let lang = dates::language(ask.language.as_deref().or(prop_text(doc, page, id, "Language").as_deref()).unwrap_or("English"));
    let (start, end) = period(doc, page, id, kind, ask, today)?;
    let days = end.since(start).map_or(i64::MAX, |span| i64::from(span.get_days())) + 1;
    if days > MAX_DAYS {
        return Err(Problem::bad(format!("a calendar holds at most {MAX_DAYS} days, and {days} were asked")));
    }
    if days < 1 {
        return Err(Problem::bad("the end date comes before the start date"));
    }
    Ok(Settings { first, shade, title, lang, start, end })
}

/// The first and the last day of the calendar's period.
fn period(doc: &Document, page: u32, id: u32, kind: Kind, ask: &Request, today: Date) -> Result<(Date, Date), Problem> {
    let month_of = |held: Option<Date>| -> Result<Date, Problem> {
        let base = held.unwrap_or_else(|| today.first_of_month());
        let year = ask.year.unwrap_or_else(|| i32::from(base.year()));
        let month = ask.month.unwrap_or_else(|| u32::try_from(base.month()).unwrap_or(1));
        dates::first_of(year, month)
            .ok_or_else(|| Problem::bad(format!("{year}-{month} is no month of the calendar (a month is 1 to 12, a year 1 to 9999)")))
    };
    let held_date = |row: &str| parts::number_of(doc, page, id, &prop(row)).filter(|n| *n > 1.0).and_then(dates::date_of);
    match kind {
        Kind::Month | Kind::Thumbnail => {
            let first = month_of(held_month(doc, page, id))?;
            let last =
                dates::add_days(first, i64::from(dates::days_in_month(first)) - 1).ok_or_else(|| Problem::bad("the month is past the calendar"))?;
            Ok((first, last))
        }
        Kind::Year => {
            let held = parts::number_of(doc, page, id, &prop("Year")).filter(|n| *n >= 1.0);
            #[expect(clippy::cast_possible_truncation, reason = "a year the shape holds is a whole number, checked by the calendar just after")]
            let year = ask.year.or(held.map(|n| n as i32)).unwrap_or_else(|| i32::from(today.year()));
            let first = dates::first_of(year, 1).ok_or_else(|| Problem::bad(format!("{year} is no year of the calendar (1 to 9999)")))?;
            let last = dates::first_of(year, 12).and_then(|d| dates::add_days(d, 30)).ok_or_else(|| Problem::bad("the year is past the calendar"))?;
            Ok((first, last))
        }
        Kind::Day => {
            let day = ask.date.or_else(|| held_date("Date")).unwrap_or(today);
            Ok((day, day))
        }
        _ => {
            let start = ask.start.or_else(|| held_date("StartDate")).unwrap_or_else(|| dates::week_start(today, 0).unwrap_or(today));
            let span = if kind == Kind::Week { 6 } else { 13 };
            // A start given alone keeps the end held when that is after it.
            let end = ask.end.or_else(|| held_date("EndDate").filter(|held| ask.start.is_none() || *held > start));
            let end = match end {
                Some(end) if kind != Kind::Week => end,
                _ => dates::add_days(start, span).ok_or_else(|| Problem::bad("the week is past the calendar"))?,
            };
            Ok((start, end))
        }
    }
}

/// The colour of a day: tinted on a weekend when the calendar shades weekends.
fn day_fill(day: Date, shade: bool) -> String {
    if shade && dates::weekend(day) { "#E4EBF3".to_owned() } else { "#FFFFFF".to_owned() }
}

/// Builds a calendar of the kinds that hold days.
fn calendar(doc: &mut Document, page: u32, id: u32, kind: Kind, ask: &Request, today: Date) -> Result<Built, Problem> {
    let set = settings_asked(doc, page, id, kind, ask, today)?;
    let size = (parts::frame_number(doc, page, id, "Width").unwrap_or(1.0), parts::frame_number(doc, page, id, "Height").unwrap_or(1.0));
    let mut next = parts::highest(doc, page, 0);
    let mut spent = false;
    let mut take = || match next.checked_add(1) {
        Some(id) => {
            next = id;
            id
        }
        None => {
            spent = true;
            u32::MAX
        }
    };
    let (members, days) = match kind {
        Kind::Year => year_members(&set, size, &mut take),
        Kind::Day => day_members(&set, size, &mut take),
        Kind::Week | Kind::MultipleWeek => range_members(&set, size, kind == Kind::Week, &mut take),
        _ => month_members(&set, size, kind == Kind::Thumbnail, (0.0, 0.0), &mut take),
    };
    if spent {
        return Err(Problem::failed("no shape ids are left on the page"));
    }
    parts::replace_members(doc, page, id, members)?;
    write_settings(doc, page, id, kind, &set)?;
    let name = match kind {
        Kind::Month => "month",
        Kind::Week => "week",
        Kind::MultipleWeek => "multiple_week",
        Kind::Day => "day",
        Kind::Thumbnail => "thumbnail_month",
        _ => "year",
    };
    Ok(Built { kind: name, days, first: dates::iso(set.start), last: dates::iso(set.end) })
}

/// The cells and rows the calendar keeps of what it was built from.
fn write_settings(doc: &mut Document, page: u32, id: u32, kind: Kind, set: &Settings) -> Result<(), Problem> {
    let mut w = Writes::default();
    let item = |date: Date| format!("{:02}-{}", date.month(), dates::month_name(0, date));
    match kind {
        Kind::Month => {
            w.put(id, prop("Month"), parts::string(&item(set.start)));
            w.put(id, prop("Year"), parts::number(f64::from(set.start.year())));
            w.put(id, prop("StartDate"), parts::string(&crate::stencil::number_text(dates::serial(set.start))));
            w.put(id, prop("EndDate"), parts::string(&crate::stencil::number_text(dates::serial(set.end))));
        }
        Kind::Thumbnail | Kind::Year => {
            if kind == Kind::Thumbnail {
                w.put(id, prop("Month"), parts::string(&item(set.start)));
            }
            w.put(id, prop("Year"), parts::number(f64::from(set.start.year())));
            w.put(id, prop("BeginWeekOn"), parts::string(dates::WEEKDAY_ITEMS.get(usize::from(set.first)).copied().unwrap_or("Monday")));
            w.put(id, prop("Language"), parts::string(LANGUAGES.get(set.lang).map_or("English", |(name, ..)| name)));
        }
        Kind::Day => w.put(id, prop("Date"), parts::date(dates::serial(set.start))),
        _ => {
            w.put(id, prop("StartDate"), parts::date(dates::serial(set.start)));
            w.put(id, prop("EndDate"), parts::date(dates::serial(set.end)));
        }
    }
    if matches!(kind, Kind::Month | Kind::Week | Kind::MultipleWeek) {
        w.put(id, user("BeginWeekOn"), parts::number(f64::from(dates::begin_week_on(set.first))));
        w.put(id, user("ShadeWeekends"), parts::number(if set.shade { 1.0 } else { 0.0 }));
    }
    if matches!(kind, Kind::Month | Kind::Week | Kind::MultipleWeek | Kind::Day) {
        w.put(id, user("TitleVisible"), parts::number(if set.title { 1.0 } else { 0.0 }));
    }
    // The master's own grid hides under the cells the build made.
    w.put(id, user("Built"), parts::number(1.0));
    w.commit(doc, page)
}

/// A member made of `b`, with the next `ID`.
fn member(b: &Cellbox, take: &mut impl FnMut() -> u32) -> Arc<Shape> {
    Arc::new(parts::member_shape(take(), b))
}

/// The title band of the top `high` inches of a box `size`.
fn title_box(text: String, size: (f64, f64), high: f64, points: f64) -> Cellbox {
    Cellbox {
        points,
        bold: true,
        user: vec![("CalPart", 1.0)],
        fill: Some("#F3F5F8".to_owned()),
        ..Cellbox::new((size.0 / 2.0, size.1 - high / 2.0), (size.0, high), text)
    }
}

/// The members of a month (or a thumbnail month): the headings, a cell for each day in its week row and its weekday's column, and the title last.
/// `origin` is where the month's box has its bottom-left corner in the group's frame: a year lays its twelve months out in its own box.
#[expect(clippy::cast_precision_loss, reason = "a month's weeks and day slot are whole numbers at most 42, exact in f64")]
fn month_members(set: &Settings, size: (f64, f64), thumb: bool, origin: (f64, f64), take: &mut impl FnMut() -> u32) -> (Vec<Arc<Shape>>, usize) {
    let (w, h) = size;
    let title_h = if set.title || thumb { h * if thumb { 0.125 } else { 0.057 } } else { 0.0 };
    let head_h = h * if thumb { 0.125 } else { 0.043 };
    let grid_h = (h - title_h - head_h).max(0.0);
    let offset = dates::column(set.start, set.first);
    let count = i64::from(dates::days_in_month(set.start));
    let weeks = (i64::from(offset) + count + 6) / 7;
    let (cell_w, cell_h) = (w / 7.0, grid_h / weeks.max(1) as f64);
    let points = if thumb { 5.0 } else { 9.0 };
    let mut out: Vec<Arc<Shape>> = headings(set, (origin.0, origin.1 + grid_h + head_h / 2.0), (cell_w, head_h), thumb, take);
    for k in 0..count {
        let Some(day) = dates::add_days(set.start, k) else { break };
        let slot = i64::from(offset) + k;
        let (col, row) = ((slot % 7) as f64, (slot / 7) as f64);
        let mut b =
            Cellbox::new((origin.0 + (col + 0.5) * cell_w, origin.1 + grid_h - (row + 0.5) * cell_h), (cell_w, cell_h), day.day().to_string());
        b.points = points;
        b.align = if thumb { (1, 1) } else { (0, 0) };
        b.fill = Some(day_fill(day, set.shade));
        b.user = vec![("CalPart", 3.0), ("CalDay", dates::serial(day))];
        out.push(member(&b, take));
    }
    if title_h > 0.0 {
        let text = format!("{} {}", dates::month_name(set.lang, set.start), set.start.year());
        let mut title = title_box(text, size, title_h, if thumb { 7.0 } else { 14.0 });
        title.at = (title.at.0 + origin.0, title.at.1 + origin.1);
        out.push(member(&title, take));
    }
    (out, usize::try_from(count).unwrap_or(0))
}

/// A heading for each weekday from the first, centred at height `y` across a row of `cell` boxes.
/// `(x0, y)`: the left end of the row and the height of its middle.
fn headings(set: &Settings, (x0, y): (f64, f64), cell: (f64, f64), thumb: bool, take: &mut impl FnMut() -> u32) -> Vec<Arc<Shape>> {
    (0..7u8)
        .map(|k| {
            let name = dates::weekday_name(set.lang, (set.first + k) % 7);
            let text = if thumb { dates::short(name, 1) } else { name.to_owned() };
            let b = Cellbox {
                points: if thumb { 5.0 } else { 8.0 },
                fill: Some("#EEF1F5".to_owned()),
                user: vec![("CalPart", 2.0)],
                ..Cellbox::new((x0 + (f64::from(k) + 0.5) * cell.0, y), cell, text)
            };
            member(&b, take)
        })
        .collect()
}

/// The members of a week or a run of weeks: the headings, a cell for each day of the range in its week row and its weekday's column, and the title last.
#[expect(clippy::cast_precision_loss, reason = "a calendar range is held to MAX_DAYS days, exact in f64")]
fn range_members(set: &Settings, size: (f64, f64), week: bool, take: &mut impl FnMut() -> u32) -> (Vec<Arc<Shape>>, usize) {
    let (w, h) = size;
    let title_h = if set.title { h * 0.14 } else { 0.0 };
    let head_h = if week { 0.0 } else { h * 0.1 };
    let grid_h = (h - title_h - head_h).max(0.0);
    let offset = dates::column(set.start, set.first);
    let count = set.end.since(set.start).map_or(0, |s| i64::from(s.get_days())) + 1;
    let weeks = (i64::from(offset) + count + 6) / 7;
    let (cell_w, cell_h) = (w / 7.0, grid_h / weeks.max(1) as f64);
    let mut out: Vec<Arc<Shape>> = if week { Vec::new() } else { headings(set, (0.0, grid_h + head_h / 2.0), (cell_w, head_h), false, take) };
    for k in 0..count {
        let Some(day) = dates::add_days(set.start, k) else { break };
        let slot = i64::from(offset) + k;
        let (col, row) = ((slot % 7) as f64, (slot / 7) as f64);
        let text = if week {
            format!("{} {}", dates::short(dates::weekday_name(set.lang, dates::weekday_index(day)), 3), day.day())
        } else {
            day.day().to_string()
        };
        let b = Cellbox {
            align: (0, 0),
            points: 9.0,
            fill: Some(day_fill(day, set.shade)),
            user: vec![("CalPart", 3.0), ("CalDay", dates::serial(day))],
            ..Cellbox::new(((col + 0.5) * cell_w, grid_h - (row + 0.5) * cell_h), (cell_w, cell_h), text)
        };
        out.push(member(&b, take));
    }
    if title_h > 0.0 {
        let text = format!("{} – {}", dates::iso(set.start), dates::iso(set.end));
        out.push(member(&title_box(text, size, title_h, 14.0), take));
    }
    (out, usize::try_from(count).unwrap_or(0))
}

/// The members of a day: the day's area and the heading band with its date last.
fn day_members(set: &Settings, size: (f64, f64), take: &mut impl FnMut() -> u32) -> (Vec<Arc<Shape>>, usize) {
    let (w, h) = size;
    let head = h * 0.125;
    let day = set.start;
    let body = Cellbox {
        user: vec![("CalPart", 3.0), ("CalDay", dates::serial(day))],
        fill: Some(day_fill(day, false)),
        ..Cellbox::new((w / 2.0, (h - head) / 2.0), (w, h - head), "")
    };
    let caption =
        format!("{}, {} {} {}", dates::weekday_name(set.lang, dates::weekday_index(day)), day.day(), dates::month_name(set.lang, day), day.year());
    let title = if set.title { caption } else { String::new() };
    let heading = Cellbox {
        points: 12.0,
        user: vec![("CalPart", 1.0)],
        fill: Some("#EEF1F5".to_owned()),
        ..Cellbox::new((w / 2.0, h - head / 2.0), (w, head), title)
    };
    (vec![member(&body, take), member(&heading, take)], 1)
}

/// The members of a year: twelve thumbnail months, three to a row, laid out in the year's own box, and the year's title last.
fn year_members(set: &Settings, size: (f64, f64), take: &mut impl FnMut() -> u32) -> (Vec<Arc<Shape>>, usize) {
    let (w, h) = size;
    let title_h = h * 0.086;
    let (cell_w, cell_h) = (w / 3.0, (h - title_h) / 4.0);
    let mut out = Vec::new();
    let mut days = 0;
    for m in 0..12u32 {
        let Some(first) = dates::first_of(i32::from(set.start.year()), m + 1) else { continue };
        let inner = Settings { start: first, end: first, title: true, ..*set };
        let thumb = (cell_w * 0.92, cell_h * 0.92);
        let (col, row) = (f64::from(m % 3), f64::from(m / 3));
        // The months are members of the year itself, not groups in it (an `.odg` holds one level of members).
        let origin = ((col + 0.04) * cell_w, h - title_h - (row + 0.96) * cell_h);
        let (members, count) = month_members(&inner, thumb, true, origin, take);
        days += count;
        out.extend(members);
    }
    out.push(member(&title_box(set.start.year().to_string(), size, title_h, 21.0), take));
    (out, days)
}

/// The day of a calendar under the page point `at` (drawing units): the calendar's `ID`, the day's serial and the day cell's width; `None` where no day is.
fn day_under(doc: &Document, page: u32, at: (f64, f64), not: u32) -> Option<(u32, f64, f64)> {
    let p = doc.page(page)?;
    let reader = draw::Reader::new(doc);
    let mut walked = 0usize;
    for (i, shape) in p.shapes.iter().enumerate() {
        if shape.id == not || shape.children.is_empty() {
            continue;
        }
        let parent = ShapeRef::top(Owner::Page(page), u32::try_from(i).ok()?);
        for (k, member) in shape.children.iter().enumerate() {
            walked += 1;
            if walked > 4_096 {
                return None;
            }
            let serial = member.sheet.section(&diacraft_doc::SectionKey::new("User", None)).and_then(|sec| {
                sec.row(&diacraft_doc::RowKey::name("CalDay"))?.cells.get(&diacraft_doc::CellName::new("Value"))?.value.as_ref()?.number()
            });
            let Some(serial) = serial else { continue };
            let corners = reader.corners(&parent.child(u32::try_from(k).ok()?));
            let (x0, x1) = corners.iter().fold((f64::MAX, f64::MIN), |(a, b), c| (a.min(c.0), b.max(c.0)));
            let (y0, y1) = corners.iter().fold((f64::MAX, f64::MIN), |(a, b), c| (a.min(c.1), b.max(c.1)));
            if (x0..=x1).contains(&at.0) && (y0..=y1).contains(&at.1) {
                return Some((shape.id, serial, x1 - x0));
            }
        }
    }
    None
}

/// The params of `calendar.configure` that hold what the calendar or event `id` holds now.
pub(crate) fn settings(doc: &Document, page: u32, id: u32, kind: Kind, today: Date) -> serde_json::Value {
    use serde_json::json;
    let held = |row: &str| parts::number_of(doc, page, id, &prop(row)).filter(|n| *n > 1.0).and_then(dates::date_of);
    let text = |row: &str| prop_text(doc, page, id, row).unwrap_or_default();
    let minutes = |row: &str, default: u32| {
        parts::number_of(doc, page, id, &prop(row)).filter(|n| *n > 0.0).map_or(default, |n| {
            #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the part of a day is held to 0 to 1439 minutes")]
            let m = (n.fract() * 1440.0).round().clamp(0.0, 1439.0) as u32;
            m
        })
    };
    let hhmm = |m: u32| format!("{:02}:{:02}", m / 60, m % 60);
    let mut out = json!({"id": id, "page": page});
    match kind {
        Kind::Appointment => {
            out["date"] = json!(dates::iso(held("Date").unwrap_or(today)));
            out["start_time"] = json!(hhmm(minutes("StartTime", 8 * 60)));
            out["end_time"] = json!(hhmm(minutes("EndTime", 9 * 60)));
            out["subject"] = json!(text("Subject"));
            out["location"] = json!(text("Location"));
            return out;
        }
        Kind::Event => {
            let start = held("StartDate").unwrap_or(today);
            out["start"] = json!(dates::iso(start));
            out["end"] = json!(dates::iso(held("EndDate").unwrap_or(start)));
            out["subject"] = json!(text("Subject"));
            out["location"] = json!(text("Location"));
            return out;
        }
        _ => {}
    }
    let Ok(set) = settings_of(doc, page, id, kind, today) else { return out };
    out["first_weekday"] = json!(dates::WEEKDAY_ITEMS.get(usize::from(set.first)).copied().unwrap_or("Monday").to_ascii_lowercase());
    match kind {
        Kind::Month | Kind::Thumbnail => {
            out["month"] = json!(set.start.month());
            out["year"] = json!(set.start.year());
        }
        Kind::Year => out["year"] = json!(set.start.year()),
        Kind::Day => out["date"] = json!(dates::iso(set.start)),
        _ => {
            out["start"] = json!(dates::iso(set.start));
            out["end"] = json!(dates::iso(set.end));
        }
    }
    if matches!(kind, Kind::Month | Kind::Week | Kind::MultipleWeek) {
        out["shade_weekends"] = json!(set.shade);
    }
    if matches!(kind, Kind::Month | Kind::Week | Kind::MultipleWeek | Kind::Day) {
        out["title"] = json!(set.title);
    }
    if matches!(kind, Kind::Thumbnail | Kind::Year) {
        out["language"] = json!(LANGUAGES.get(set.lang).map_or("English", |(name, ..)| name));
    }
    out
}

/// The settings of a calendar with no call: what it holds.
fn settings_of(doc: &Document, page: u32, id: u32, kind: Kind, today: Date) -> Result<Settings, Problem> {
    settings_asked(doc, page, id, kind, &Request::default(), today)
}

/// The time of day `minutes` as `8:00 AM`.
fn clock(minutes: u32) -> String {
    let (h, m) = (minutes / 60 % 24, minutes % 60);
    let (twelve, half) = (if h % 12 == 0 { 12 } else { h % 12 }, if h < 12 { "AM" } else { "PM" });
    format!("{twelve}:{m:02} {half}")
}

/// An appointment's or a multi-day event's data, and its words.
fn event(doc: &mut Document, page: u32, id: u32, kind: Kind, ask: &Request, today: Date) -> Result<Built, Problem> {
    let held = |row: &str| parts::number_of(doc, page, id, &prop(row)).filter(|n| *n > 1.0).and_then(dates::date_of);
    let text = |row: &str| prop_text(doc, page, id, row).unwrap_or_default();
    let subject = ask.subject.clone().unwrap_or_else(|| text("Subject"));
    let mut w = Writes::default();
    let (first, last, words) = if kind == Kind::Appointment {
        let day = ask.date.or_else(|| held("Date")).unwrap_or(today);
        let held_time = |row: &str, default: u32| {
            parts::number_of(doc, page, id, &prop(row)).filter(|n| *n > 0.0).map_or(default, |n| {
                #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the part of a day is held to 0 to 1440 minutes")]
                let minutes = ((n.fract() * 1440.0).round().clamp(0.0, 1439.0)) as u32;
                minutes
            })
        };
        let (from, to) =
            (ask.start_time.unwrap_or_else(|| held_time("StartTime", 8 * 60)), ask.end_time.unwrap_or_else(|| held_time("EndTime", 9 * 60)));
        if from > 1439 || to > 1439 {
            return Err(Problem::bad("a time of day is 00:00 to 23:59"));
        }
        let serial = dates::serial(day);
        w.put(id, prop("Date"), parts::date(serial));
        w.put(id, prop("StartTime"), parts::date(serial + f64::from(from) / 1440.0));
        w.put(id, prop("EndTime"), parts::date(serial + f64::from(to) / 1440.0));
        (day, day, format!("{}–{} {subject}", clock(from), clock(to)))
    } else {
        let start = ask.start.or_else(|| held("StartDate")).unwrap_or(today);
        let end = ask.end.or_else(|| held("EndDate")).unwrap_or(start);
        if end < start {
            return Err(Problem::bad("the end date comes before the start date"));
        }
        w.put(id, prop("StartDate"), parts::date(dates::serial(start)));
        w.put(id, prop("EndDate"), parts::date(dates::serial(end)));
        (start, end, subject.clone())
    };
    w.put(id, prop("Subject"), parts::string(&subject));
    if let Some(location) = &ask.location {
        w.put(id, prop("Location"), parts::string(location));
    }
    w.commit(doc, page)?;
    // The words stand on the event's last member, which typing reaches.
    let words_on = last_member(doc, page, id).unwrap_or(id);
    draw::set_text(doc, page, words_on, &words)?;
    let span = first.until(last).map_or(0, |s| s.get_days());
    Ok(Built {
        kind: if kind == Kind::Appointment { "appointment" } else { "multi_day_event" },
        days: usize::try_from(span + 1).unwrap_or(1),
        first: dates::iso(first),
        last: dates::iso(last),
    })
}

/// The `ID` of the last member of the group `id`.
fn last_member(doc: &Document, page: u32, id: u32) -> Option<u32> {
    let at = draw::require_shape(doc, page, id).ok()?;
    doc.shape(&at)?.children.iter().next_back().map(|m| m.id)
}

/// The dates an appointment or a multi-day event takes from where it was dropped: the day of a calendar under its centre `at`, else none; and for a multi-day event the
/// width of that day, which it takes.
pub(crate) fn dropped_on(doc: &Document, page: u32, id: u32, at: (f64, f64)) -> Option<(Date, f64)> {
    let (_, serial, width) = day_under(doc, page, at, id)?;
    Some((dates::date_of(serial)?, width))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/solutions/schedule/calendar/tests.rs"]
mod tests;
