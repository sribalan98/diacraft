//! The Print view of the File view: the settings in a column at the left and the preview of the sheets filling the right, with a sheet
//! control and a zoom control under the preview.
//!
//! The settings are the printer (the system's, or Save as PDF), copies, what to print, collation, two-sided printing and colour or black
//! and white (and "Print range"; Print What and Collation as
//! has them), and under them the page on view's own paper, orientation, scale and sheets, which Page
//! Setup sets. The printer list's Add Printer... row and Print to File toggle are drawn quiet, with a tip that says why. The preview
//! (`print_preview.rs`) shows one sheet at a time as a printer would be given it, with a map of a page's sheets that a click moves
//! through; dragging pans a sheet larger than the preview. Below [`WIDE_FROM`] points of width the preview goes under the settings.

mod preview;
mod settings;
mod sheet_lines;

use preview::{draw_margins, draw_preview_bar, draw_sheet_map, place_sheet, printable_margins, sheet_keys, sheet_picture};
use settings::{colour_section, page_setup_section, paper_section, print_or_cancel, print_what_section, printer_section};

use std::sync::Arc;

use diacraft_engine::print::JobPlan;
use egui::{Align2, CornerRadius, Rect, Response, Sense, Stroke, StrokeKind, Ui, UiBuilder, pos2, vec2};

use crate::app::DiacraftApp;
use crate::backstage::print::{Destination, MAX_ZOOM, MIN_ZOOM, PageRange, Spinner, spin};
use crate::help::ScreenTips as _;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::{self, name_button, name_toggle, paint_button_bg, tip};

/// What the quiet controls' tips say: why DiaCraft does not do it yet.
const ADD_PRINTER_TIP: &str =
    "Add Printer...: DiaCraft does not add printers yet. Add one in your system's settings, then press Refresh (not available yet)";

const PRINT_TO_FILE_TIP: &str =
    "Print to File: DiaCraft does not write a printer's own file yet. Save as PDF writes what a printer would be given (not available yet)";

/// The settings column's width when the view is wide, and the width from which it is.
const SETTINGS_W: f32 = 300.0;
pub(crate) const WIDE_FROM: f32 = 700.0;

/// The height of the strip of controls under the preview, and the room round the sheet in it.
const BAR_H: f32 = 40.0;
const PAD: f32 = 16.0;

/// The preview's height when it sits under the settings.
const STACKED_PREVIEW_H: f32 = 420.0;

/// Points to an inch at 100% zoom: what a screen calls an inch.
const POINTS_PER_INCH_AT_100: f64 = 96.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Glyph {
    Prev,
    Next,
    Minus,
    Plus,
}

impl DiacraftApp {
    /// A small square control with a drawn face. Noted as `name`.
    fn glyph_button(&mut self, ui: &mut Ui, t: &Tokens, rect: Rect, (name, label): (&str, &str), glyph: Glyph, enabled: bool) -> bool {
        let resp = ui.interact(rect, ui.scope_id().with(name), if enabled { Sense::click() } else { Sense::hover() });
        name_button(&resp, enabled, label);
        paint_button_bg(ui, rect, &resp, enabled, false, t, 4);
        paint_glyph(ui, rect, glyph, if enabled { t.icon_ink } else { t.icon_ink_disabled });
        self.note(name, rect, enabled);
        resp.menu_tip(tip(label, enabled)).clicked() && enabled
    }

