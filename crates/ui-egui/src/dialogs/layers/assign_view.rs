//! The sections and keys of the Assign to Layer dialog.

use egui::{Context, CornerRadius, Key, Modifiers, RichText, Sense, Ui, vec2};

use super::{AssignDialog, NewLayer, Tri, paint_tick, tri_of};
use crate::app::DiacraftApp;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::{follow_keyboard, room_of_rows, rows_in_view};

/// What a frame of the dialog asked: OK or Cancel.
#[derive(Default)]
pub(super) struct Pressed {
    ok: bool,
    cancel: bool,
}

impl DiacraftApp {
    /// Notes the rects the dialog drew, for the control channel.
    pub(super) fn note_assign_seen(&mut self, seen: Vec<(String, egui::Rect, bool)>) {
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
    }

    /// Puts the dialog back and closes it or applies what OK asked.
    pub(super) fn finish_assign(&mut self, d: AssignDialog, press: Pressed) {
        self.ui.layers.assign = Some(d);
        if press.cancel {
            self.close_assign_layer();
        } else if press.ok {
            self.apply_assign_layer();
        }
    }
}

/// The list of the page's layers with their boxes. A locked layer's box is greyed: a locked layer takes no new shapes.
pub(super) fn assign_layers(ui: &mut Ui, t: &Tokens, d: &mut AssignDialog, list_h: f32, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.label(RichText::new("On layer(s):").font(theme::font(size::LABEL)).color(t.text_dim));
    let scroll =
        egui::ScrollArea::vertical().id_salt("assign_layer_list").min_scrolled_height(list_h).max_height(list_h).auto_shrink([false, false]).show(
            ui,
            |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 2.0;
                let rows = rows_in_view(ui, 24.0, d.rows.len());
                room_of_rows(ui, 24.0, rows.start);
                // The rows not laid out still count for their widget, so that a row keeps its identity as the list scrolls.
                ui.skip_ahead_auto_ids(rows.start);
                for at in rows.clone() {
                    let Some(row) = d.rows.get(at).cloned() else { continue };
                    let name = format!("assign.layer.{at}");
                    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::click());
                    let enabled = !row.locked;
                    follow_keyboard(&resp);
                    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, enabled, row.now == Tri::On, &row.name));
                    let painter = ui.painter_at(rect);
                    if resp.hovered() && enabled {
                        painter.rect_filled(rect, CornerRadius::same(3), t.hover);
                    }
                    paint_tick(
                        &painter,
                        t,
                        egui::Rect::from_center_size(egui::pos2(rect.left() + 11.0, rect.center().y), vec2(14.0, 14.0)),
                        tri_of(row.now),
                        enabled,
                    );
                    let label = if row.locked { format!("{} (locked)", row.name) } else { row.name.clone() };
                    painter.text(
                        egui::pos2(rect.left() + 26.0, rect.center().y),
                        egui::Align2::LEFT_CENTER,
                        label,
                        theme::font(size::LABEL),
                        if enabled { t.text } else { t.text_dim },
                    );
                    seen.push((name, rect, enabled));
                    if resp.clicked() && enabled {
                        d.cycle(at);
                    }
                }
                room_of_rows(ui, 24.0, d.rows.len().saturating_sub(rows.end));
            },
        );
    seen.push(("assign.list".to_owned(), scroll.inner_rect, true));
}

/// All, None and New...
pub(super) fn assign_actions(ui: &mut Ui, d: &mut AssignDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.add_space(6.0);
    let listed = !d.rows.is_empty();
    ui.horizontal(|ui| {
        for (label, key) in [("All", "assign.all"), ("None", "assign.none"), ("New...", "assign.new")] {
            // All and None have nothing to tick while the list is empty.
            let enabled = listed || key == "assign.new";
            let b = ui.add_enabled(enabled, egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(64.0, 24.0)));
            seen.push((key.to_owned(), b.rect, enabled));
            if b.clicked() {
                match key {
                    "assign.all" => d.rows.iter_mut().filter(|r| !r.locked).for_each(|r| r.now = Tri::On),
                    "assign.none" => d.rows.iter_mut().filter(|r| !r.locked || r.start != Tri::Off).for_each(|r| r.now = Tri::Off),
                    _ => d.new_layer = Some(NewLayer::default()),
                }
            }
        }
    });
}

/// Preserve group member layers, the error and the buttons.
pub(super) fn assign_footer(ui: &mut Ui, t: &Tokens, d: &mut AssignDialog, press: &mut Pressed, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.add_space(4.0);
    let r = ui.checkbox(&mut d.preserve, RichText::new("Preserve group member layers").font(theme::font(size::LABEL)).color(t.text));
    seen.push(("assign.preserve".to_owned(), r.rect, true));
    if let Some(error) = &d.error {
        ui.add_space(4.0);
        let said = ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
        seen.push(("assign.error".to_owned(), said.rect, true));
    }
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        crate::window::widgets::dialog_help(ui, "assign_layer", None);
        for (label, key) in [("OK", "assign.ok"), ("Cancel", "assign.cancel")] {
            let b = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
            seen.push((key.to_owned(), b.rect, true));
            if b.clicked() {
                if key == "assign.ok" { press.ok = true } else { press.cancel = true }
            }
        }
    });
}

/// Escape and Enter, when New Layer is not over the dialog.
pub(super) fn assign_keys(ctx: &Context, typing: bool, d: &AssignDialog, press: &mut Pressed) {
    // With New Layer over it the keys are New Layer's.
    let own_keys = d.new_layer.is_none() && !egui::Popup::is_any_open(ctx);
    if own_keys && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
        press.cancel = true;
    }
    if own_keys && !typing && crate::window::widgets::take_default_enter(ctx) {
        press.ok = true;
    }
}
