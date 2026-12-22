//! The sections of the Print view's settings column.

use std::sync::Arc;

use diacraft_engine::print::JobPlan;
use egui::{Align2, CornerRadius, Rect, Sense, Stroke, StrokeKind, Ui, vec2};

use super::Glyph;
use crate::app::DiacraftApp;
use crate::backstage::print::{Destination, Duplex, MAX_COPIES};
use crate::help::ScreenTips as _;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::{self, name_button, paint_button_bg, tip};

/// Print, or Cancel while a print goes, with the copies beside it.
pub(super) fn print_or_cancel(app: &mut DiacraftApp, ui: &mut Ui, t: &Tokens, to_pdf: bool, running: bool) {
    let ctx = ui.ctx().clone();
    // Print, or Cancel while it goes.
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(124.0, 48.0), Sense::hover());
        if running {
            let resp = ui.interact(r, ui.scope_id().with("print_cancel"), Sense::click());
            name_button(&resp, true, "Cancel");
            paint_button_bg(ui, r, &resp, true, false, t, 6);
            ui.painter().rect_stroke(r, CornerRadius::same(6), Stroke::new(1.0, t.input_border), StrokeKind::Inside);
            ui.painter().text(r.center(), Align2::CENTER_CENTER, "Cancel", theme::font(size::TAB + 1.0), t.text);
            app.note("print.cancel", r, true);
            if resp.menu_tip("Stop the print before it reaches the printer").clicked() {
                app.cancel_print();
            }
        } else {
            let enabled = app.can_print();
            let label = if to_pdf { "Save as PDF" } else { "Print" };
            let resp = ui.interact(r, ui.scope_id().with("print_start"), if enabled { Sense::click() } else { Sense::hover() });
            name_button(&resp, enabled, label);
            let fill = match (enabled, resp.hovered()) {
                (false, _) => t.panel_header_fill,
                (true, true) => t.accent_hover,
                (true, false) => t.accent,
            };
            ui.painter().rect_filled(r, CornerRadius::same(6), fill);
            ui.painter().text(
                r.center(),
                Align2::CENTER_CENTER,
                label,
                theme::font(size::TAB + 2.0),
                if enabled { t.accent_text } else { t.text_disabled },
            );
            app.keytips_row("print.start", resp.id, enabled);
            app.note("print.start", r, enabled);
            if resp.menu_tip(tip(label, enabled)).clicked() && enabled {
                app.begin_print(&ctx, None);
            }
        }
        ui.add_space(8.0);
        // Copies: less, the number, more.
        ui.vertical(|ui| {
            ui.label(egui::RichText::new("Copies").font(theme::font(size::LABEL)).color(t.text_dim));
            let copies = app.ui.print.choices.copies;
            let (row, _) = ui.allocate_exact_size(vec2(96.0, 26.0), Sense::hover());
            let editable = !to_pdf && !running;
            let (down, up) =
                (Rect::from_min_size(row.min, vec2(26.0, 26.0)), Rect::from_min_size(row.right_top() - vec2(26.0, 0.0), vec2(26.0, 26.0)));
            if app.glyph_button(ui, t, down, ("print.copies.down", "Fewer copies"), Glyph::Minus, editable && copies > 1) {
                app.ui.print.choices.copies = copies - 1;
            }
            if app.glyph_button(ui, t, up, ("print.copies.up", "More copies"), Glyph::Plus, editable && copies < MAX_COPIES) {
                app.ui.print.choices.copies = copies + 1;
            }
            let colour = widgets::label_colour(t, editable);
            ui.painter().text(row.center(), Align2::CENTER_CENTER, copies.to_string(), theme::font(size::TAB + 1.0), colour);
            // Its key puts the keyboard on More copies, or on Fewer copies once there are as many as there can be.
            let button = if copies < MAX_COPIES { "print.copies.up" } else { "print.copies.down" };
            app.keytips_row("print.copies", ui.scope_id().with(button), editable);
            app.note("print.copies", row, editable);
        });
    });
    ui.add_space(12.0);
}

/// The printer: its name, Refresh, and the list or what stands in for it.
pub(super) fn printer_section(app: &mut DiacraftApp, ui: &mut Ui, t: &Tokens, running: bool) {
    // The printer.
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new("Printer").font(theme::font(size::TAB)).color(t.text));
        if app.ui.print.service.is_some() {
            let (r, _) = ui.allocate_exact_size(vec2(64.0, 20.0), Sense::hover());
            let resp = ui.interact(r, ui.scope_id().with("print_refresh"), Sense::click());
            name_button(&resp, !app.ui.print.printers_loading(), "Refresh");
            let enabled = !app.ui.print.printers_loading() && !running;
            ui.painter().text(
                r.center(),
                Align2::CENTER_CENTER,
                "Refresh",
                theme::font(size::LABEL),
                if enabled { t.accent } else { t.text_disabled },
            );
            app.note("print.refresh", r, enabled);
            if resp.menu_tip("List the printers again").clicked() && enabled {
                app.ui.print.forget_printers();
            }
        }
    });
    app.printer_choice(ui, t, running);
    ui.add_space(14.0);
}

