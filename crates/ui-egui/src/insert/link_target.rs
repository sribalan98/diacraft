//! The **Hyperlink** dialog that Sub-address's **Browse...** opens over the Hyperlinks dialog ((a) and (b)): a **Page** of the drawing,
//! a **Shape** by its name, and the **Zoom** a follow shows the page at.
//!
//! OK writes `<page>` or `<page>/<shape>` into the Sub-address of the row the Hyperlinks dialog has chosen, and a zoom into the row's `ExtraInfo` as `zoom=<percent>`
//! (public files hold the percentage itself). Cancel and Escape change nothing. Neither sends a command: the draft goes when the Hyperlinks dialog's
//! OK is pressed.
//!
//! The picker opens on the page and shape the Sub-address names, else on the first page, and on the zoom the row's `ExtraInfo` asks for. An `ExtraInfo` that is no zoom is kept unless the
//! person chooses from the Zoom list: Default Zoom then takes a `zoom=` away.

mod target_picker;
mod zoom;

pub(crate) use target_picker::{TargetPicker, zoom_of};

use zoom::Zoom;

use egui::{Context, Id, Key, Modifiers, RichText, TextEdit, Ui, vec2};

use crate::app::DiacraftApp;
use crate::insert::links::{MAX_CHARS, heading};
use crate::window::theme::{self, Tokens, size};

/// The Zoom list, in the order it is shown (R24 (b)). **Provisional**: the order on screen was not read, and what Page and Width write is unknown, so DiaCraft lists them greyed.
/// Both are decided here and nowhere else.
const ZOOM_LIST: [Zoom; 9] = [
    Zoom::Default,
    Zoom::NotRead("Page"),
    Zoom::NotRead("Width"),
    Zoom::Percent(50),
    Zoom::Percent(75),
    Zoom::Percent(100),
    Zoom::Percent(150),
    Zoom::Percent(200),
    Zoom::Percent(400),
];

/// How the person ended the picker.
enum End {
    Ok,
    Cancel,
}

impl DiacraftApp {
    /// The Hyperlink picker, drawn over the Hyperlinks dialog while that dialog holds one, and what the person does with it.
    pub(crate) fn link_target_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(dialog) = self.ui.insert.links.as_mut() else { return };
        let Some(mut picker) = dialog.target.take() else { return };
        let pages = dialog.pages.clone();
        let end = self.show_link_target(ctx, t, &mut picker, &pages);
        let Some(dialog) = self.ui.insert.links.as_mut() else { return };
        match end {
            None => dialog.target = Some(picker),
            Some(End::Ok) => {
                if let Some(row) = dialog.rows.get_mut(dialog.selected) {
                    picker.write_into(row, &pages);
                    dialog.error = None;
                }
                ctx.request_repaint();
            }
            Some(End::Cancel) => ctx.request_repaint(),
        }
    }

    /// A frame of the picker. → how the person ended it, if they did.
    fn show_link_target(&mut self, ctx: &Context, t: Tokens, picker: &mut TargetPicker, pages: &[String]) -> Option<End> {
        if !picker.waited {
            picker.waited = true;
            ctx.request_repaint();
            return None;
        }
        let width = (ctx.content_rect().width() - 80.0).clamp(240.0, 340.0);
        let (mut ok, mut cancel) = (false, false);
        // Asked before the lists are drawn: Escape closes an open list and is not the dialog's.
        let list_open = egui::Popup::is_any_open(ctx);
        let typing = ctx.text_edit_focused();
        let mut seen: Vec<(String, egui::Rect, bool)> = Vec::new();
        let modal = egui::Modal::new(Id::unique("hyperlink_target_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            ui.label(RichText::new("Hyperlink").font(theme::font(size::TAB + 1.0)).color(t.text));
            ui.add_space(8.0);
            page_list(ui, &t, picker, pages, &mut seen);
            if shape_box(ui, &t, &mut picker.shape, &mut seen) {
                ok = true;
            }
            zoom_list(ui, &t, picker, &mut seen);
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                crate::window::widgets::dialog_help(ui, "hyperlink_target", None);
                for (label, key) in [("OK", "link_target.ok"), ("Cancel", "link_target.cancel")] {
                    let b = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
                    seen.push((key.to_owned(), b.rect, true));
                    if b.clicked() {
                        if key == "link_target.ok" { ok = true } else { cancel = true }
                    }
                }
            });
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if !list_open && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            cancel = true;
        }
        if !typing && !list_open && crate::window::widgets::take_default_enter(ctx) {
            ok = true;
        }
        if cancel {
            Some(End::Cancel)
        } else if ok {
            Some(End::Ok)
        } else {
            None
        }
    }
}

/// The text of a list's item or of what a list shows.
fn words(t: &Tokens, text: &str) -> RichText {
    RichText::new(text).font(theme::font(size::LABEL)).color(t.text)
}

/// The Page list: the drawing's pages in order.
fn page_list(ui: &mut Ui, t: &Tokens, picker: &mut TargetPicker, pages: &[String], seen: &mut Vec<(String, egui::Rect, bool)>) {
    heading(ui, t, "Page");
    let shown = pages.get(picker.page).map_or("", String::as_str);
    let combo = egui::ComboBox::from_id_salt("link_target_page").selected_text(words(t, shown)).width(ui.available_width()).height(280.0);
    let list = combo.show_ui(ui, |ui| {
        for (at, name) in pages.iter().enumerate() {
            let item = ui.add(egui::Button::selectable(at == picker.page, words(t, name)));
            seen.push((format!("link_target.page.item.{at}"), item.rect, true));
            if item.clicked() {
                picker.page = at;
            }
        }
    });
    list.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, "Page"));
    seen.push(("link_target.page".to_owned(), list.response.rect, true));
    ui.add_space(4.0);
}

/// The Shape box. → whether Enter ended the typing in it, which is OK.
fn shape_box(ui: &mut Ui, t: &Tokens, shape: &mut String, seen: &mut Vec<(String, egui::Rect, bool)>) -> bool {
    heading(ui, t, "Shape");
    let edit = ui
        .add(TextEdit::singleline(shape).font(theme::font(size::LABEL)).text_color(t.text).desired_width(ui.available_width()).char_limit(MAX_CHARS));
    let edit = edit.accessible_name("Shape");
    seen.push(("link_target.shape".to_owned(), edit.rect, true));
    ui.add_space(4.0);
    edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))
}

/// The Zoom list ([`ZOOM_LIST`]); a link's own percentage that is not in it is what the list shows until another is chosen.
fn zoom_list(ui: &mut Ui, t: &Tokens, picker: &mut TargetPicker, seen: &mut Vec<(String, egui::Rect, bool)>) {
    heading(ui, t, "Zoom");
    let combo =
        egui::ComboBox::from_id_salt("link_target_zoom").selected_text(words(t, &picker.zoom.label())).width(ui.available_width()).height(280.0);
    let list = combo.show_ui(ui, |ui| {
        for (at, zoom) in ZOOM_LIST.into_iter().enumerate() {
            let item = ui.add_enabled(zoom.available(), egui::Button::selectable(zoom == picker.zoom, words(t, &zoom.label())));
            seen.push((format!("link_target.zoom.item.{at}"), item.rect, zoom.available()));
            if item.clicked() {
                picker.zoom = zoom;
                picker.zoom_chosen = true;
            }
        }
    });
    list.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, "Zoom"));
    seen.push(("link_target.zoom".to_owned(), list.response.rect, true));
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/insert/link_target/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/ui-egui/src/insert/link_target/kani_proofs.rs"]
mod kani_proofs;
