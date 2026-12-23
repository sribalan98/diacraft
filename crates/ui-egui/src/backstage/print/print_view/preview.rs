//! The phases of the Print view's preview: the sheet, its margins and picture, the map, the bar and the keys.

use diacraft_engine::print::{JobPlan, PagePlan, Sheet};
use egui::{Align2, Context, CornerRadius, Painter, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use super::{BAR_H, PAD, POINTS_PER_INCH_AT_100, map_size};
use crate::app::DiacraftApp;
use crate::window::theme::{self, Tokens, size};

/// Where the sheet is drawn in the preview, and how large.
pub(super) struct SheetPlace {
    painter: Painter,
    sheet_rect: Rect,
    points_per_inch: f64,
    fit: f64,
    sheet_w: f32,
}

/// The whole sheet in the preview's area, or at the zoom the person set, moved by what they dragged, with its frame and shadow. → its place.
pub(super) fn place_sheet(app: &mut DiacraftApp, ui: &mut Ui, t: &Tokens, area: Rect, page_plan: &PagePlan, sheet: &Sheet) -> SheetPlace {
    // Where the sheet is: the whole of it in the area, or at the zoom the person set, moved by what they dragged.
    // Beside a map of the sheets there is room for it, where the preview is wide enough to spare it: the sheet fits what is left.
    let gutter = if page_plan.sheets.len() > 1 && area.width() >= 560.0 { map_size(page_plan).x + 24.0 } else { 0.0 };
    let room = Rect::from_min_max(area.min + vec2(PAD, PAD), area.max - vec2(PAD + gutter, PAD));
    let fit = f64::from(room.width().max(20.0) / sheet.width as f32).min(f64::from(room.height().max(20.0) / sheet.height as f32));
    let points_per_inch = app.ui.print.zoom.map_or(fit, |z| z / 100.0 * POINTS_PER_INCH_AT_100);
    let (w, h) = (sheet.width as f32 * points_per_inch as f32, sheet.height as f32 * points_per_inch as f32);
    let slack = vec2(((w - room.width()) / 2.0).max(0.0), ((h - room.height()) / 2.0).max(0.0));
    let drag = ui.interact(area, ui.scope_id().with("print_drag"), Sense::drag());
    if drag.dragged() {
        app.ui.print.pan += drag.drag_delta();
    }
    app.ui.print.pan = vec2(app.ui.print.pan.x.clamp(-slack.x, slack.x), app.ui.print.pan.y.clamp(-slack.y, slack.y));
    let at = room.center() + app.ui.print.pan;
    let sheet_rect = Rect::from_center_size(at, vec2(w, h));
    let painter = ui.painter().with_clip_rect(area);
    painter.rect_filled(sheet_rect.translate(vec2(3.0, 4.0)), CornerRadius::ZERO, t.page_shadow);
    painter.rect(sheet_rect, CornerRadius::ZERO, t.page_fill, Stroke::new(1.0, t.page_border), StrokeKind::Inside);
    SheetPlace { painter, sheet_rect, points_per_inch, fit, sheet_w: w }
}

/// Where the printable part of the sheet is on the screen.
pub(super) fn printable_margins(place: &SheetPlace, sheet: &Sheet) -> Rect {
    // Where the margins are.
    let sheet_rect = place.sheet_rect;
    let points_per_inch = place.points_per_inch;
    let to_screen =
        |x: f64, y: f64| pos2(sheet_rect.left() + x as f32 * points_per_inch as f32, sheet_rect.top() + y as f32 * points_per_inch as f32);
    Rect::from_min_max(to_screen(sheet.printable.x0, sheet.printable.y0), to_screen(sheet.printable.x1, sheet.printable.y1))
}

/// The dashed line of the sheet's margins, when there is a margin to show.
pub(super) fn draw_margins(place: &SheetPlace, t: &Tokens, printable: Rect) {
    // (A margin of a hundredth of a point is no margin: the sheet's own edge is drawn already.)
    if (printable.min - place.sheet_rect.min).length() > 0.5 || (printable.max - place.sheet_rect.max).length() > 0.5 {
        place.painter.extend(crate::edit::overlay::paint::clipped_dashes(
            place.painter.clip_rect(),
            &[printable.left_top(), printable.right_top(), printable.right_bottom(), printable.left_bottom(), printable.left_top()],
            Stroke::new(1.0, t.grid_major),
            4.0,
            3.0,
        ));
    }
}

/// The picture of the sheet, drawn at a resolution that serves its size on the screen, with what says it is being drawn or was lost.
pub(super) fn sheet_picture(app: &mut DiacraftApp, ctx: &Context, t: &Tokens, area: Rect, sheet: &Sheet, place: &SheetPlace, n: usize) {
    // The picture of the sheet, at a resolution that serves its size on the screen.
    let generation = app.ui.pictures.generation();
    let revision = app.session().revision();
    let max_side = f64::from(ctx.input(|i| i.max_texture_side) as f32);
    let ppi = crate::backstage::print::print_preview::resolution(
        f64::from(place.sheet_w),
        f64::from(ctx.pixels_per_point()),
        (sheet.width, sheet.height),
        max_side,
    );
    // The drawing is borrowed beside the preview's own state: `want` clones it only when it asks for a new sheet.
    if let Some(doc) = app.session.document() {
        let color = app.ui.print.choices.color();
        let of = (generation, revision, app.ui.print.scope_serial, app.ui.print.clock_serial);
        app.ui.print.preview.want(ctx, doc, of, n, sheet, (ppi, color));
    }
    if let Some(shown) = app.ui.print.preview.shown_for(generation, app.ui.print.scope_serial, n) {
        place.painter.image(shown.texture.id(), place.sheet_rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), t.picture_tint);
    } else if app.ui.print.preview.busy() {
        place.painter.text(place.sheet_rect.center(), Align2::CENTER_CENTER, "Drawing the sheet...", theme::font(size::LABEL), t.text_dim);
    }
    if let Some(lost) = app.ui.print.preview.lost() {
        let galley = place.painter.layout(lost.to_owned(), theme::font(size::LABEL), t.notice_text, (area.width() - 2.0 * PAD).max(40.0));
        place.painter.galley(pos2(area.center().x - galley.size().x / 2.0, area.bottom() - galley.size().y - 6.0), galley, t.notice_text);
    }
    app.note("print.sheet", place.sheet_rect, true);
}

