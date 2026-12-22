//! The Preview of the Page Setup dialog: on the Print Setup, Page Size and Drawing Scale tabs, a
//! thumbnail of the printer paper with the drawing page on it, to scale, and the read-only lines Printer paper, Drawing page and Print zoom.
//!
//! Everything is read from the draft: [`Outcome::of`] takes the commands OK would send (`Dialog::setup_commands`) and works out what they make
//! of the page by the engine's rules (and Fit to Drawing's plan).
//! The sheets and the print zoom are printing's: [`plan`] cuts the page into sheets by printing's rule from the
//! page's print cells, which the dialog does not write. Ours: the lines' words (`Letter: 11 in x 8.5 in, Landscape`, `75% of normal size`,
//! `Fit to 2 sheets across by 1 down`); a page of several sheets is drawn on the span they cover, the margins round the outside and the lines
//! where a sheet begins in the page-break colour; a draft OK would refuse shows the page as it is.

use diacraft_engine::draw::paper::{DEFAULT_PAPER, Orientation, paper, scale_preset, size_preset};
use diacraft_engine::draw::{MIN_PAGE_INCHES, length_unit};
use diacraft_engine::lengths::page_unit;
use diacraft_render::print::{Cut, MAX_SHEETS_PER_PAGE, MIN_PRINTABLE_INCHES, PrintSetup};
use diacraft_units::{Measure, Unit};
use egui::text::LayoutJob;
use egui::{CornerRadius, Painter, Rect, Stroke, StrokeKind, TextFormat, Ui, vec2};
use serde_json::{Value, json};

use super::{Dialog, draft_units, heading};
use crate::panes::measure::{length_text, number_text};
use crate::window::theme::{self, Tokens, size};

/// How wide the Preview's column is, the gap before it, and the least width a tab needs for the Preview to sit at the right of its controls
/// (narrower, it goes under them).
const COLUMN_W: f32 = 200.0;
const COLUMN_GAP: f32 = 14.0;
const WIDE_MIN: f32 = 470.0;

/// The thumbnail's height, and the room kept round the paper inside it.
const THUMB_H: f32 = 128.0;
const THUMB_PAD: f32 = 8.0;

/// The most lines between sheets the thumbnail draws each way: a page of 1,024 sheets is a grey wash at this size.
const MAX_SHEET_LINES: u32 = 64;

/// Two lengths closer than this, in inches, are the same (the engine's `SAME` in `crates/engine/src/draw/page/page_setup.rs`).
const SAME: f64 = 1.0e-9;

/// What OK would make of the page: its size on paper and its printer paper.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Outcome {
    /// The page on paper, in inches, across and down.
    pub(super) page: (f64, f64),
    /// The paper's code, its name, and whether it is a stand-in (the page names no paper the table knows, so Letter).
    pub(super) paper_kind: u32,
    pub(super) paper_name: &'static str,
    pub(super) paper_assumed: bool,
    /// One sheet in the way it is held, in inches, and that way.
    pub(super) sheet: (f64, f64),
    pub(super) paper_way: Orientation,
}

/// How a page lies on its sheets: the scale it prints at, the sheets across and down, the way they are cut, and where the page's top left
/// corner is on the span the sheets cover together (in inches).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Plan {
    pub(super) scale: f64,
    pub(super) across: u32,
    pub(super) down: u32,
    pub(super) cut: Cut,
    pub(super) at: (f64, f64),
}

