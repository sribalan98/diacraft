//! The commands of the Schedule stencils: `calendar.configure`, `gantt.chart`, `gantt.task` and `timeline.configure`. Each builds or changes in one undo step, opens no dialog
//! and takes its dates as `YYYY-MM-DD` text, never from the machine's language or time zone; the rules are named in `crate::schedule` and in `docs/commands/diagrams.md`.

use diacraft_doc::Document;
use jiff::civil::Date;
use serde_json::{Value, json};

use crate::Session;
use crate::cmd::params::{optional_bool, optional_number, optional_whole, page_for, required_ids};
use crate::cmd::{CommandSpec, has_document, optional_text, required_text, required_u32};
use crate::draw::{self, protect};
use crate::error::{Result, bad};
use crate::schedule::{calendar, dates, gantt, timeline};

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "calendar.configure",
            "Configure Calendar",
            ["Insert", "Calendar"],
            None,
            "id: whole number, the shape: a calendar of Calendar Shapes (Month, Week, Multiple week, Day, Thumbnail month or Year), an Appointment or a Multi-day event; \
             page: whole number, optional. The id of the page (default: the first page holding the shape); \
             month: whole number, optional, 1 to 12, the month of a Month or a Thumbnail month; \
             year: whole number, optional, 1 to 9999. The year of a Month, a Thumbnail month or a Year; \
             start: text, optional, a date as YYYY-MM-DD, the first day of a Week, a Multiple week or a Multi-day event; \
             end: text, optional. A date as YYYY-MM-DD, the last day of a Multiple week or a Multi-day event (a range holds at most 371 days); \
             date: text, optional, a date as YYYY-MM-DD, the day of a Day or an Appointment; \
             first_weekday: text, optional. The day weeks begin on, monday to sunday; \
             shade_weekends: true or false, optional, whether Saturdays and Sundays are tinted; \
             title: true or false, optional. Whether the title band shows; \
             language: text, optional, the language of the day and month names, English, Deutsch, Español, Français, Italiano, Nederlands or Português; \
             subject: text, optional. What an Appointment or a Multi-day event is; location: text, optional, where it is; \
             start_time: text, optional, an Appointment's start as hh:mm, 24 hours; end_time: text, optional, its end as hh:mm. \
             What is left out keeps what the shape holds, and a shape built before is built again in the place of its old cells, all in one undo step",
            has_document,
            configure_calendar
        ),
        cmd!(
            "gantt.chart",
            "Gantt Chart Options",
            ["Gantt Chart", "Manage"],
            None,
            "id: whole number, the shape: a Gantt Chart frame; page: whole number, optional. The id of the page (default: the first page \
             holding the frame); tasks: whole number, optional, 0 to 200. It is how many tasks the chart has (default: 5 on a frame with \
             no chart, else the ones it has, adding or taking away the last); start: text, optional. The timescale's first day as \
             YYYY-MM-DD (default: today, or the chart's); finish: text, optional, the day after the timescale's last as YYYY-MM-DD \
             (default: two weeks after the start, or the chart's); working_days: array of text, optional. The days people work, monday \
             to sunday (default: monday to friday); day_start: number, optional, the hour a working day starts, 0 to 24 (default: 8); \
             day_end: number, optional, the hour it ends (default: 16); minor: text, optional. The unit of the timescale's lower row, \
             days, weeks, months or years (default: days); major: text, optional, the unit of its upper row (default: weeks); duration: \
             text, optional. The unit durations are written in, days or weeks (default: days). The chart is built again from the frame's \
             top-left corner in one undo step, its tasks and links kept, with at most 400 cells in a row of the timescale",
            has_document,
            chart
        ),
        cmd!(
            "gantt.task",
            "Gantt Chart Task",
            ["Gantt Chart", "Tasks"],
            None,
            "action: text, link, unlink, outdent, indent, `new`, delete, scroll_to_task, scroll_to_start, scroll_to_finish, scroll_left or scroll_right; ids: \
             array of whole numbers, task bars, milestones, rows or text entries of one Gantt chart. With link each task is linked to the next named, finish \
             to start, and the other actions take the first. A frame or a scale cell names the chart for the scrolls and for `new`, which then adds a task at \
             the end; page: whole number, optional, the id of the page (default: the first page holding the shapes). The chart is built again in one undo step",
            has_document,
            task
        ),
        cmd!(
            "timeline.configure",
            "Configure Timeline",
            ["Insert", "Timeline"],
            None,
            "id: whole number, the shape: a timeline, a milestone or an interval of Timeline Shapes; page: whole number, optional. The id of the page (default: the first page holding the shape); \
             start: text, optional. A date as YYYY-MM-DD, the timeline's or the interval's start or the milestone's date; \
             finish: text, optional, a date as YYYY-MM-DD, the timeline's or the interval's finish; \
             scale: text, optional. The unit of a timeline's interim marks, days, weeks, months, quarters or years (at most 100 marks); \
             first_weekday: text, optional, the day a timeline's weeks begin on, monday to sunday; \
             fiscal_start: whole number, optional, 1 to 12. The month a timeline's fiscal year starts in, which its quarters and years count from; \
             description: text, optional, what a milestone or an interval shows under its date. \
             A timeline places its interim marks again and moves the milestones and intervals on it to their dates, in one undo step",
            has_document,
            configure_timeline
        ),
    ]
}

