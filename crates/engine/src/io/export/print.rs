//! Printing: what a print of the drawing is, planned and written as a PDF (`docs/commands/file.md` "Printing").
//!
//! The engine never reaches a printer. It works out which sheets of which paper a print takes ([`plan`]), describes them for a program ([`describe`],
//! `file.print_preview`), and writes what would be sent as a PDF with a page for each sheet ([`pdf`], `file.print`). A window hands those bytes to
//! the system's spooler, a program to a file; the plan and the bytes are the same either way, so a test of the file is a test of the print. The rules
//! are in `diacraft_render::print`.
//!
//! **What a print covers** ([`Pages`]) is the Print view's **Print What**. A program names it with `scope`
//! and its own params (`Pages::from_params`, [`Pages::params`]); the window gives its page on view, its view and its selection. No command of this
//! file opens the Print view.

mod pages;

pub use crate::cmd::print_snapshot;
pub use diacraft_pdf::{PrintOptions, TextMode};
pub use diacraft_render::print::{JobPlan, Orientation, PagePlan, PrintColor, PrintError, Sheet, printable_pages};
pub use kurbo::Rect;
pub use pages::Pages;

use diacraft_pdf::Printed;
use std::collections::HashSet;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use craft_i18n::{CalendarDate, DateFormat, DateLength, DateStyle, Region, TimePrecision};
use diacraft_doc::Document;
use diacraft_render::export::ExportError;
use diacraft_render::limits::EXPORT_MAX_CELL_STEPS;
use diacraft_render::print::{PrintFields, job_of, plan_job, plan_page, plan_view};
use diacraft_render::{Renderer, WorkedCache};
use jiff::tz::TimeZone;
use serde_json::{Value, json};

/// The most shapes a print of a selection names: more than a page can hold.
const MAX_PRINT_SHAPES: usize = 1 << 20;

/// How far past the box of what the shapes selected draw a sheet may lie and still be printed, in paper inches: room for the line ends,
/// the shadows and a text that the box does not hold (**ours**).
const SELECTION_REACH: f64 = 0.5;

/// The forms of the fields ((f)): the region's short date for `&d`, its full date for `&D` and its
/// time with seconds for `&t`, as CLDR writes them; hours and minutes on the 24-hour clock for `&T` in every region.
const SHORT_DATE: DateStyle = DateStyle { date: Some(DateLength::Short), time: None };
const FULL_DATE: DateStyle = DateStyle { date: Some(DateLength::Full), time: None };
const TIME: DateStyle = DateStyle { date: None, time: Some(TimePrecision::Seconds) };
const SHORT_TIME: &str = "%H:%M";

thread_local! {
    /// The system's regional formats, read once on each thread that prints.
    static SYSTEM_FORMATS: DateFormat = DateFormat::new(&Region::system());
}

/// The original drawing's name and time. A worker keeps this snapshot even if a document is saved
/// under another name or the window has changed pages before printing finishes.
#[derive(Clone, Debug, Default)]
pub struct PrintOrigin {
    pub source: Option<PathBuf>,
    /// The drawing's file, whichever document is active ([`crate::Session::drawing_path`]), beside `source`, the active document's: a print never writes either.
    pub drawing: Option<PathBuf>,
    pub unix_seconds: Option<i64>,
    /// The zone the date and time fields are told in. `None` is the computer's own, asked when a field needs it (the local
    /// date and time).
    pub zone: Option<TimeZone>,
    /// For a drawing with no file, the name its Save offers (`Drawing1.diacraft`), whose stem and extension `&f` and `&e` print. The window gives it;
    /// with none, `&f` is the drawing's title and `&e` empty.
    pub unsaved_name: Option<String>,
    /// The region whose formats the date and the time are written in, a BCP 47 tag (`en-US`); `None` is the system's (its regional formats).
    pub region: Option<String>,
}

impl PrintOrigin {
    pub fn from_session(s: &crate::Session) -> Self {
        Self {
            source: s.path().map(Path::to_path_buf),
            drawing: s.drawing_path().map(Path::to_path_buf),
            unix_seconds: s.now(),
            zone: None,
            unsaved_name: None,
            region: None,
        }
    }

    /// The moment of the print as the fields tell it.
    fn local_datetime(&self) -> Option<jiff::civil::DateTime> {
        let instant = jiff::Timestamp::from_second(self.unix_seconds?).ok()?;
        let zone = self.zone.clone().unwrap_or_else(local_zone);
        Some(zone.to_datetime(instant))
    }

