//! The body and the creation of a template's detail on the New page.

use diacraft_engine::stencil::Units;
use egui::{CornerRadius, Rect, Sense, Stroke, StrokeKind, Ui, UiBuilder, pos2, vec2};

use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::{self, tip};

use super::{Card, number_words, paint_preview};

/// What the detail view has chosen so far: its fields, its marked variant and its picture card.
pub(super) struct DetailChoice {
    pub(super) enabled: bool,
    pub(super) selected: Units,
    pub(super) marked: usize,
    pub(super) title: String,
    pub(super) preview: Card,
}

/// What the buttons of the detail chose.
pub(super) struct DetailPressed {
    pub(super) create: bool,
    pub(super) close: bool,
}

/// The scroll area of the detail: the picture, the words, the variants and the buttons, keeping the chosen units and variant. → what the buttons chose.
pub(super) fn detail_body(app: &mut DiacraftApp, ui: &mut Ui, t: &Tokens, area: Rect, card: &Card, choice: &mut DetailChoice) -> DetailPressed {
    let (enabled, mut selected, mut marked) = (choice.enabled, choice.selected, choice.marked);
    let (mut create, mut close) = (false, false);
    ui.scope_builder(UiBuilder::new().max_rect(area), |ui| {
        egui::ScrollArea::vertical().id_salt("new_detail_scroll").auto_shrink([false, false]).show(ui, |ui| {
            let width = ui.available_width().max(1.0);
            let wide = width >= 560.0;
            let side = if wide { 220.0_f32 } else { width.min(220.0) };
            let words_w = if wide { (width - side - 28.0).max(160.0) } else { width };
            let (picture, _) = ui.allocate_exact_size(vec2(side, side * 0.8), Sense::hover());
            ui.painter().rect(picture, CornerRadius::same(6), t.backstage_tile, Stroke::new(1.0, t.tile_border), StrokeKind::Inside);
            paint_preview(ui.painter(), picture.shrink(10.0), &choice.preview);
            app.note("backstage.detail.picture", picture, true);
            let words_at = if wide { pos2(picture.right() + 28.0, picture.top()) } else { pos2(picture.left(), picture.bottom() + 14.0) };
            let words = Rect::from_min_size(words_at, vec2(words_w, 400.0));
            let inner = ui.scope_builder(UiBuilder::new().max_rect(words), |ui| {
                ui.set_width(words_w);
                ui.add(egui::Label::new(egui::RichText::new(&choice.title).font(theme::font(size::TAB + 8.0)).color(t.text)).wrap());
                ui.add_space(2.0);
                if !card.category.is_empty() {
                    ui.add(egui::Label::new(egui::RichText::new(&card.category).font(theme::font(size::LABEL + 1.0)).color(t.text_dim)).wrap());
                    ui.add_space(8.0);
                }
                if !card.description.is_empty() {
                    ui.add(egui::Label::new(egui::RichText::new(&card.description).font(theme::font(size::LABEL + 1.0)).color(t.text)).wrap());
                    ui.add_space(8.0);
                }
                for start in &card.starts {
                    let label = match start.units {
                        Units::Metric => "Metric Units",
                        Units::Us => "US Units",
                    };
                    let response = ui.radio_value(&mut selected, start.units, label);
                    app.note(format!("backstage.detail.units.{}", start.units.word()), response.rect, true);
                }
                let (w, h) = card.starts.iter().find(|v| v.units == selected).map_or(card.page, |v| v.page);
                if w > 0.0 && h > 0.0 {
                    let (w, h, unit) = match selected {
                        Units::Metric => (diacraft_units::Unit::Millimetre.from_internal(w), diacraft_units::Unit::Millimetre.from_internal(h), "mm"),
                        Units::Us => (w, h, "in"),
                    };
                    let page = format!("Page {} × {} {unit}", number_words(w), number_words(h));
                    ui.add(egui::Label::new(egui::RichText::new(page).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
                }
            });
            let mut below = inner.response.rect.bottom().max(picture.bottom()) + 18.0;
            if !card.choices.is_empty() {
                below = app.variant_tiles(ui, t, pos2(picture.left(), below), width, &card.choices, &mut marked) + 18.0;
            }
            let buttons = Rect::from_min_size(pos2(picture.left(), below), vec2(width.min(260.0), 34.0));
            for (n, (label, key, primary)) in
                [("Create", "backstage.detail.create", true), ("Close", "backstage.detail.close", false)].into_iter().enumerate()
            {
                let r = Rect::from_min_size(buttons.min + vec2(n as f32 * 100.0, 0.0), vec2(92.0, 34.0));
                let usable = enabled || !primary;
                let text = egui::RichText::new(label).font(theme::font(size::LABEL + 1.0));
                let mut button = egui::Button::new(text);
                if primary {
                    button = button.fill(t.accent_soft).stroke(Stroke::new(1.5, t.accent));
                }
                let resp = ui.put(r, button.sense(if usable { Sense::click() } else { Sense::hover() }));
                widgets::name_button(&resp, usable, label);
                app.note(key, r, usable);
                if resp.menu_tip(tip(label, usable)).clicked() && usable {
                    if primary { create = true } else { close = true }
                }
            }
            ui.allocate_rect(Rect::from_min_max(picture.min, pos2(picture.left() + width, buttons.bottom() + 8.0)), Sense::hover());
        });
    });
    app.note("backstage.detail", area, true);
    app.ui.new_page.units = Some(selected);
    app.ui.new_page.variant = card.choices.get(marked).map(|(id, _)| id.clone());
    choice.selected = selected;
    choice.marked = marked;
    DetailPressed { create, close }
}

/// Makes the drawing of the template from the detail, keeps the detail open for Setup, or closes it.
pub(super) fn create_from_detail(app: &mut DiacraftApp, ui: &Ui, card: &Card, choice: &DetailChoice, pressed: DetailPressed) {
    if pressed.create {
        // The detail stays open until the drawing is made: a question about unsaved changes can still be cancelled, and Cancel leaves the detail as it was.
        if let Some(setup) = crate::backstage::startup_wizard::Setup::new(app, &card.id, choice.selected, None) {
            app.ui.new_page.wizard = Some(setup);
            app.ui.backstage = None;
        } else {
            // The first variant is the template's own drawing, which needs no word.
            let variant = card.choices.get(choice.marked).filter(|_| choice.marked > 0).map(|(id, _)| id.clone());
            app.ask_then(ui.ctx(), crate::files::save::Then::Template(card.id.clone(), choice.selected, variant));
        }
    } else if pressed.close {
        app.ui.new_page.detail = None;
    }
}