    /// A row of buttons, one pressed. Each is noted as `name.key`. → the key pressed.
    fn segmented(
        &mut self,
        ui: &mut Ui,
        t: &Tokens,
        name: &str,
        options: &[(&'static str, &str)],
        current: &str,
        enabled: bool,
    ) -> Option<&'static str> {
        let (row, _) = ui.allocate_exact_size(vec2(ui.available_width().max(60.0), 28.0), Sense::hover());
        let each = row.width() / options.len().max(1) as f32;
        let mut chosen = None;
        for (i, (key, label)) in options.iter().enumerate() {
            let r = Rect::from_min_size(row.min + vec2(each * i as f32, 0.0), vec2(each - 2.0, row.height()));
            let resp = ui.interact(r, ui.scope_id().with((name, *key)), if enabled { Sense::click() } else { Sense::hover() });
            let selected = *key == current;
            name_toggle(&resp, enabled, selected, label);
            ui.painter().rect_filled(r, CornerRadius::same(4), t.input_fill);
            ui.painter().rect_stroke(r, CornerRadius::same(4), Stroke::new(1.0, t.input_border), StrokeKind::Inside);
            paint_button_bg(ui, r, &resp, enabled, selected, t, 4);
            ui.painter().text(r.center(), Align2::CENTER_CENTER, *label, theme::font(size::LABEL), widgets::label_colour(t, enabled));
            self.note(format!("{name}.{key}"), r, enabled);
            if resp.menu_tip(tip(label, enabled)).clicked() && enabled {
                chosen = Some(*key);
            }
        }
        chosen
    }

    /// The Print page: settings and preview.
    pub(crate) fn print_page(&mut self, ui: &mut Ui, t: &Tokens, body: Rect) {
        let ctx = ui.ctx().clone();
        self.print_list_printers(&ctx);
        self.ui.print.preview.poll(&ctx);
        ui.painter().text(body.left_top(), Align2::LEFT_TOP, "Print", theme::font(26.0), t.text);
        let content = Rect::from_min_max(body.left_top() + vec2(0.0, 48.0), body.right_bottom());
        if self.session().document().is_none() {
            ui.painter().text(
                content.left_top() + vec2(0.0, 8.0),
                Align2::LEFT_TOP,
                "There is no drawing to print.",
                theme::font(size::TAB + 1.0),
                t.text_disabled,
            );
            return;
        }
        let plan = self.print_plan();
        if content.width() >= WIDE_FROM {
            let settings = Rect::from_min_size(content.min, vec2(SETTINGS_W, content.height()));
            let preview = Rect::from_min_max(pos2(settings.right() + 28.0, content.top()), pos2(content.right(), content.bottom() - 8.0));
            ui.scope_builder(UiBuilder::new().max_rect(settings), |ui| {
                egui::ScrollArea::vertical().id_salt("print_settings").auto_shrink([false, false]).show(ui, |ui| {
                    ui.set_width(SETTINGS_W - 12.0);
                    self.print_settings(ui, t, &plan);
                });
            });
            self.print_preview_pane(ui, t, preview, &plan);
        } else {
            ui.scope_builder(UiBuilder::new().max_rect(content), |ui| {
                egui::ScrollArea::vertical().id_salt("print_stacked").auto_shrink([false, false]).show(ui, |ui| {
                    ui.set_width((content.width() - 12.0).max(120.0));
                    self.print_settings(ui, t, &plan);
                    ui.add_space(12.0);
                    let (preview, _) = ui.allocate_exact_size(vec2(ui.available_width().max(120.0), STACKED_PREVIEW_H), Sense::hover());
                    self.print_preview_pane(ui, t, preview, &plan);
                    ui.add_space(8.0);
                });
            });
        }
    }

    fn print_settings(&mut self, ui: &mut Ui, t: &Tokens, plan: &Result<Arc<JobPlan>, String>) {
        let to_pdf = self.ui.print.choices.destination == Some(Destination::Pdf);
        let running = self.printing_now();
        print_or_cancel(self, ui, t, to_pdf, running);
        printer_section(self, ui, t, running);
        print_what_section(self, ui, t, running);
        colour_section(self, ui, t, running);
        paper_section(self, ui, t, plan);
        page_setup_section(self, ui, t);
    }

    /// **Print What**: the five choices, one under another, the chosen one pressed. Print Selection is quiet with nothing selected on the page
    /// on view. Each is noted as `print.pages.<word>`. → the choice pressed.
    fn print_what(&mut self, ui: &mut Ui, t: &Tokens, running: bool) -> Option<PageRange> {
        let current = self.ui.print.choices.range;
        let selected_here = self.selection_here().is_some();
        let mut chosen = None;
        for range in PageRange::ALL {
            let enabled = !running && (range != PageRange::Selection || selected_here);
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width().max(60.0), 26.0), Sense::hover());
            let resp = ui.interact(r, ui.scope_id().with(("print_what", range.word())), if enabled { Sense::click() } else { Sense::hover() });
            let selected = range == current;
            name_toggle(&resp, enabled, selected, range.label());
            paint_button_bg(ui, r, &resp, enabled, selected, t, 4);
            if selected {
                // A bar at the left edge marks the choice, as well as the tint.
                let bar = Rect::from_min_size(r.left_top() + vec2(0.0, 4.0), vec2(3.0, r.height() - 8.0));
                ui.painter().rect_filled(bar, CornerRadius::same(1), t.accent);
            }
            let colour = widgets::label_colour(t, enabled);
            ui.painter().text(r.left_center() + vec2(12.0, 0.0), Align2::LEFT_CENTER, range.label(), theme::font(size::LABEL), colour);
            self.note(format!("print.pages.{}", range.word()), r, enabled);
            let words = if range == PageRange::Selection && !selected_here {
                "Print Selection: select the shapes to print on the page first (nothing is selected)".to_owned()
            } else {
                range.says().to_owned()
            };
            if resp.menu_tip(words).clicked() && enabled {
                chosen = Some(range);
            }
        }
        chosen
    }

    /// Chooses what to print; the preview starts again at its first sheet.
    fn choose_print_range(&mut self, range: PageRange) {
        if self.ui.print.choices.range != range {
            self.ui.print.choices.range = range;
            self.ui.print.sheet = 0;
            self.ui.print.pan = egui::Vec2::ZERO;
        }
    }

    /// Custom Print's **Pages** and **to** spinners: both at 1 at first, each from 1 to the number of pages that print. Pages raised past
    /// to takes to with it, and to lowered under Pages takes Pages with it, so the range never runs backwards. A change to either chooses Custom
    /// Print. Noted as `print.from` and `print.to`, with `.down` and `.up`.
    fn custom_pages(&mut self, ui: &mut Ui, t: &Tokens, running: bool) {
        let count = u32::try_from(self.printable_page_count()).unwrap_or(u32::MAX).max(1);
        let (from, to) = (self.ui.print.choices.from, self.ui.print.choices.to);
        let mut next = (from, to);
        ui.horizontal(|ui| {
            for (key, label, value) in [("from", "Pages:", from), ("to", "to", to)] {
                ui.label(egui::RichText::new(label).font(theme::font(size::LABEL)).color(t.text_dim));
                let (row, _) = ui.allocate_exact_size(vec2(84.0, 24.0), Sense::hover());
                let (down, up) =
                    (Rect::from_min_size(row.min, vec2(24.0, 24.0)), Rect::from_min_size(row.right_top() - vec2(24.0, 0.0), vec2(24.0, 24.0)));
                let (down_name, up_name) = (format!("print.{key}.down"), format!("print.{key}.up"));
                let (fewer, more) = if key == "from" { ("First page lower", "First page higher") } else { ("Last page lower", "Last page higher") };
                let which = if key == "from" { Spinner::From } else { Spinner::To };
                if self.glyph_button(ui, t, down, (&down_name, fewer), Glyph::Minus, !running && value > 1) {
                    next = spin((from, to), count, which, false);
                }
                if self.glyph_button(ui, t, up, (&up_name, more), Glyph::Plus, !running && value < count) {
                    next = spin((from, to), count, which, true);
                }
                let colour = widgets::label_colour(t, !running);
                ui.painter().text(row.center(), Align2::CENTER_CENTER, value.to_string(), theme::font(size::TAB), colour);
                let resp = ui.interact(row.shrink2(vec2(24.0, 0.0)), ui.scope_id().with(("print_spin", key)), Sense::hover());
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::SpinButton, !running, format!("{label} {value}")));
                // Its key puts the keyboard on the button that raises it, or on the one that lowers it at the last page.
                let button = if value < count { up_name.as_str() } else { down_name.as_str() };
                self.keytips_row(&format!("print.{key}"), ui.scope_id().with(button), !running);
                self.note(format!("print.{key}"), row, !running);
                ui.add_space(4.0);
            }
        });
        if next != (from, to) {
            (self.ui.print.choices.from, self.ui.print.choices.to) = next;
            self.choose_print_range(PageRange::Custom);
            self.ui.print.sheet = 0;
            self.ui.print.pan = egui::Vec2::ZERO;
        }
    }

    /// **Collation**: a list of two, Collated (each copy whole, one after the other) and Uncollated (the copies of each sheet together).
    /// It counts for several copies sent to a printer. Noted as `print.collate`, and its rows as `print.collate.collated` and
    /// `print.collate.uncollated`.
    fn collation(&mut self, ui: &mut Ui, for_printer: bool) {
        let can_collate = for_printer && self.ui.print.choices.copies > 1;
        let mut collate = self.ui.print.choices.collate;
        let label = |collated: bool| if collated { "Collated" } else { "Uncollated" };
        let mut items: Vec<(&str, Rect)> = Vec::new();
        let width = (ui.available_width() - 4.0).max(60.0);
        let combo = ui
            .add_enabled_ui(can_collate, |ui| {
                egui::ComboBox::from_id_salt("print_collate")
                    .selected_text(egui::RichText::new(label(collate)).font(theme::font(size::LABEL)))
                    .width(width)
                    .show_ui(ui, |ui| {
                        for (word, collated, says) in [
                            ("collated", true, "1,2,3 1,2,3 1,2,3: each copy comes out whole, one after the other"),
                            ("uncollated", false, "1,1,1 2,2,2 3,3,3: the copies of each sheet come out together"),
                        ] {
                            let r = ui.selectable_value(&mut collate, collated, egui::RichText::new(label(collated)).font(theme::font(size::LABEL)));
                            items.push((word, r.menu_tip(says).rect));
                        }
                    })
            })
            .inner;
        let shown = label(self.ui.print.choices.collate);
        combo.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, can_collate, format!("Collation: {shown}")));
        let response = combo.response.menu_tip(if can_collate {
            "Collation: how several copies come out"
        } else {
            "Collation: only for several copies sent to a printer"
        });
        self.keytips_row("print.collate", response.id, can_collate);
        self.note("print.collate", response.rect, can_collate);
        for (word, r) in items {
            self.note(format!("print.collate.{word}"), r, can_collate);
        }
        if can_collate && collate != self.ui.print.choices.collate {
            self.ui.print.choices.collate = collate;
        }
    }

    /// The printer box and what stands in for it when there is no printer.
    fn printer_choice(&mut self, ui: &mut Ui, t: &Tokens, running: bool) {
        let loading = self.ui.print.printers_loading();
        let list: Vec<(String, String)> =
            self.ui.print.printer_list().map(|l| l.iter().map(|p| (p.name.clone(), p.shown().to_owned())).collect()).unwrap_or_default();
        let current = self.ui.print.choices.destination.clone();
        let current_text = match &current {
            Some(Destination::Printer(name)) => list.iter().find(|(n, _)| n == name).map_or_else(|| name.clone(), |(_, label)| label.clone()),
            Some(Destination::Pdf) => "Save as PDF".to_owned(),
            None if loading => "Finding printers...".to_owned(),
            None => "Choose a printer".to_owned(),
        };
        let mut next = current.clone();
        let mut items: Vec<(String, Rect)> = Vec::new();
        let mut quiet_rows: Option<(Rect, Rect)> = None;
        let enabled = !running && !loading;
        let combo = egui::ComboBox::from_id_salt("print_printer")
            .selected_text(egui::RichText::new(shown_short(&current_text)).font(theme::font(size::LABEL)))
            .width((ui.available_width() - 4.0).max(60.0))
            .show_ui(ui, |ui| {
                for (name, label) in &list {
                    let r = ui.selectable_value(
                        &mut next,
                        Some(Destination::Printer(name.clone())),
                        egui::RichText::new(shown_short(label)).font(theme::font(size::LABEL)),
                    );
                    items.push((name.clone(), r.rect));
                }
                let r = ui.selectable_value(&mut next, Some(Destination::Pdf), egui::RichText::new("Save as PDF").font(theme::font(size::LABEL)));
                items.push((crate::backstage::print::PDF_WORD.to_owned(), r.rect));
                // The list's own two rows, quiet: DiaCraft adds no printer and writes no printer's own file yet.
                ui.separator();
                let add = ui
                    .add_enabled(false, egui::Button::selectable(false, egui::RichText::new("Add Printer...").font(theme::font(size::LABEL))))
                    .disabled_menu_tip(ADD_PRINTER_TIP);
                let mut to_file = false;
                let file = ui
                    .add_enabled(false, egui::Checkbox::new(&mut to_file, egui::RichText::new("Print to File").font(theme::font(size::LABEL))))
                    .disabled_menu_tip(PRINT_TO_FILE_TIP);
                quiet_rows = Some((add.rect, file.rect));
            });
        if let Some((add, file)) = quiet_rows {
            self.note("print.addPrinter", add, false);
            self.note("print.toFile", file, false);
        }
        combo.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, enabled, "Printer"));
        self.keytips_row("print.printer", combo.response.id, enabled);
        self.note("print.printer", combo.response.rect, enabled);
        for (name, r) in items {
            self.note(format!("print.printer.{name}"), r, enabled);
        }
        if enabled && next != current {
            self.ui.print.choices.destination = next;
        }
        let words = if loading {
            "Finding printers...".to_owned()
        } else if self.ui.print.service.is_none() && self.has_file_host() {
            // The browser: a page cannot reach a printer, and a PDF is what a printer would be given: it is downloaded, and printed from where the person opens it.
            "A web page cannot reach your printer. Save as PDF downloads what a printer would be given: print that file from your PDF viewer or your browser.".to_owned()
        } else if self.ui.print.service.is_none() {
            "This window has no printers. Save as PDF writes what a printer would be given.".to_owned()
        } else if list.is_empty() {
            "No printer was found. Save as PDF writes what a printer would be given.".to_owned()
        } else {
            String::new()
        };
        if !words.is_empty() {
            ui.add(egui::Label::new(egui::RichText::new(words).font(theme::font(size::GROUP)).color(t.text_dim)).wrap());
        }
    }

    /// The preview: the sheet, its map, and the controls under it.
    fn print_preview_pane(&mut self, ui: &mut Ui, t: &Tokens, pane: Rect, plan: &Result<Arc<JobPlan>, String>) {
        let ctx = ui.ctx().clone();
        let area = Rect::from_min_max(pane.min, pos2(pane.right(), pane.bottom() - BAR_H));
        ui.painter().rect_filled(pane, CornerRadius::same(4), t.canvas_fill);
        self.note("print.preview", area, true);
        let plan = match plan {
            Ok(plan) => Arc::clone(plan),
            Err(why) => {
                let galley = ui.painter().layout(why.clone(), theme::font(size::TAB), t.notice_text, (area.width() - 2.0 * PAD).max(40.0));
                ui.painter().galley(area.center() - galley.size() / 2.0, galley, t.notice_text);
                return;
            }
        };
        let count = plan.sheet_count();
        if self.ui.print.sheet >= count {
            self.ui.print.sheet = count.saturating_sub(1);
        }
        let n = self.ui.print.sheet;
        let Some((page_plan, sheet)) = plan.sheet(n) else { return };
        let (sheet, page_plan) = (sheet.clone(), page_plan.clone());

        let place = place_sheet(self, ui, t, area, &page_plan, &sheet);
        let printable = printable_margins(&place, &sheet);
        draw_margins(&place, t, printable);
        sheet_picture(self, &ctx, t, area, &sheet, &place, n);
        draw_sheet_map(self, ui, t, area, plan.as_ref(), &page_plan, n);
        draw_preview_bar(self, ui, t, pane, (n, count), &place, &page_plan.name);
        sheet_keys(self, &ctx, n, count);
    }

    pub(crate) fn go_to_sheet(&mut self, n: usize) {
        if self.ui.print.sheet != n {
            self.ui.print.sheet = n;
            self.ui.print.pan = egui::Vec2::ZERO;
        }
    }

    /// The tiles of the page on view as small squares at the corner of the preview: the sheet on view marked, and a click goes to a sheet.
    fn sheet_map(&mut self, ui: &mut Ui, t: &Tokens, area: Rect, plan: &JobPlan, current: usize) {
        let Some((page_plan, _)) = plan.sheet(current) else { return };
        let cell = map_cell(page_plan);
        let size = map_size(page_plan);
        let origin = pos2(area.right() - size.x - 14.0, area.top() + 14.0);
        let frame = Rect::from_min_size(origin, size).expand(5.0);
        ui.painter().rect(frame, CornerRadius::same(4), t.panel_fill, Stroke::new(1.0, t.separator), StrokeKind::Inside);
        for sheet in &page_plan.sheets {
            let r = Rect::from_min_size(origin + vec2(cell * sheet.col as f32, cell * sheet.row as f32), vec2(cell - 2.0, cell - 2.0));
            let resp = ui.interact(r, ui.scope_id().with(("print_map", sheet.number)), Sense::click());
            let selected = sheet.number == current;
            let number = sheet_number(sheet.number);
            name_toggle(&resp, true, selected, &format!("Sheet {number}"));
            let fill = if selected {
                t.accent
            } else if resp.hovered() {
                t.hover
            } else {
                t.page_fill
            };
            ui.painter().rect(r, CornerRadius::same(2), fill, Stroke::new(1.0, if selected { t.accent } else { t.page_border }), StrokeKind::Inside);
            self.note(format!("print.map.{number}"), r, true);
            if resp.menu_tip(format!("Sheet {number} (column {}, row {})", sheet.col + 1, sheet.row + 1)).clicked() {
                self.go_to_sheet(sheet.number);
            }
        }
    }

    /// The strip under the preview: the sheet control at the left and the zoom control at the right.
    fn preview_bar(&mut self, ui: &mut Ui, t: &Tokens, bar: Rect, (n, count): (usize, usize), fit: f64, page_name: &str) {
        let y = bar.center().y;
        let square = |x: f32| Rect::from_center_size(pos2(x, y), vec2(28.0, 28.0));
        let mut x = bar.left() + 16.0;
        if self.glyph_button(ui, t, square(x), ("print.prev", "Previous sheet"), Glyph::Prev, n > 0) {
            self.go_to_sheet(n - 1);
        }
        x += 36.0;
        let label = format!("{} of {}", sheet_number(n), count);
        let font = theme::font(size::LABEL + 1.0);
        let width = widgets::text_width(ui, &label, &font);
        ui.painter().text(pos2(x - 14.0, y), Align2::LEFT_CENTER, &label, font, t.text);
        self.note("print.sheetnumber", Rect::from_min_size(pos2(x - 14.0, y - 10.0), vec2(width, 20.0)), true);
        x += width + 8.0;
        if self.glyph_button(ui, t, square(x), ("print.next", "Next sheet"), Glyph::Next, n + 1 < count) {
            self.go_to_sheet(n + 1);
        }
        // Which page the sheet is of, when there is room for it.
        let free_from = x + 26.0;
        let zoom_w = 250.0;
        let room = bar.right() - zoom_w - free_from;
        if room > 60.0 {
            let font = theme::font(size::GROUP);
            let clipped = ui.painter().with_clip_rect(Rect::from_min_size(pos2(free_from, bar.top()), vec2(room, bar.height())));
            clipped.text(pos2(free_from, y), Align2::LEFT_CENTER, shown_short(page_name), font, t.text_dim);
        }
        // Zoom: smaller, how much, larger, and the whole sheet.
        let percent = self.ui.print.zoom.unwrap_or(fit / POINTS_PER_INCH_AT_100 * 100.0);
        let mut zx = bar.right() - zoom_w + 16.0;
        if self.glyph_button(ui, t, square(zx), ("print.zoomOut", "Zoom out"), Glyph::Minus, percent > MIN_ZOOM + 0.5) {
            self.ui.print.zoom = Some((percent / 1.25).clamp(MIN_ZOOM, MAX_ZOOM));
            self.ui.print.pan = egui::Vec2::ZERO;
        }
        zx += 36.0;
        let text = format!("{}%", percent.round() as i64);
        ui.painter().text(pos2(zx + 14.0, y), Align2::CENTER_CENTER, &text, theme::font(size::LABEL + 1.0), t.text);
        self.note("print.zoomPercent", Rect::from_center_size(pos2(zx + 14.0, y), vec2(48.0, 20.0)), true);
        zx += 42.0;
        if self.glyph_button(ui, t, square(zx), ("print.zoomIn", "Zoom in"), Glyph::Plus, percent < MAX_ZOOM - 0.5) {
            self.ui.print.zoom = Some((percent * 1.25).clamp(MIN_ZOOM, MAX_ZOOM));
            self.ui.print.pan = egui::Vec2::ZERO;
        }
        zx += 46.0;
        let fit_rect = Rect::from_center_size(pos2(zx + 10.0, y), vec2(56.0, 28.0));
        let resp: Response = ui.interact(fit_rect, ui.scope_id().with("print_fit"), Sense::click());
        name_toggle(&resp, true, self.ui.print.zoom.is_none(), "Fit the sheet");
        paint_button_bg(ui, fit_rect, &resp, true, self.ui.print.zoom.is_none(), t, 4);
        ui.painter().text(fit_rect.center(), Align2::CENTER_CENTER, "Fit", theme::font(size::LABEL), t.text);
        self.keytips_row("print.fit", resp.id, true);
        self.note("print.fit", fit_rect, true);
        if resp.menu_tip("Show the whole sheet").clicked() {
            self.ui.print.zoom = None;
            self.ui.print.pan = egui::Vec2::ZERO;
        }
    }
}