    /// The timestamp as fine as the unescaped fields in the preview need it.
    pub fn preview_clock_key(&self, doc: &Document) -> Option<String> {
        let (mut uses_date, mut uses_time) = (false, false);
        for slot in doc.print_header_footer().text.into_iter().flatten() {
            let mut chars = slot.chars();
            while let Some(c) = chars.next() {
                if c == '&' {
                    match chars.next() {
                        Some('d' | 'D') => uses_date = true,
                        Some('t' | 'T') => uses_time = true,
                        _ => {}
                    }
                }
            }
        }
        let format = match (uses_date, uses_time) {
            (true, true) => "%Y-%m-%dT%H:%M:%S",
            (true, false) => "%Y-%m-%d",
            (false, true) => "%H:%M:%S",
            (false, false) => return None,
        };
        Some(self.local_datetime()?.strftime(format).to_string())
    }

    fn fields(&self, doc: &Document) -> PrintFields {
        let path = self.source.as_deref().or_else(|| self.unsaved_name.as_deref().map(Path::new));
        let safe_text = |text: &str| text.chars().take(256).filter(|c| !c.is_control()).collect::<String>();
        let file_stem = path.and_then(Path::file_stem).map(|name| safe_text(&name.to_string_lossy())).unwrap_or_else(|| safe_text(&doc.title));
        let file_extension = path.and_then(Path::extension).map(|name| format!(".{}", safe_text(&name.to_string_lossy()))).unwrap_or_default();
        let mut fields = PrintFields { file_stem, file_extension, ..PrintFields::default() };
        let Some(at) = self.local_datetime() else { return fields };
        fields.short_time = at.strftime(SHORT_TIME).to_string();
        if let Some(moment) = regional_time(&at) {
            match &self.region {
                Some(tag) => {
                    let [short_date, long_date, time] = regional_fields(&DateFormat::from_tag(tag), moment);
                    (fields.short_date, fields.long_date, fields.time) = (short_date, long_date, time);
                }
                None => {
                    if let Some((short_date, time)) = system_short_date_and_time(at) {
                        (fields.short_date, fields.time) = (short_date, time);
                    }
                    fields.long_date = SYSTEM_FORMATS.with(|formats| formats.format(moment, FULL_DATE).replace('\u{202f}', " "));
                }
            }
        }
        fields
    }
}

/// The moment as the regional formats take it; none for a year they cannot hold.
fn regional_time(at: &jiff::civil::DateTime) -> Option<craft_i18n::DateTime> {
    let date = CalendarDate::new(i64::from(at.year()), u8::try_from(at.month()).ok()?, u8::try_from(at.day()).ok()?)?;
    let (hour, minute, second) = (u8::try_from(at.hour()).ok()?, u8::try_from(at.minute()).ok()?, u8::try_from(at.second()).ok()?);
    Some(craft_i18n::DateTime { date, hour, minute, second })
}

/// The short date, the full date and the time with seconds of `at` in `formats`. CLDR's narrow no-break space (before AM and PM in English) is written
/// as a plain space, which every print font has.
fn regional_fields(formats: &DateFormat, at: craft_i18n::DateTime) -> [String; 3] {
    [SHORT_DATE, FULL_DATE, TIME].map(|style| formats.format(at, style).replace('\u{202f}', " "))
}

/// The short date and the time with seconds of `at` in the system's regional formats, the narrow no-break space written as a
/// plain space: the date and time fields of a printed header and footer, and the Issues pane's status line.
pub fn system_short_date_and_time(at: jiff::civil::DateTime) -> Option<(String, String)> {
    let moment = regional_time(&at)?;
    Some(SYSTEM_FORMATS.with(|formats| {
        let [short_date, _, time] = regional_fields(formats, moment);
        (short_date, time)
    }))
}

/// The computer's time zone: the system's, or UTC when the system names none jiff can read.
#[cfg(not(target_arch = "wasm32"))]
fn local_zone() -> TimeZone {
    TimeZone::system()
}

/// The browser's offset from UTC now, which is the offset of the print's moment: the web build carries no zone database. UTC if the browser gives none.
#[cfg(target_arch = "wasm32")]
#[expect(clippy::cast_possible_truncation, reason = "a time-zone offset in seconds is within plus or minus 14 hours")]
fn local_zone() -> TimeZone {
    // `getTimezoneOffset` is in minutes west of UTC.
    let minutes = js_sys::Date::new_0().get_timezone_offset();
    let east = -minutes * 60.0;
    if !(east.is_finite() && east.abs() <= 86_400.0) {
        return TimeZone::UTC;
    }
    // A finite value of at most a day of seconds.
    let seconds = east.round() as i32;
    jiff::tz::Offset::from_seconds(seconds).map_or(TimeZone::UTC, TimeZone::fixed)
}

