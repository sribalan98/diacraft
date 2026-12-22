//! The phases of `print.set`: parsing the chosen fields, Custom Print's range, the sheet and zoom, and applying them.

use diacraft_engine::print::PrintError;
use diacraft_engine::{EngineError, shown};
use serde_json::{Map, Value};

use super::{Destination, Duplex, MAX_COPIES, MAX_ZOOM, MIN_ZOOM, PDF_WORD, PageRange, PrintChoices, sentence};
use crate::app::DiacraftApp;
use crate::commands::bad;

const ID: &str = "print.set";

/// A text parameter of `print.set`, or why it is not text.
fn text_param<'a>(p: &'a Map<String, Value>, key: &str) -> Result<Option<&'a str>, EngineError> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => Ok(Some(s.as_str())),
        Some(_) => Err(bad(ID, format!("`{key}` must be text"))),
    }
}

/// The choices the parameters name, over the window's choices: printer, copies, collation, two-sided printing and colour.
pub(super) fn parse_print_choices(app: &DiacraftApp, p: &Map<String, Value>) -> Result<PrintChoices, EngineError> {
    let mut next = app.ui.print.choices.clone();
    if let Some(printer) = text_param(p, "printer")? {
        next.destination = Some(if printer.eq_ignore_ascii_case(PDF_WORD) {
            Destination::Pdf
        } else {
            let list = app.ui.print.printer_list().ok_or_else(|| {
                bad(ID, "the printers are not listed yet: open the Print view and wait for them (`print` in the window state says when)")
            })?;
            let found = list.iter().find(|q| q.name == printer).ok_or_else(|| {
                let names: Vec<String> = list.iter().map(|q| shown(&q.name, 48)).collect();
                bad(ID, format!("no printer `{}`; the printers are: {}, or `pdf`", shown(printer, 48), names.join(", ")))
            })?;
            Destination::Printer(found.name.clone())
        });
    }
    match p.get("copies") {
        None | Some(Value::Null) => {}
        Some(v) => {
            next.copies = v
                .as_u64()
                .and_then(|n| u32::try_from(n).ok())
                .filter(|n| (1..=MAX_COPIES).contains(n))
                .ok_or_else(|| bad(ID, format!("`copies` must be a whole number from 1 to {MAX_COPIES}")))?;
        }
    }
    match p.get("collate") {
        None | Some(Value::Null) => {}
        Some(Value::Bool(b)) => next.collate = *b,
        Some(_) => return Err(bad(ID, "`collate` must be true or false")),
    }
    if let Some(word) = text_param(p, "two_sided")? {
        next.duplex = Duplex::from_word(word).ok_or_else(|| bad(ID, "`two_sided` must be default, off, long or short"))?;
    }
    if let Some(word) = text_param(p, "color")? {
        next.grayscale = match word.to_ascii_lowercase().as_str() {
            "color" | "colour" => false,
            "grayscale" | "greyscale" | "black" => true,
            _ => return Err(bad(ID, "`color` must be color or grayscale")),
        };
    }
    Ok(next)
}

/// Custom Print's Pages and to: a change to either chooses Custom Print, unless `pages` says otherwise; both are judged against the
/// pages the drawing prints, and a range past them or running backwards is refused in the engine's words.
pub(super) fn apply_custom_print(app: &mut DiacraftApp, p: &Map<String, Value>, next: &mut PrintChoices) -> Result<(), EngineError> {
    let whole = |key: &str| match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v.as_u64().and_then(|n| u32::try_from(n).ok()).map(Some).ok_or_else(|| bad(ID, format!("`{key}` must be a whole number from 1"))),
    };
    let (from, to) = (whole("from")?, whole("to")?);
    if from.is_some() || to.is_some() {
        let (f, t) = (from.unwrap_or(next.from), to.unwrap_or(next.to));
        let count = app.printable_page_count();
        if diacraft_engine::print::custom_range(f, t, count).is_none() {
            return Err(bad(ID, sentence(&PrintError::PagesOutOfRange { from: f, to: t, count }.to_string())));
        }
        (next.from, next.to, next.range) = (f, t, PageRange::Custom);
    }
    if let Some(word) = text_param(p, "pages")? {
        next.range = PageRange::from_word(word).ok_or_else(|| bad(ID, "`pages` must be all, current, view, selection or custom"))?;
        if next.range == PageRange::Selection && app.selection_here().is_none() {
            return Err(bad(ID, "nothing is selected on the page on view: select the shapes to print, then choose Print Selection"));
        }
    }
    Ok(())
}

/// The sheet on view and the zoom named by the parameters: the sheet counted from 1, the zoom in percent or `fit`.
pub(super) fn parse_sheet_and_zoom(p: &Map<String, Value>) -> Result<(Option<usize>, Option<Option<f64>>), EngineError> {
    let sheet = match p.get("sheet") {
        None | Some(Value::Null) => None,
        Some(v) => Some(
            v.as_u64()
                .filter(|n| *n >= 1)
                .and_then(|n| usize::try_from(n - 1).ok())
                .ok_or_else(|| bad(ID, "`sheet` must be a whole number from 1"))?,
        ),
    };
    let zoom = match p.get("zoom") {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) if s.eq_ignore_ascii_case("fit") => Some(None),
        Some(v) => Some(Some(
            v.as_f64()
                .filter(|z| z.is_finite() && (MIN_ZOOM..=MAX_ZOOM).contains(z))
                .ok_or_else(|| bad(ID, format!("`zoom` must be `fit` or a number of percent from {MIN_ZOOM} to {MAX_ZOOM}")))?,
        )),
    };
    Ok((sheet, zoom))
}

/// Applies the judged choices, sheet and zoom to the window.
pub(super) fn apply_print_set(app: &mut DiacraftApp, next: PrintChoices, sheet: Option<usize>, zoom: Option<Option<f64>>) {
    // Nothing is changed until every part is judged.
    if (next.range, next.from, next.to) != (app.ui.print.choices.range, app.ui.print.choices.from, app.ui.print.choices.to) {
        app.ui.print.sheet = 0;
        app.ui.print.pan = egui::Vec2::ZERO;
    }
    app.ui.print.choices = next;
    if let Some(sheet) = sheet {
        let count = app.print_plan().map(|plan| plan.sheet_count()).unwrap_or(0);
        app.ui.print.sheet = sheet.min(count.saturating_sub(1));
        app.ui.print.pan = egui::Vec2::ZERO;
    }
    if let Some(zoom) = zoom {
        app.ui.print.zoom = zoom;
        app.ui.print.pan = egui::Vec2::ZERO;
    }
}

/// Plans the choices just set again, so that the window's state reads the sheets of this print.
pub(super) fn answer_print_set(app: &mut DiacraftApp) -> Result<(), EngineError> {
    // The answer is the window's state, which reads the plan kept: planned again now, it says the sheets of the choices just set. A plan that cannot be made
    // is kept with its words (`plan_error`), so the result is not needed here.
    let _ = app.print_plan();
    Ok(())
}