impl Outcome {
    /// What OK would make of the dialog's page.
    pub(super) fn of(dialog: &Dialog) -> Outcome {
        let base = &dialog.base;
        let mut page = (base.width, base.height);
        let mut kind = base.paper.kind;
        let mut way = base.paper.orientation_set.then_some(base.paper.orientation);
        // A draft OK would refuse shows the page as it is.
        let mut sent = Vec::new();
        if dialog.setup_commands(dialog.page, &mut sent).is_err() {
            sent.clear();
        }
        for (id, params) in sent {
            match id {
                "page.size" => {
                    if let Some(preset) = params["preset"].as_str().and_then(size_preset) {
                        // The size in the orientation the page has; a size that is a paper sets the paper too.
                        page = if Orientation::of(page.0, page.1) == Orientation::Landscape {
                            (preset.height, preset.width)
                        } else {
                            (preset.width, preset.height)
                        };
                        if let Some(paper_kind) = preset.paper_kind {
                            kind = Some(paper_kind);
                            way = Some(Orientation::of(page.0, page.1));
                        }
                    } else if let (Some(width), Some(height)) = (params["width"].as_f64(), params["height"].as_f64()) {
                        // `page.size` takes nothing below its floor, so the Preview shows no page below it.
                        page = (width.max(MIN_PAGE_INCHES), height.max(MIN_PAGE_INCHES));
                    }
                }
                // The page turns, and so does its paper.
                "page.orientation" => {
                    if let Some(target) = params["orientation"].as_str().and_then(Orientation::parse) {
                        if Orientation::of(page.0, page.1) != target && (page.0 - page.1).abs() > SAME {
                            page = (page.1, page.0);
                        }
                        way = Some(target);
                    }
                }
                "page.paper" => {
                    if let Some(chosen) = code(&params["kind"]) {
                        kind = Some(chosen);
                    }
                    if let Some(target) = params["orientation"].as_str().and_then(Orientation::parse) {
                        way = Some(target);
                    }
                }
                // Size to fit drawing contents: the page the engine's plan gives at the draft's scale (`diacraft_engine::draw::plan_fit`, read by the dialog); nothing
                // to fit to leaves the page as it is.
                "page.fit_to_drawing" => {
                    if let Some((_, Some(size))) = dialog.fitted {
                        page = size;
                    }
                }
                // A new scale keeps the page's size on paper; the other commands do not touch the page's size or its paper.
                _ => {}
            }
        }
        let known = kind.and_then(paper);
        let (paper_kind, paper_name, short, long) =
            known.or_else(|| paper(DEFAULT_PAPER)).map_or((DEFAULT_PAPER, "Letter", 8.5, 11.0), |p| (p.kind, p.name, p.width, p.height));
        let paper_way = way.unwrap_or_else(|| Orientation::of(page.0, page.1));
        let sheet = if paper_way == Orientation::Landscape { (long, short) } else { (short, long) };
        Outcome { page, paper_kind, paper_name, paper_assumed: known.is_none(), sheet, paper_way }
    }
}

/// The drawing units to a paper inch a `page.scale`'s parameters give, if they give a scale: a listed scale's, or the custom lengths' with their units.
fn scale_ratio(params: &Value) -> Option<f64> {
    let (paper, drawing) = match params["preset"].as_str() {
        Some(id) => {
            let p = scale_preset(id)?;
            (p.paper.1.to_internal(p.paper.0), p.drawing.1.to_internal(p.drawing.0))
        }
        None => {
            let unit = |key: &str| params[key].as_str().map_or(Some(Unit::Inch), length_unit);
            (unit("paper_unit")?.to_internal(params["paper"].as_f64()?), unit("drawing_unit")?.to_internal(params["drawing"].as_f64()?))
        }
    };
    let ratio = drawing / paper;
    (ratio.is_finite() && ratio > 0.0).then_some(ratio)
}

/// The drawing units to a paper inch the page will have after OK: the scale the draft sends, or the page's own.
pub(super) fn units_per_inch(dialog: &Dialog) -> f64 {
    match dialog.scale_change(dialog.page) {
        Ok(Some(params)) => scale_ratio(&params).unwrap_or(dialog.base.units_per_inch),
        _ => dialog.base.units_per_inch,
    }
}

/// The unit the scale the page will have after OK gives a length on paper (`PageScale`'s `U`): the listed scale's or the custom scale's paper unit, or the
/// page's own; the inch for one that is no length.
fn paper_unit(dialog: &Dialog) -> Unit {
    let sent = match dialog.scale_change(dialog.page) {
        Ok(Some(params)) => match params["preset"].as_str() {
            Some(id) => scale_preset(id).map(|p| p.paper.1),
            None => params["paper_unit"].as_str().and_then(length_unit),
        },
        _ => None,
    };
    let unit = sent.unwrap_or_else(|| page_unit(&dialog.base.scale.paper_unit));
    if unit.measure() == Measure::Length { unit } else { Unit::Inch }
}

/// The unit the lines write lengths in (ours): on a page the draft leaves at 1:1, the units it will measure in (`lengths`, the Page Properties tab's), when
/// they are a length; on a scaled page, the unit its scale gives a length on paper, as the Drawing page lines read (36 by 24 in at 1/4" = 1' 0", 297
/// by 210 mm at 1 : 25), since the lines say what is on paper.
pub(super) fn lines_unit(dialog: &Dialog) -> Unit {
    let measure = draft_units(dialog);
    if (units_per_inch(dialog) - 1.0).abs() < 1.0e-9 && measure.measure() == Measure::Length { measure } else { paper_unit(dialog) }
}

/// The paper code a command's `kind` names, when it is a whole number a code can be.
fn code(v: &Value) -> Option<u32> {
    v.as_u64().and_then(|n| u32::try_from(n).ok())
}

