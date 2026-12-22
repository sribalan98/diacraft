//! The modal sections, keys, notes and apply of the Page Setup dialog.

use egui::{Context, Key, Modifiers, RichText, Ui};

use super::dialog_tab::DialogTab;
use super::{Dialog, SizeOption, alt_text, preview, print_tab, properties_tab, routing, scale_tab, size_tab, tab_strip};
use crate::app::DiacraftApp;
use crate::window::theme::{self, Tokens, size};

/// What a frame of the Page Setup dialog asked: OK, Apply or Cancel.
#[derive(Default)]
pub(super) struct Pressed {
    ok: bool,
    apply: bool,
    cancel: bool,
}

impl DiacraftApp {
    /// Size to fit drawing contents: the fitted page the Preview shows, read again only when the drawing or the draft's scale changes.
    pub(super) fn read_page_setup_fit(&mut self, dialog: &mut Dialog) {
        if dialog.draft.size_option == SizeOption::Fit {
            let k = preview::units_per_inch(dialog);
            let read_for = (self.session.revision(), k);
            if dialog.fitted.is_none_or(|(known, _)| known != read_for) {
                let size = self
                    .session
                    .document()
                    .and_then(|doc| diacraft_engine::draw::plan_fit(doc, dialog.page, Some(k)).ok().flatten())
                    .map(|plan| (plan.width, plan.height));
                dialog.fitted = Some((read_for, size));
            }
        }
    }

    /// Notes the rects the dialog drew, for the control channel.
    pub(super) fn note_page_setup_seen(&mut self, seen: Vec<(String, egui::Rect, bool)>) {
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
    }

    /// Puts the dialog back, applies what was pressed and draws the Spacing dialog last.
    pub(super) fn finish_page_setup(&mut self, ctx: &Context, t: Tokens, dialog: Dialog, press: Pressed) {
        self.ui.page_setup.dialog = Some(dialog);
        if press.cancel {
            self.close_page_setup();
        } else if press.ok {
            self.apply_page_setup(true);
        } else if press.apply {
            self.apply_page_setup(false);
        }
        // The Spacing dialog is drawn last, so that it is the one on top.
        self.routing_spacing_dialog(ctx, t);
    }
}

/// The title and the row of tabs.
pub(super) fn page_setup_header(ui: &mut Ui, t: &Tokens, dialog: &mut Dialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.label(RichText::new("Page Setup").font(theme::font(size::TAB + 1.0)).color(t.text));
    ui.add_space(6.0);
    tab_strip(ui, t, dialog, seen);
    ui.add_space(6.0);
}

/// The scroll area of the chosen tab's controls.
pub(super) fn page_setup_content(
    ui: &mut Ui,
    t: &Tokens,
    dialog: &mut Dialog,
    seen: &mut Vec<(String, egui::Rect, bool)>,
    width: f32,
    content_h: f32,
) {
    // **The content is as tall for every tab**, and so is each list in it: a dialog that changes its size as its parts find theirs takes
    // several frames to settle in the middle of the window (and a scroll area left to shrink stays as small as it first saw its rows).
    let list_h = (content_h * 0.5).clamp(70.0, 190.0);
    let content = egui::ScrollArea::vertical()
        .id_salt("page_setup_content")
        .min_scrolled_height(content_h)
        .max_height(content_h)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_width(width - 14.0);
            match dialog.tab {
                // The three tabs with the Preview: it sits at the right of their controls, or under them in a narrow dialog.
                DialogTab::PrintSetup => preview::beside(ui, t, dialog, seen, |ui, d, seen| print_tab(ui, t, d, list_h, seen)),
                DialogTab::PageSize => preview::beside(ui, t, dialog, seen, |ui, d, seen| size_tab(ui, t, d, seen)),
                DialogTab::DrawingScale => preview::beside(ui, t, dialog, seen, |ui, d, seen| scale_tab(ui, t, d, seen)),
                DialogTab::PageProperties => properties_tab(ui, t, dialog, seen),
                DialogTab::LayoutAndRouting => routing::tab(ui, t, dialog, seen),
                DialogTab::AltText => alt_text::tab(ui, t, dialog, seen),
            }
        });
    seen.push(("pagesetup.content".to_owned(), content.inner_rect, true));
    ui.add_space(6.0);
}

/// The refusal of OK, when there is one.
pub(super) fn page_setup_error(ui: &mut Ui, t: &Tokens, dialog: &Dialog) {
    if let Some(error) = &dialog.error {
        ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
        ui.add_space(4.0);
    }
}

/// Help, OK, Apply and Cancel.
pub(super) fn page_setup_buttons(ui: &mut Ui, dialog: &Dialog, seen: &mut Vec<(String, egui::Rect, bool)>, press: &mut Pressed) {
    ui.horizontal(|ui| {
        crate::window::widgets::dialog_help(ui, "page_setup", Some(dialog.tab.name()));
        let can_apply = dialog.can_apply();
        for (label, key, enabled) in [("OK", "pagesetup.ok", true), ("Apply", "pagesetup.apply", can_apply), ("Cancel", "pagesetup.cancel", true)] {
            let words = RichText::new(label).font(theme::font(size::LABEL));
            let button = ui.add_enabled(enabled, egui::Button::new(words).min_size(egui::vec2(84.0, 26.0)));
            seen.push((key.to_owned(), button.rect, enabled));
            if button.clicked() {
                match key {
                    "pagesetup.ok" => press.ok = true,
                    "pagesetup.apply" => press.apply = true,
                    _ => press.cancel = true,
                }
            }
        }
    });
}

/// Escape and Enter, when no list or the Spacing dialog takes them.
pub(super) fn page_setup_keys(ctx: &Context, typing: bool, list_open: bool, spacing_open: bool, press: &mut Pressed) {
    if !list_open && !spacing_open {
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            press.cancel = true;
        }
        if !typing && crate::window::widgets::take_default_enter(ctx) {
            press.ok = true;
        }
    }
}
