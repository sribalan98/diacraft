//! The argument structs of the Edit Item dialog's rows and edit boxes, and the edit box itself.

use diacraft_engine::draw::data_graphic::definition::Assignment;
use egui::Ui;

use super::{DataGraphicItemDialog, Seen};
use crate::window::theme::{self, size};

/// One row of Color assignments: the dialog, its number and its row.
pub(super) struct AssignmentRow<'a> {
    pub(super) d: &'a mut DataGraphicItemDialog,
    pub(super) n: usize,
    pub(super) row: &'a Assignment,
}

/// The Fill Color or Text Color button of a row: the dialog, the row's number and whether it is the text colour.
pub(super) struct ColourButton<'a> {
    pub(super) d: &'a mut DataGraphicItemDialog,
    pub(super) n: usize,
    pub(super) of_text: bool,
}

/// One detail of an item: the dialog, its place, its name and its value.
pub(super) struct DetailValue<'a> {
    pub(super) d: &'a mut DataGraphicItemDialog,
    pub(super) at: usize,
    pub(super) name: &'a str,
    pub(super) value: &'a str,
}

/// One Field 2 to Field 5 list of a data bar: the dialog, its place, its name, its value and its element name.
pub(super) struct FieldValue<'a> {
    pub(super) d: &'a mut DataGraphicItemDialog,
    pub(super) at: usize,
    pub(super) name: &'a str,
    pub(super) value: &'a str,
    pub(super) element: &'a str,
}

/// One edit box of a row: its element name, its name for a screen reader, its text, its limit, its width and whether it takes the keyboard.
pub(super) struct EditBox<'a> {
    pub(super) name: &'a str,
    pub(super) spoken: &'a str,
    pub(super) text: &'a mut String,
    pub(super) limit: usize,
    pub(super) width: f32,
    pub(super) focus: &'a mut bool,
}

/// An edit box of one line, named `name`. It takes the keyboard when `focus` says, and → whether it let go of it, which keeps the edit (Enter, Tab or a press elsewhere).
pub(super) fn edit_box(ui: &mut Ui, edit: EditBox<'_>, seen: &mut Seen) -> bool {
    let EditBox { name, spoken, text, limit, width, focus } = edit;
    let resp = ui.add(egui::TextEdit::singleline(text).char_limit(limit).desired_width(width).font(theme::font(size::LABEL)));
    let held = text.clone();
    resp.widget_info(|| egui::WidgetInfo {
        current_text_value: Some(held.clone()),
        ..egui::WidgetInfo::labeled(egui::Role::TextInput, true, spoken)
    });
    if std::mem::take(focus) {
        resp.request_focus();
    }
    seen.push((name.to_owned(), resp.rect, true));
    resp.lost_focus()
}