/// Lays a page of `page` inches on sheets of `sheet` inches as printing does (`diacraft_render::print::plan_page`), with the page's print cells
/// `print`. `None` where printing refuses: margins that leave no room, a page that has no size, or more sheets than a page may take.
pub(super) fn plan(page: (f64, f64), sheet: (f64, f64), print: &PrintSetup) -> Option<Plan> {
    let cut = Cut::new(sheet, print);
    if !(cut.across.step() >= MIN_PRINTABLE_INCHES && cut.down.step() >= MIN_PRINTABLE_INCHES) {
        return None;
    }
    let scale = cut.scale(page, print);
    let printed = (page.0 * scale, page.1 * scale);
    if !(scale.is_finite() && scale > 0.0 && printed.0.is_finite() && printed.1.is_finite()) {
        return None;
    }
    let (across, down) = cut.sheets(page, scale);
    if across.saturating_mul(down) > MAX_SHEETS_PER_PAGE {
        return None;
    }
    let (across, down) = (u32::try_from(across).ok()?, u32::try_from(down).ok()?);
    let at = (
        if print.centre_x { (cut.across.covered(across) - printed.0) / 2.0 } else { 0.0 },
        if print.centre_y { (cut.down.covered(down) - printed.1) / 2.0 } else { 0.0 },
    );
    Some(Plan { scale, across, down, cut, at })
}

/// The Print zoom line: "None" at 100%, else the zoom, or the sheets the page is fitted to (`OnPage`), as printing reads the cells.
pub(super) fn zoom_words(print: Option<&PrintSetup>) -> String {
    match print {
        Some(p) if p.fit => {
            format!("Fit to {} {} across by {} down", p.pages_x, if p.pages_x == 1 { "sheet" } else { "sheets" }, p.pages_y)
        }
        Some(p) if (p.scale_x - 1.0).abs() > 1.0e-9 => format!("{}% of normal size", number_text(p.scale_x * 100.0)),
        _ => "None".to_owned(),
    }
}

fn way_words(way: Orientation) -> &'static str {
    match way {
        Orientation::Portrait => "Portrait",
        Orientation::Landscape => "Landscape",
    }
}

/// A size as the lines write it: each length with its unit.
fn size_words((width, height): (f64, f64), unit: Unit) -> String {
    format!("{} x {}", length_text(width, unit), length_text(height, unit))
}

/// The three lines: what the Printer paper, Drawing page and Print zoom lines say after their captions.
pub(super) fn lines(dialog: &Dialog, outcome: &Outcome) -> [(&'static str, &'static str, String); 3] {
    let unit = lines_unit(dialog);
    let page_way = Orientation::of(outcome.page.0, outcome.page.1);
    [
        (
            "pagesetup.preview.paper",
            "Printer paper",
            format!("{}: {}, {}", outcome.paper_name, size_words(outcome.sheet, unit), way_words(outcome.paper_way)),
        ),
        ("pagesetup.preview.page", "Drawing page", format!("{}, {}", size_words(outcome.page, unit), way_words(page_way))),
        ("pagesetup.preview.zoom", "Print zoom", zoom_words(dialog.print.as_ref())),
    ]
}

/// What the window reports of the Preview while the dialog is open: the paper and the page OK would leave, the sheets the page would print on
/// (`null` where printing refuses it), the print zoom's words and the three lines.
pub(super) fn state_json(dialog: &Dialog) -> Value {
    let outcome = Outcome::of(dialog);
    let plan = dialog.print.as_ref().and_then(|p| plan(outcome.page, outcome.sheet, p));
    let [paper_line, page_line, zoom_line] = lines(dialog, &outcome);
    json!({
        "paper": {
            "kind": outcome.paper_kind,
            "name": outcome.paper_name,
            "assumed": outcome.paper_assumed,
            "width": outcome.sheet.0,
            "height": outcome.sheet.1,
            "orientation": outcome.paper_way.name(),
        },
        "page": {
            "width": outcome.page.0,
            "height": outcome.page.1,
            "orientation": Orientation::of(outcome.page.0, outcome.page.1).name(),
        },
        "zoom": zoom_line.2,
        "sheets": plan.map(|p| json!([p.across, p.down])),
        "lines": {"paper": paper_line.2, "page": page_line.2, "zoom": zoom_line.2},
    })
}

/// A tab with the Preview: at the right of the controls `body` draws when the tab is wide enough, under them when it is not. The Preview is drawn
/// after the controls, so that it shows the draft they leave in this frame.
pub(super) fn beside(
    ui: &mut Ui,
    t: &Tokens,
    dialog: &mut Dialog,
    seen: &mut Vec<(String, Rect, bool)>,
    body: impl FnOnce(&mut Ui, &mut Dialog, &mut Vec<(String, Rect, bool)>),
) {
    if ui.available_width() >= WIDE_MIN {
        let left = ui.available_width() - COLUMN_W - COLUMN_GAP;
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(left);
                body(ui, dialog, seen);
            });
            ui.add_space(COLUMN_GAP);
            ui.vertical(|ui| {
                ui.set_width(COLUMN_W);
                show(ui, t, dialog, seen);
            });
        });
    } else {
        body(ui, dialog, seen);
        ui.add_space(8.0);
        show(ui, t, dialog, seen);
    }
}