/// The date `p` gives for `key` as `YYYY-MM-DD`.
fn optional_date(p: &Value, key: &str, cmd: &str) -> Result<Option<Date>> {
    optional_text(p, key, cmd)?.map(|t| dates::parse(t).ok_or_else(|| bad(cmd, format!("`{key}` must be a date as YYYY-MM-DD")))).transpose()
}

/// The weekday `p` names for `key` (0 Monday).
fn optional_weekday(p: &Value, key: &str, cmd: &str) -> Result<Option<u8>> {
    optional_text(p, key, cmd)?
        .map(|t| dates::weekday_named(t).ok_or_else(|| bad(cmd, format!("`{key}` must name a day, monday to sunday"))))
        .transpose()
}

/// A time of day `hh:mm` as minutes from midnight.
fn optional_time(p: &Value, key: &str, cmd: &str) -> Result<Option<u32>> {
    let Some(text) = optional_text(p, key, cmd)? else { return Ok(None) };
    let wrong = || bad(cmd, format!("`{key}` must be a time of day as hh:mm, 00:00 to 23:59"));
    let (h, m) = text.trim().split_once(':').ok_or_else(wrong)?;
    let (h, m): (u32, u32) = (h.parse().map_err(|_| wrong())?, m.parse().map_err(|_| wrong())?);
    if h > 23 || m > 59 {
        return Err(wrong());
    }
    Ok(Some(h * 60 + m))
}

/// The page of the shape `id`.
fn page_of(s: &Session, p: &Value, id: u32, cmd: &str) -> Result<u32> {
    let doc = s.document().ok_or_else(|| bad(cmd, "no document open"))?;
    page_for(doc, optional_whole(p, "page", cmd)?, &[id], cmd)
}

/// Today's date by the session's clock (UTC); the first day of 2000 with no clock.
fn today(s: &Session) -> Date {
    dates::today(s.now()).unwrap_or(Date::constant(2000, 1, 1))
}

/// Notes every `ID` a build gave on `page` as given (`Session::note_id`).
fn note_ids(s: &mut Session, page: u32) {
    if let Some((highest, _)) = s.page_stats(page) {
        s.note_id(page, highest);
    }
}

/// The members of the calendar `id` on `page` that a build takes out: those that do not stand for one of its master's own members.
fn calendar_removed_members(doc: &Document, page: u32, id: u32) -> std::result::Result<Vec<u32>, draw::Problem> {
    let at = draw::require_shape(doc, page, id)?;
    let Some(shape) = doc.shape(&at) else { return Ok(Vec::new()) };
    let master_members: Vec<u32> = shape
        .master
        .and_then(|master| doc.master(master))
        .and_then(|master| master.shapes.iter().next().map(|top| top.children.iter().map(|m| m.id).collect()))
        .unwrap_or_default();
    let kept: Vec<u32> =
        master_members.iter().filter_map(|stands_for| shape.children.iter().find(|c| c.master_shape == Some(*stands_for)).map(|c| c.id)).collect();
    Ok(shape.children.iter().filter(|c| !c.del && !kept.contains(&c.id)).map(|c| c.id).collect())
}