/// Draws a small control's face in `rect`.
fn paint_glyph(ui: &Ui, rect: Rect, glyph: Glyph, colour: egui::Color32) {
    let (c, ink) = (rect.center(), Stroke::new(1.6, colour));
    let p = ui.painter();
    match glyph {
        Glyph::Prev => {
            p.line_segment([c + vec2(3.0, -6.0), c + vec2(-3.0, 0.0)], ink);
            p.line_segment([c + vec2(-3.0, 0.0), c + vec2(3.0, 6.0)], ink);
        }
        Glyph::Next => {
            p.line_segment([c + vec2(-3.0, -6.0), c + vec2(3.0, 0.0)], ink);
            p.line_segment([c + vec2(3.0, 0.0), c + vec2(-3.0, 6.0)], ink);
        }
        Glyph::Minus => {
            p.line_segment([c + vec2(-6.0, 0.0), c + vec2(6.0, 0.0)], ink);
        }
        Glyph::Plus => {
            p.line_segment([c + vec2(-6.0, 0.0), c + vec2(6.0, 0.0)], ink);
            p.line_segment([c + vec2(0.0, -6.0), c + vec2(0.0, 6.0)], ink);
        }
    }
}

/// The number a person reads for the sheet `at` of a print, 0 being the first: the bar under the preview, and the names and tips of the map's squares.
fn sheet_number(at: usize) -> usize {
    at.saturating_add(1)
}