/// The Preview: its heading, the thumbnail and the three lines.
fn show(ui: &mut Ui, t: &Tokens, dialog: &Dialog, seen: &mut Vec<(String, Rect, bool)>) {
    let outcome = Outcome::of(dialog);
    let plan = dialog.print.as_ref().and_then(|p| plan(outcome.page, outcome.sheet, p));
    heading(ui, t, "Preview");
    let width = ui.available_width().clamp(120.0, COLUMN_W);
    let (rect, response) = ui.allocate_exact_size(vec2(width, THUMB_H), egui::Sense::hover());
    let sheets = plan.map_or_else(|| "a page printing cannot lay out".to_owned(), |p| format!("{} by {} sheets", p.across, p.down));
    response
        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, format!("Preview of the drawing page on the printer paper: {sheets}")));
    paint(&ui.painter_at(rect), rect, t, &outcome, plan.as_ref(), dialog.print.as_ref());
    seen.push(("pagesetup.preview".to_owned(), rect, true));
    ui.add_space(4.0);
    for (name, caption, value) in lines(dialog, &outcome) {
        let mut job = LayoutJob::default();
        job.append(&format!("{caption}: "), 0.0, TextFormat::simple(theme::font(size::LABEL), t.text_dim));
        job.append(&value, 0.0, TextFormat::simple(theme::font(size::LABEL), t.text));
        job.wrap.max_width = width;
        let line = ui.add(egui::Label::new(job).wrap());
        seen.push((name.to_owned(), line.rect, true));
    }
}

/// Paints the thumbnail in `rect`: the paper (the span the page's sheets cover together, the margins round it), and the page at the size it
/// prints, where it lands; all fitted and centred in the tokens' colours.
fn paint(painter: &Painter, rect: Rect, t: &Tokens, outcome: &Outcome, plan: Option<&Plan>, print: Option<&PrintSetup>) {
    painter.rect(rect, CornerRadius::same(3), t.canvas_fill, Stroke::new(1.0, t.input_border), StrokeKind::Inside);
    let inside = rect.shrink(THUMB_PAD);
    let (left, right, top, bottom) = print.map_or((0.0, 0.0, 0.0, 0.0), |p| (p.left, p.right, p.top, p.bottom));
    // The paper in inches, where the page's top left lands on it, and the page as it prints.
    let (paper, at, printed) = match plan {
        Some(p) => ((p.cut.across.covered(p.across), p.cut.down.covered(p.down)), p.at, (outcome.page.0 * p.scale, outcome.page.1 * p.scale)),
        None => (outcome.sheet, (0.0, 0.0), outcome.page),
    };
    let span = (paper.0.max(at.0 + printed.0), paper.1.max(at.1 + printed.1));
    if !(span.0 > 0.0 && span.1 > 0.0 && span.0.is_finite() && span.1.is_finite()) {
        return;
    }
    let k = (f64::from(inside.width()) / span.0).min(f64::from(inside.height()) / span.1);
    let origin = inside.center() - vec2((span.0 * k) as f32, (span.1 * k) as f32) / 2.0;
    let to = |x: f64, y: f64| origin + vec2((x * k) as f32, (y * k) as f32);
    let paper_rect = Rect::from_min_max(to(0.0, 0.0), to(paper.0, paper.1));
    painter.rect(paper_rect, CornerRadius::ZERO, t.page_fill, Stroke::new(1.0, t.page_border), StrokeKind::Inside);
    if let Some(p) = plan {
        // The margins, and the lines where the next sheet begins.
        let printable = Rect::from_min_max(to(left, top), to(paper.0 - right, paper.1 - bottom));
        painter.rect_stroke(printable, CornerRadius::ZERO, Stroke::new(1.0, t.page_break), StrokeKind::Inside);
        for i in 1..p.across.min(MAX_SHEET_LINES) {
            let x = f64::from(i) * p.cut.across.step();
            painter.line_segment([to(x, 0.0), to(x, paper.1)], Stroke::new(1.0, t.page_break));
        }
        for j in 1..p.down.min(MAX_SHEET_LINES) {
            let y = f64::from(j) * p.cut.down.step();
            painter.line_segment([to(0.0, y), to(paper.0, y)], Stroke::new(1.0, t.page_break));
        }
    }
    let page_rect = Rect::from_min_max(to(at.0, at.1), to(at.0 + printed.0, at.1 + printed.1));
    let page_rect =
        if page_rect.width() < 2.0 || page_rect.height() < 2.0 { Rect::from_center_size(page_rect.center(), vec2(2.0, 2.0)) } else { page_rect };
    painter.rect(page_rect, CornerRadius::ZERO, t.accent_soft, Stroke::new(1.5, t.accent), StrokeKind::Inside);
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/dialogs/page_setup/preview/tests.rs"]
mod tests;