/// → `{page, id, kind, days, first, last}`.
fn configure_calendar(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "calendar.configure";
    let id = required_u32(p, "id", ID)?;
    let page = page_of(s, p, id, ID)?;
    let year = optional_whole(p, "year", ID)?.map(|y| i32::try_from(y).unwrap_or(i32::MAX));
    if year.is_some_and(|y| !(1..=9999).contains(&y)) {
        return Err(bad(ID, "`year` must be 1 to 9999"));
    }
    let month = optional_whole(p, "month", ID)?;
    if month.is_some_and(|m| !(1..=12).contains(&m)) {
        return Err(bad(ID, "`month` must be 1 to 12"));
    }
    let language = optional_text(p, "language", ID)?.map(str::to_owned);
    if language.as_deref().is_some_and(|l| !dates::LANGUAGES.iter().any(|(name, ..)| name.eq_ignore_ascii_case(l.trim()))) {
        return Err(bad(ID, "`language` must be English, Deutsch, Español, Français, Italiano, Nederlands or Português"));
    }
    let ask = calendar::Request {
        month,
        year,
        start: optional_date(p, "start", ID)?,
        end: optional_date(p, "end", ID)?,
        date: optional_date(p, "date", ID)?,
        first: optional_weekday(p, "first_weekday", ID)?,
        shade_weekends: optional_bool(p, "shade_weekends", ID)?,
        title: optional_bool(p, "title", ID)?,
        language,
        subject: optional_text(p, "subject", ID)?.map(str::to_owned),
        location: optional_text(p, "location", ID)?.map(str::to_owned),
        start_time: optional_time(p, "start_time", ID)?,
        end_time: optional_time(p, "end_time", ID)?,
    };
    let day = today(s);
    let built = s.edit("Configure calendar", |doc| {
        let master = crate::schedule::parts::master_id(doc, page, id);
        let kind = master
            .and_then(calendar::Kind::of)
            .ok_or_else(|| bad(ID, format!("shape {id} is no calendar, appointment or multi-day event of Calendar Shapes")))?;
        // The parts of a calendar, an appointment or an event are written or made again: none may be on a locked layer.
        draw::layers::refuse_locked_inside(doc, page, &[id]).map_err(|problem| problem.into_engine(ID))?;
        if !matches!(kind, calendar::Kind::Appointment | calendar::Kind::Event) {
            let removed = calendar_removed_members(doc, page, id).map_err(|problem| problem.into_engine(ID))?;
            protect::refuse_deleting_locked(doc, page, &removed).map_err(|problem| problem.into_engine(ID))?;
        }
        calendar::configure(doc, page, id, kind, &ask, day).map_err(|problem| problem.into_engine(ID))
    })?;
    note_ids(s, page);
    Ok(json!({"page": page, "id": id, "kind": built.kind, "days": built.days, "first": built.first, "last": built.last}))
}

/// The unit `p` names for `key`.
fn optional_unit(p: &Value, key: &str, cmd: &str) -> Result<Option<gantt::Unit>> {
    optional_text(p, key, cmd)?
        .map(|t| gantt::Unit::of_word(t).ok_or_else(|| bad(cmd, format!("`{key}` must be days, weeks, months or years"))))
        .transpose()
}

/// The working days `p` names, Monday to Sunday.
fn optional_working(p: &Value, cmd: &str) -> Result<Option<[bool; 7]>> {
    let Some(list) = p.get("working_days").filter(|v| !v.is_null()) else { return Ok(None) };
    let items = list.as_array().ok_or_else(|| bad(cmd, "`working_days` must be an array of day names"))?;
    if items.len() > 7 {
        return Err(bad(cmd, "`working_days` names at most the seven days"));
    }
    let mut out = [false; 7];
    for item in items {
        let day = item.as_str().and_then(dates::weekday_named).ok_or_else(|| bad(cmd, "`working_days` must name days, monday to sunday"))?;
        if let Some(slot) = out.get_mut(usize::from(day)) {
            *slot = true;
        }
    }
    Ok(Some(out))
}

/// The answer of a Gantt build.
fn made_json(page: u32, made: &gantt::Made) -> Value {
    json!({
        "page": page,
        "frame": made.frame,
        "tasks": made.tasks,
        "links": made.links,
        "parts": made.parts,
        "primary_cells": made.primary_cells,
        "secondary_cells": made.secondary_cells,
        "non_working": made.non_working,
    })
}

