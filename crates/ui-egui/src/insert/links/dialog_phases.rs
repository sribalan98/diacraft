//! The phases of the Hyperlinks dialog: its sections, keys, notes of what it showed and apply.

use egui::{Context, Key, Modifiers, RichText, Ui, vec2};

use super::{LinksDialog, Pressed, Row, address_menu, edit_row, edit_with_browse, list_row, relative_path_box};
use crate::app::DiacraftApp;
use crate::insert::link_target::TargetPicker;
use crate::window::theme::{self, Tokens, size};

impl DiacraftApp {
    /// Notes the elements the dialog showed, for the tests and `ui.inspect`.
    pub(super) fn links_note_seen(&mut self, seen: Vec<(String, egui::Rect, bool)>) {
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
    }

    /// Applies what the pressed buttons changed in the draft, and opens the picker the Sub-address's Browse... asks for.
    pub(super) fn links_apply_pressed(&mut self, dialog: &mut LinksDialog, pressed: &Pressed, local_file_live: bool) {
        if pressed.new {
            dialog.rows.push(Row::made());
            dialog.selected = dialog.rows.len() - 1;
            dialog.error = None;
        }
        if pressed.delete && dialog.selected < dialog.rows.len() {
            dialog.rows.remove(dialog.selected);
            dialog.selected = dialog.selected.min(dialog.rows.len().saturating_sub(1));
            dialog.error = None;
        }
        // Default marks the row chosen and clears the others: one link is the default.
        if pressed.default {
            let chosen = dialog.selected;
            for (at, row) in dialog.rows.iter_mut().enumerate() {
                row.default = at == chosen && !row.default;
            }
        }
        if pressed.browse_place
            && let Some(row) = dialog.rows.get(dialog.selected)
        {
            dialog.target = Some(TargetPicker::open(row, &dialog.pages));
        }
        if pressed.local_file && local_file_live {
            dialog.awaiting_file = Some(dialog.selected);
            self.ui.insert.want_link_file = true;
        }
    }

    /// Stores the draft and applies what was pressed: Cancel closes the dialog, OK sends the links.
    pub(super) fn links_finish(&mut self, dialog: LinksDialog, pressed: Pressed) {
        self.ui.insert.links = Some(dialog);
        if pressed.cancel {
            self.close_links();
        } else if pressed.ok {
            self.apply_links();
        }
    }
}

/// The heading: what the list is for, the one shape's links or the links to add to several.
pub(super) fn links_heading(ui: &mut Ui, t: &Tokens, dialog: &LinksDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    // What the list is for: the one shape's links, or the links to add to several, which keep their own.
    let words = if dialog.adding() {
        format!("Hyperlinks to add to the {} shapes selected (the links they have are kept)", dialog.ids.len())
    } else {
        "Hyperlinks of this shape".to_owned()
    };
    let head = ui.label(RichText::new(words).font(theme::font(size::LABEL)).color(t.text_dim));
    seen.push(("links.heading".to_owned(), head.rect, true));
    ui.add_space(2.0);
}

/// The list of links and its New, Delete and Default buttons.
pub(super) fn links_list(ui: &mut Ui, t: &Tokens, dialog: &mut LinksDialog, seen: &mut Vec<(String, egui::Rect, bool)>, pressed: &mut Pressed) {
    egui::ScrollArea::vertical().id_salt("hyperlinks_list").max_height(112.0).auto_shrink([false, true]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        for (at, row) in dialog.rows.iter().enumerate() {
            if list_row(ui, t, &row.caption(at), at == dialog.selected, format!("links.row.{at}"), seen) {
                dialog.selected = at;
            }
        }
    });
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        for (label, key, set) in [("New", "links.new", 0), ("Delete", "links.delete", 1), ("Default", "links.default", 2)] {
            let b = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(72.0, 24.0)));
            seen.push((key.to_owned(), b.rect, true));
            if b.clicked() {
                match set {
                    0 => pressed.new = true,
                    1 => pressed.delete = true,
                    _ => pressed.default = true,
                }
            }
        }
    });
}

/// The boxes of the row selected: Address, Sub-address and Description, with Address's and Sub-address's Browse buttons.
pub(super) fn links_fields(
    ui: &mut Ui,
    t: &Tokens,
    dialog: &mut LinksDialog,
    seen: &mut Vec<(String, egui::Rect, bool)>,
    pressed: &mut Pressed,
    local_file_live: bool,
    relative_live: bool,
) {
    let selected = dialog.selected;
    if let Some(row) = dialog.rows.get_mut(selected) {
        let browse = edit_with_browse(ui, t, "Address", &mut row.address, "links.address", seen);
        address_menu(t, &browse, local_file_live, pressed, seen);
        relative_path_box(ui, t, relative_live, seen);
        let browse = edit_with_browse(ui, t, "Sub-address", &mut row.sub_address, "links.sub_address", seen);
        pressed.browse_place = browse.clicked();
        edit_row(ui, t, "Description", &mut row.description, "links.description", seen);
    }
}

/// The error line and the OK and Cancel buttons.
pub(super) fn links_error_and_buttons(
    ui: &mut Ui,
    t: &Tokens,
    dialog: &LinksDialog,
    seen: &mut Vec<(String, egui::Rect, bool)>,
    waiting: bool,
    pressed: &mut Pressed,
) {
    if let Some(error) = &dialog.error {
        ui.add_space(4.0);
        ui.label(RichText::new(error.as_str()).font(theme::font(size::LABEL)).color(t.notice_text));
    }
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        crate::window::widgets::dialog_help(ui, "hyperlinks", None);
        for (label, key, ok) in [("OK", "links.ok", true), ("Cancel", "links.cancel", false)] {
            let enabled = !ok || !waiting;
            let b = ui.add_enabled(enabled, egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
            seen.push((key.to_owned(), b.rect, enabled));
            if b.clicked() {
                if ok { pressed.ok = true } else { pressed.cancel = true }
            }
        }
    });
}

/// The dialog's keys before it is drawn: Enter is OK while no picker, menu, box or waiting file takes the keyboard. → whether it has the keys, and whether its rows wait for a file.
pub(super) fn links_keys_before(ctx: &Context, dialog: &LinksDialog, pressed: &mut Pressed) -> (bool, bool) {
    // The Hyperlink picker over the dialog has the keys, and so has an open menu. Asked before anything is drawn: Escape closes the menu and is not the dialog's.
    let own_keys = dialog.target.is_none() && !egui::Popup::is_any_open(ctx);
    // The rows wait for the file the picker was asked for, so that it goes to the row it was asked for.
    let waiting = dialog.awaiting_file.is_some();
    if own_keys && !waiting && ctx.memory(|m| m.focused().is_none()) && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
        pressed.ok = true;
    }
    (own_keys, waiting)
}

/// The dialog's keys after it is drawn: Escape is Cancel while it has the keys.
pub(super) fn links_keys_after(ctx: &Context, own_keys: bool, pressed: &mut Pressed) {
    if own_keys && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
        pressed.cancel = true;
    }
}