/// Plans a print of `pages`.
pub fn plan(doc: &Document, pages: Pages) -> Result<JobPlan, PrintError> {
    plan_with_origin(doc, pages, &PrintOrigin::default())
}

/// Plans the sheets and attaches the original drawing's field values.
pub fn plan_with_origin(doc: &Document, pages: Pages, origin: &PrintOrigin) -> Result<JobPlan, PrintError> {
    let mut plan = match pages {
        Pages::All => plan_job(doc, &printable_pages(doc)),
        Pages::One(id) => plan_job(doc, &[id]),
        Pages::Custom { from, to } => {
            let all = printable_pages(doc);
            if all.is_empty() {
                return Err(PrintError::NothingToPrint);
            }
            let chosen = custom_range(from, to, all.len()).and_then(|range| all.get(range));
            plan_job(doc, chosen.ok_or(PrintError::PagesOutOfRange { from, to, count: all.len() })?)
        }
        Pages::View { page, area } => job_of(vec![plan_view(doc, page, area)?]),
        Pages::Selection { page, shapes } => plan_selection(doc, page, &shapes),
    }?;
    plan.prepare_header_footer(doc, origin.fields(doc));
    Ok(plan)
}

/// **Custom Print**'s pages `from` to `to` (counted from 1) among `count`, as indices from 0: `None` for a range that starts at 0, runs backwards
/// or goes past `count`. The window's spinners and `print.set` judge a range by it too.
pub fn custom_range(from: u32, to: u32, count: usize) -> Option<Range<usize>> {
    let (first, last) = (usize::try_from(from).ok()?, usize::try_from(to).ok()?);
    (first >= 1 && first <= last && last <= count).then(|| first - 1..last)
}

/// **Print Selection**: the page's plan, its sheets kept where the box of what the shapes draw reaches them (by [`SELECTION_REACH`]), each
/// drawing only those shapes' top shapes.
fn plan_selection(doc: &Document, page: u32, shapes: &[u32]) -> Result<JobPlan, PrintError> {
    if shapes.is_empty() {
        return Err(PrintError::NothingSelected);
    }
    let found = doc.page(page).ok_or(PrintError::NoSuchPage(page))?;
    let name = found.name.to_string();
    let wanted: HashSet<u32> = shapes.iter().copied().take(MAX_PRINT_SHAPES).collect();
    let at = crate::draw::find_named(doc, page, &wanted).map_err(|_| PrintError::NoSuchPage(page))?;
    let mut tops: Vec<u32> = Vec::with_capacity(wanted.len());
    for id in shapes.iter().take(MAX_PRINT_SHAPES) {
        let shape = at.get(id).ok_or_else(|| PrintError::NoShape { page: name.clone(), id: *id })?;
        // A member prints with the top shape it is in.
        let top = shape.path.first().and_then(|i| usize::try_from(*i).ok()).and_then(|i| found.shapes.get(i)).map(|s| s.id);
        tops.push(top.ok_or_else(|| PrintError::NoShape { page: name.clone(), id: *id })?);
    }
    tops.sort_unstable();
    tops.dedup();
    let mut plan = plan_page(doc, page)?;
    if plan.sheets.len() > 1
        && let Some(drawn) = crate::draw::drawn_extent(doc, page, &tops, crate::draw::units_per_inch(doc, page))
    {
        let reach = Rect::new(drawn.left, drawn.bottom, drawn.right, drawn.top).inflate(SELECTION_REACH, SELECTION_REACH);
        let touched: Vec<_> = plan.sheets.iter().filter(|s| s.clip_rect_in_page().overlaps(reach)).cloned().collect();
        // Shapes off every sheet print as the page does: on no fewer sheets than one.
        if !touched.is_empty() {
            plan.sheets = touched;
        }
    }
    // Each sheet draws those top shapes and nothing else (a print sheet's list, not the page's: `places_guard` lists this write).
    let list: Arc<[u32]> = Arc::from(tops);
    for sheet in &mut plan.sheets {
        sheet.shapes = Some(Arc::clone(&list));
    }
    job_of(vec![plan])
}