/// The map of the sheets of the page, when it takes more than one.
pub(super) fn draw_sheet_map(app: &mut DiacraftApp, ui: &mut Ui, t: &Tokens, area: Rect, plan: &JobPlan, page_plan: &PagePlan, n: usize) {
    // The map of the sheets of the page, when it takes more than one.
    if page_plan.sheets.len() > 1 {
        app.sheet_map(ui, t, area, plan, n);
    }
}

/// The strip under the preview: the sheet control and the zoom control.
pub(super) fn draw_preview_bar(
    app: &mut DiacraftApp,
    ui: &mut Ui,
    t: &Tokens,
    pane: Rect,
    sheets: (usize, usize),
    place: &SheetPlace,
    page_name: &str,
) {
    // Under the preview.
    let bar = Rect::from_min_max(pos2(pane.left(), pane.bottom() - BAR_H), pane.right_bottom());
    app.preview_bar(ui, t, bar, sheets, place.fit, page_name);
}

/// The keys that turn the sheets, when nothing is over the page and no control has the keyboard: a dialog's sliders and lists, and a focused control, take the arrow keys and
/// Page Up and Page Down for their own.
pub(super) fn sheet_keys(app: &mut DiacraftApp, ctx: &Context, n: usize, count: usize) {
    if count > 1 && !app.is_modal_open() && ctx.memory(|m| m.focused()).is_none() {
        let (prev, next) = ctx.input_mut(|i| {
            (
                i.consume_key(egui::Modifiers::NONE, egui::Key::PageUp) || i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowLeft),
                i.consume_key(egui::Modifiers::NONE, egui::Key::PageDown) || i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowRight),
            )
        });
        if prev {
            app.go_to_sheet(n.saturating_sub(1));
        } else if next {
            app.go_to_sheet((n + 1).min(count - 1));
        }
    }
}
