//! The sections of the Page Properties tab of the Page Setup dialog.

use diacraft_engine::lengths::MEASURE_UNITS;
use egui::{RichText, Ui};

use super::{Dialog, NAME_CHARS, UNITS_LIST_HEIGHT, combo_info, draft_units, label, units_words};
use crate::help::ScreenTips as _;
use crate::window::theme::{self, Tokens, size};

/// The Name row.
pub(super) fn properties_name(ui: &mut Ui, t: &Tokens, dialog: &mut Dialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.horizontal(|ui| {
        label(ui, t, "Name");
        let response =
            ui.add(egui::TextEdit::singleline(&mut dialog.draft.name).desired_width(220.0).char_limit(NAME_CHARS).font(theme::font(size::LABEL)));
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Page name"));
        seen.push(("pagesetup.name".to_owned(), response.rect, true));
    });
    ui.add_space(4.0);
}

/// The Type row: Foreground or Background.
pub(super) fn properties_type(ui: &mut Ui, t: &Tokens, dialog: &mut Dialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    // Type: Foreground or Background. A drawing keeps a page that is not a background, so the only one may not be made one. Switching the
    // Type changes no name: a page not made yet keeps the name the dialog offered when it opened.
    ui.horizontal(|ui| {
        label(ui, t, "Type");
        let foreground = ui.radio(!dialog.draft.background, RichText::new("Foreground").font(theme::font(size::LABEL)).color(t.text));
        seen.push(("pagesetup.type.foreground".to_owned(), foreground.rect, true));
        if foreground.clicked() {
            dialog.draft.background = false;
        }
        let can = dialog.can_be_background;
        let background = ui.add_enabled(
            can,
            egui::RadioButton::new(
                dialog.draft.background,
                RichText::new("Background").font(theme::font(size::LABEL)).color(if can { t.text } else { t.text_disabled }),
            ),
        );
        seen.push(("pagesetup.type.background".to_owned(), background.rect, can));
        if !can {
            background.clone().disabled_screen_tip("A drawing keeps one page that is not a background.");
        }
        if background.clicked() {
            dialog.draft.background = true;
        }
    });
    ui.add_space(4.0);
}

/// The Background row: None, or one of the drawing's background pages.
pub(super) fn properties_background(ui: &mut Ui, t: &Tokens, dialog: &mut Dialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    // Background: None, or one of the drawing's background pages, shown behind this page's shapes. With no background page the only item is None.
    ui.horizontal(|ui| {
        label(ui, t, "Background");
        let shown_name = match dialog.draft.back_page {
            None => "None".to_owned(),
            Some(id) => dialog.backgrounds.iter().find(|(b, _)| *b == id).map_or_else(|| format!("Page {id}"), |(_, name)| name.clone()),
        };
        let combo = egui::ComboBox::from_id_salt("pagesetup.background").width(200.0).selected_text(shown_name.as_str()).show_ui(ui, |ui| {
            ui.selectable_value(&mut dialog.draft.back_page, None, "None");
            for (id, name) in &dialog.backgrounds {
                ui.selectable_value(&mut dialog.draft.back_page, Some(*id), name.as_str());
            }
        });
        combo.response.widget_info(|| combo_info(true, "Background page", &shown_name));
        seen.push(("pagesetup.background".to_owned(), combo.response.rect, true));
    });
    ui.add_space(4.0);
}

/// The Measurement units row: the twenty of the list.
pub(super) fn properties_measure_units(ui: &mut Ui, t: &Tokens, dialog: &mut Dialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    // Measurement units: the twenty of the list, live. The box shows the units the page will have; a choice is sent on OK as `page.units`.
    ui.horizontal(|ui| {
        label(ui, t, "Measurement units");
        let shown = draft_units(dialog);
        let words = units_words(shown);
        let mut chosen = shown;
        // The unit a click took, the one shown too: a choice stays when the drawing scale chosen after it would give the page another unit.
        let mut picked = None;
        // A list's popup takes its size on the frame it opens, at most the style's `default_area_size` high (400 points): the twenty rows need more, so the size is raised
        // while the box is drawn, and put back after, so that every row shows without a scroll where the window has room.
        let area = ui.ctx().global_style().spacing.default_area_size;
        ui.ctx().global_style_mut(|s| s.spacing.default_area_size.y = area.y.max(UNITS_LIST_HEIGHT));
        let combo = egui::ComboBox::from_id_salt("pagesetup.units").width(200.0).height(UNITS_LIST_HEIGHT).selected_text(words).show_ui(ui, |ui| {
            for m in &MEASURE_UNITS {
                let row = ui.selectable_value(&mut chosen, m.unit, m.name);
                if row.clicked() {
                    picked = Some(m.unit);
                }
                seen.push((format!("pagesetup.units.{}", m.name), row.rect, true));
            }
        });
        ui.ctx().global_style_mut(|s| s.spacing.default_area_size = area);
        combo.response.widget_info(|| combo_info(true, "Measurement units", words));
        seen.push(("pagesetup.units".to_owned(), combo.response.rect, true));
        combo.response.screen_tip("The units the rulers, Size & Position and the page's measurements show in. The drawing scale does not change.");
        if let Some(unit) = picked {
            dialog.draft.units = Some(unit);
        }
    });
}

/// Open page in new window for a page not made yet, and the note under the tab.
pub(super) fn properties_new_page(ui: &mut Ui, t: &Tokens, dialog: &mut Dialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    // A page not made yet: "Open page in new window", quiet and clear, since DiaCraft shows a drawing in one window.
    if dialog.fresh.is_some() {
        ui.add_space(4.0);
        ui.add_enabled_ui(false, |ui| {
            let mut open = false;
            let r = ui.checkbox(&mut open, RichText::new("Open page in new window").font(theme::font(size::LABEL)));
            seen.push(("pagesetup.new_window".to_owned(), r.rect, false));
            r.disabled_screen_tip("DiaCraft shows a drawing in one window: the new page opens in this one.");
        });
    }
    ui.add_space(4.0);
    ui.add(
        egui::Label::new(
            RichText::new("A page name is kept as typed; the page tab shows it. A background page is shown behind the shapes of the pages that name it, and its own shapes are changed on its own tab.")
                .font(theme::font(size::LABEL))
                .color(t.text_dim),
        )
        .wrap(),
    );
}