/// How large a tile of the map of a page's sheets is, in points: the whole map is about 96 points on its longer side, and each tile 10 to 26.
fn map_cell(page: &diacraft_engine::print::PagePlan) -> f32 {
    (96.0 / page.across.max(page.down).max(1) as f32).clamp(10.0, 26.0)
}

/// The size of the map of a page's sheets.
fn map_size(page: &diacraft_engine::print::PagePlan) -> egui::Vec2 {
    let cell = map_cell(page);
    vec2(cell * page.across.max(1) as f32, cell * page.down.max(1) as f32)
}

/// A name cut short for a place with little room.
fn shown_short(text: &str) -> String {
    diacraft_engine::shown(text, 48)
}

/// What the page on view says of its paper, in lines: the paper and the way it is held, the scale, and the sheets. And, for a print of several
/// pages, how many pages and sheets in all.
pub(crate) fn summary(plan: &JobPlan, sheet: usize) -> Vec<String> {
    let mut lines = Vec::new();
    if plan.pages.len() > 1 {
        lines.push(format!("{} pages, {} sheets in all.", plan.pages.len(), plan.sheet_count()));
    }
    let Some((page, on_view)) = plan.sheet(sheet) else { return lines };
    let inches = |n: f64| {
        let text = format!("{n:.2}");
        text.trim_end_matches('0').trim_end_matches('.').to_owned()
    };
    // What a print of a part or of a selection keeps of the page.
    if let Some(area) = page.area {
        lines.push(format!("The part in view: {} by {} inches of {}.", inches(area.width()), inches(area.height()), page.name));
    }
    match on_view.shapes.as_ref().map(|ids| ids.len()) {
        Some(1) => lines.push("Only the shape selected.".to_owned()),
        Some(n) => lines.push(format!("Only the {n} shapes selected.")),
        None => {}
    }
    let paper = if page.paper_known { page.paper.name.to_owned() } else { format!("{} (the paper is not one DiaCraft knows)", page.paper.name) };
    lines.push(format!(
        "{}: {paper}, {}, {} by {} inches.",
        page.name,
        page.orientation.name(),
        inches(page.sheet_size.0),
        inches(page.sheet_size.1)
    ));
    let percent = page.scale * 100.0;
    if (percent - 100.0).abs() < 0.05 {
        lines.push("Prints at 100%.".to_owned());
    } else {
        lines.push(format!("Prints at {}%.", inches(percent)));
    }
    lines.extend(sheet_lines::of(page));
    lines
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/backstage/print/print_view/tests.rs"]
mod tests;