/// The settings: Print What, Custom Print's pages, Collation and Two-sided printing.
pub(super) fn print_what_section(app: &mut DiacraftApp, ui: &mut Ui, t: &Tokens, running: bool) {
    // The settings: Print What, then Custom Print's pages.
    ui.label(egui::RichText::new("Settings").font(theme::font(size::TAB)).color(t.text));
    ui.add_space(4.0);
    if let Some(range) = app.print_what(ui, t, running) {
        app.choose_print_range(range);
    }
    ui.add_space(4.0);
    app.custom_pages(ui, t, running);
    ui.add_space(8.0);
    let for_printer = matches!(app.ui.print.choices.destination, Some(Destination::Printer(_))) && !running;
    app.collation(ui, for_printer);
    ui.add_space(8.0);
    ui.label(egui::RichText::new("Two-sided printing").font(theme::font(size::LABEL)).color(t.text_dim));
    let mut duplex = app.ui.print.choices.duplex;
    let mut items: Vec<(Duplex, Rect)> = Vec::new();
    let width = (ui.available_width() - 4.0).max(60.0);
    let combo = ui
        .add_enabled_ui(for_printer, |ui| {
            egui::ComboBox::from_id_salt("print_duplex")
                .selected_text(egui::RichText::new(duplex.label()).font(theme::font(size::LABEL)))
                .width(width)
                .show_ui(ui, |ui| {
                    for d in Duplex::ALL {
                        let r = ui.selectable_value(&mut duplex, d, egui::RichText::new(d.label()).font(theme::font(size::LABEL)));
                        items.push((d, r.rect));
                    }
                })
        })
        .inner;
    let combo_enabled = for_printer;
    combo.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, combo_enabled, "Two-sided printing"));
    app.note("print.duplex", combo.response.rect, combo_enabled);
    for (d, r) in items {
        app.note(format!("print.duplex.{}", d.word()), r, combo_enabled);
    }
    if for_printer && duplex != app.ui.print.choices.duplex {
        app.ui.print.choices.duplex = duplex;
    }
    ui.add_space(8.0);
}

/// Colour or black and white, for a printer and for Save as PDF alike.
pub(super) fn colour_section(app: &mut DiacraftApp, ui: &mut Ui, t: &Tokens, running: bool) {
    // Colour or black and white: for a printer and for Save as PDF alike (a PDF is what a printer would be given), and the preview follows it.
    let colour = app.ui.print.choices.color().word();
    let colours = [("color", "Color"), ("grayscale", "Black and white")];
    if let Some(key) = app.segmented(ui, t, "print.color", &colours, colour, !running) {
        app.ui.print.choices.grayscale = key == "grayscale";
    }
    ui.add_space(16.0);
}

/// What the page on view says of its paper: the paper, the way it is held, the scale and the sheets.
pub(super) fn paper_section(app: &mut DiacraftApp, ui: &mut Ui, t: &Tokens, plan: &Result<Arc<JobPlan>, String>) {
    // What the page says of its paper.
    ui.label(egui::RichText::new("Paper").font(theme::font(size::TAB)).color(t.text));
    ui.add_space(2.0);
    match plan {
        Ok(plan) => {
            for line in super::summary(plan, app.ui.print.sheet) {
                ui.add(egui::Label::new(egui::RichText::new(line).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
            }
        }
        Err(why) => {
            ui.add(egui::Label::new(egui::RichText::new(why).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
        }
    }
    ui.add_space(2.0);
    ui.add(
        egui::Label::new(
            egui::RichText::new("Paper, orientation, margins and scale are the page's own: Page Setup changes them.")
                .font(theme::font(size::GROUP))
                .color(t.text_disabled),
        )
        .wrap(),
    );
}

/// The links to the page's own paper, orientation and scale and the header and footer, and what the last print said.
pub(super) fn page_setup_section(app: &mut DiacraftApp, ui: &mut Ui, t: &Tokens) {
    // The page's own paper, orientation and scale are changed in the Page Setup dialog, which opens over this view. Edit Header & Footer
    // comes first, as R23 has them, and opens the separate document-wide print settings.
    ui.add_space(4.0);
    let can_set_up = app.command_enabled("window.pageSetup").is_ok();
    let can_edit_header_footer = app.command_enabled("window.headerFooter").is_ok();
    let (header_footer, set_up) = ui
        .horizontal_wrapped(|ui| {
            let header_footer = ui
                .add_enabled(
                    can_edit_header_footer,
                    egui::Button::new(egui::RichText::new("Edit Header & Footer").font(theme::font(size::LABEL))).min_size(egui::vec2(140.0, 24.0)),
                )
                .disabled_menu_tip("Open a drawing to edit its print header and footer.");
            let set_up = ui.add_enabled(
                can_set_up,
                egui::Button::new(egui::RichText::new("Page Setup...").font(theme::font(size::LABEL))).min_size(egui::vec2(110.0, 24.0)),
            );
            (header_footer, set_up)
        })
        .inner;
    app.keytips_row("print.headerFooter", header_footer.id, can_edit_header_footer);
    app.keytips_row("print.page_setup", set_up.id, can_set_up);
    app.note("print.headerFooter", header_footer.rect, can_edit_header_footer);
    if header_footer.clicked()
        && let Err(e) = app.execute("window.headerFooter", &serde_json::json!({}))
    {
        app.set_notice(&e.to_string());
    }
    app.note("print.page_setup", set_up.rect, can_set_up);
    if set_up.clicked()
        && let Err(e) = app.execute("window.pageSetup", &serde_json::json!({"tab": "Print Setup"}))
    {
        app.set_notice(&e.to_string());
    }
    if let Some(outcome) = app.ui.print.outcome.clone() {
        ui.add_space(10.0);
        ui.add(egui::Label::new(egui::RichText::new(outcome).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
    }
}