/// → `{page, frame, tasks, links, parts, primary_cells, secondary_cells, non_working}`.
fn chart(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "gantt.chart";
    let id = required_u32(p, "id", ID)?;
    let page = page_of(s, p, id, ID)?;
    let hours = |key: &str| -> Result<Option<f64>> {
        let h = optional_number(p, key, ID)?;
        if h.is_some_and(|h| !(0.0..=24.0).contains(&h)) {
            return Err(bad(ID, format!("`{key}` must be an hour of 0 to 24")));
        }
        Ok(h)
    };
    let tasks = optional_whole(p, "tasks", ID)?.map(|n| usize::try_from(n).unwrap_or(usize::MAX));
    if tasks.is_some_and(|n| n > gantt::MAX_TASKS) {
        return Err(bad(ID, format!("a Gantt chart holds at most {} tasks", gantt::MAX_TASKS)));
    }
    let duration = optional_unit(p, "duration", ID)?;
    if duration.is_some_and(|d| !matches!(d, gantt::Unit::Days | gantt::Unit::Weeks)) {
        return Err(bad(ID, "`duration` must be days or weeks"));
    }
    let change = gantt::Change {
        tasks,
        start: optional_date(p, "start", ID)?,
        end: optional_date(p, "finish", ID)?,
        working: optional_working(p, ID)?,
        day_start: hours("day_start")?,
        day_end: hours("day_end")?,
        primary: optional_unit(p, "minor", ID)?,
        secondary: optional_unit(p, "major", ID)?,
        duration,
    };
    let (day, above) = (today(s), s.id_floor(page));
    let made = s.edit("Gantt chart", |doc| {
        if crate::schedule::parts::master_id(doc, page, id) == Some("gantt.gantt-chart-frame") {
            let old = crate::schedule::parts::tied(doc, page, "GanttChart", id);
            protect::refuse_deleting_locked(doc, page, &old).map_err(|problem| problem.into_engine(ID))?;
        }
        gantt::chart(doc, page, id, &change, day, above).map_err(|problem| problem.into_engine(ID))
    })?;
    note_ids(s, page);
    Ok(made_json(page, &made))
}

/// → `{page, frame, tasks, links, ..}`.
fn task(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "gantt.task";
    let word = required_text(p, "action", ID)?;
    let action = gantt::Action::of_word(word)
        .ok_or_else(|| bad(ID, "`action` must be link, unlink, outdent, indent, new, delete, scroll_to_task, scroll_to_start, scroll_to_finish, scroll_left or scroll_right"))?;
    let ids = required_ids(p, "ids", ID)?;
    if ids.len() > gantt::MAX_TASKS {
        return Err(bad(ID, format!("name at most {} shapes", gantt::MAX_TASKS)));
    }
    let doc = s.document().ok_or_else(|| bad(ID, "no document open"))?;
    let page = page_for(doc, optional_whole(p, "page", ID)?, &ids, ID)?;
    let (day, above) = (today(s), s.id_floor(page));
    let made = s.edit("Gantt chart task", |doc| {
        let frame = ids.first().and_then(|first| gantt::frame_of(doc, page, *first).ok());
        if let Some(frame) = frame
            && ids.iter().all(|id| gantt::frame_of(doc, page, *id).ok() == Some(frame))
        {
            let old = crate::schedule::parts::tied(doc, page, "GanttChart", frame);
            protect::refuse_deleting_locked(doc, page, &old).map_err(|problem| problem.into_engine(ID))?;
        }
        gantt::run(doc, page, &ids, action, day, above).map_err(|problem| problem.into_engine(ID))
    })?;
    note_ids(s, page);
    Ok(made_json(page, &made))
}

/// → `{page, id, kind, start, finish, timeline, marks}`.
fn configure_timeline(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "timeline.configure";
    let id = required_u32(p, "id", ID)?;
    let page = page_of(s, p, id, ID)?;
    let scale = optional_text(p, "scale", ID)?
        .map(|t| timeline::Scale::of_word(t).ok_or_else(|| bad(ID, "`scale` must be days, weeks, months, quarters or years")))
        .transpose()?;
    let fiscal = optional_whole(p, "fiscal_start", ID)?;
    if fiscal.is_some_and(|m| !(1..=12).contains(&m)) {
        return Err(bad(ID, "`fiscal_start` must be a month of 1 to 12"));
    }
    let ask = timeline::Request {
        start: optional_date(p, "start", ID)?,
        finish: optional_date(p, "finish", ID)?,
        scale,
        first: optional_weekday(p, "first_weekday", ID)?,
        fiscal,
        description: optional_text(p, "description", ID)?.map(str::to_owned),
    };
    let (day, above) = (today(s), s.id_floor(page));
    let done = s.edit("Configure timeline", |doc| {
        let role = crate::schedule::parts::master_id(doc, page, id).and_then(timeline::Role::of);
        if matches!(role, Some(timeline::Role::Timeline | timeline::Role::Expanded)) {
            let old: Vec<u32> = crate::schedule::parts::tied(doc, page, "Timeline", id)
                .into_iter()
                .filter(|m| crate::schedule::parts::master_id(doc, page, *m) == Some("timeline.interim"))
                .collect();
            protect::refuse_deleting_locked(doc, page, &old).map_err(|problem| problem.into_engine(ID))?;
        }
        timeline::configure(doc, page, id, &ask, day, above).map_err(|problem| problem.into_engine(ID))
    })?;
    note_ids(s, page);
    Ok(json!({"page": page, "id": id, "kind": done.kind, "start": done.start, "finish": done.finish, "timeline": done.timeline, "marks": done.marks}))
}