/// A part of a page as JSON: `{left, bottom, right, top}`, inches from the page's lower left corner.
pub fn area_json(area: Rect) -> Value {
    json!({ "left": area.x0, "bottom": area.y0, "right": area.x1, "top": area.y1 })
}

/// Writes the sheets `range` of `plan` (numbers from 0) as a PDF, drawn with `renderer`, which holds the fonts the text is laid out in. A
/// range past the plan's sheets is cut to them. **The sheets are drawn from one value of the document, with one cache** of what they work out for the cells that hold a formula and
/// no saved value (`with_worked_cache`): a page that takes twenty sheets works each of its cells out once and spends the document's steps in all, where a frame for
/// each sheet would work a cell that two sheets draw out twice and spend the steps of a frame twenty times. (A one-page export draws one frame, so its frame's steps are its whole
/// budget, and it keeps no cache.)
pub fn pdf(renderer: &mut Renderer, doc: &Document, plan: &JobPlan, range: Range<usize>, options: &PrintOptions) -> Result<Printed, ExportError> {
    let sheets: Vec<Sheet> = plan.sheets().skip(range.start).take(range.end.saturating_sub(range.start)).map(|(_, s)| s.clone()).collect();
    with_worked_cache(renderer, doc, |renderer, shared| diacraft_pdf::export_sheets(renderer, shared, &sheets, options))
}

/// Runs `draw` with the renderer keeping the answers of the cells that hold a formula and no saved value for the document it is given, which is **the document as one value held
/// by an `Arc`** (a [`WorkedCache`] is for the very document it holds, and a frame uses it only for that one): the copy of `doc` is the document's chunks shared by reference, which is
/// cheap, and the renderer's own cache is put back when `draw` ends. The sheets have the steps of an export between them.
fn with_worked_cache<R>(renderer: &mut Renderer, doc: &Document, draw: impl FnOnce(&mut Renderer, &Document) -> R) -> R {
    let shared = Arc::new(doc.clone());
    let kept = renderer.worked_cache().cloned();
    renderer.set_worked_cache(Some(WorkedCache::with_steps(Arc::clone(&shared), EXPORT_MAX_CELL_STEPS)));
    let out = draw(renderer, &shared);
    renderer.set_worked_cache(kept);
    out
}

/// What to tell a person of a print that failed: the words of the failure, without the export's "too large to export:" in front of a print's.
pub fn failure_words(error: &ExportError) -> String {
    match error {
        ExportError::TooLarge(what) => format!("this print is too large: {what}"),
        other => other.to_string(),
    }
}

/// The plan as JSON, for `file.print_preview` and for the reply of `file.print`: for each page its paper, orientation, scale and tiles, and
/// the runs of sheets that take the same paper (what a print to one printer sends as one job).
pub fn describe(plan: &JobPlan) -> Value {
    let pages: Vec<Value> = plan
        .pages
        .iter()
        .map(|p| {
            let sheets: Vec<Value> = p.sheets.iter().map(|s| json!({ "number": s.number, "column": s.col, "row": s.row })).collect();
            let mut page = json!({
                "page": { "id": p.page, "name": p.name },
                "paper": { "kind": p.paper.kind, "name": p.paper.name, "known": p.paper_known, "width": p.paper.width, "height": p.paper.height },
                "orientation": p.orientation.name(),
                "sheet": { "width": p.sheet_size.0, "height": p.sheet_size.1 },
                "printable": {
                    "left": p.setup.left, "top": p.setup.top, "width": p.printable_size.0, "height": p.printable_size.1,
                },
                "page_size": { "width": p.page_size.0, "height": p.page_size.1 },
                "scale": p.scale,
                "across": p.across,
                "down": p.down,
                "sheets": sheets,
            });
            // What a print of a part or of a selection keeps of the page.
            if let Some(map) = page.as_object_mut() {
                if let Some(area) = p.area {
                    map.insert("area".to_owned(), area_json(area));
                }
                if let Some(shapes) = p.sheets.first().and_then(|s| s.shapes.as_ref()) {
                    map.insert("shapes".to_owned(), json!(shapes.as_ref()));
                }
            }
            page
        })
        .collect();
    let jobs: Vec<Value> =
        plan.runs().iter().map(|r| json!({ "first": r.first, "sheets": r.count, "paper": { "width": r.paper.0, "height": r.paper.1 } })).collect();
    json!({ "sheet_count": plan.sheet_count(), "pages": pages, "jobs": jobs })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/export/print/tests.rs"]
mod tests;
