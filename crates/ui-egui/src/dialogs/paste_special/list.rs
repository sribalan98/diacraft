//! The As list's rows.

use egui::RichText;

use super::{Phase, SpecialDialog, label};
use crate::host::system_clipboard::PasteFormat;
use crate::window::theme::{self, Tokens, size};

/// What the dialog says when the clipboard holds nothing DiaCraft reads.
pub const NOTHING: &str = "The clipboard holds nothing DiaCraft can paste.";

/// The As list's rows.
pub(super) struct List<'a> {
    pub(super) dialog: &'a mut SpecialDialog,
    pub(super) formats: &'a [PasteFormat],
    pub(super) reading: bool,
    pub(super) t: Tokens,
    pub(super) seen: &'a mut Vec<(String, egui::Rect, bool)>,
}

impl List<'_> {
    /// The rows; whether one was double-clicked (OK).
    pub(super) fn rows(&mut self, ui: &mut egui::Ui) -> bool {
        ui.set_width(ui.available_width());
        let dim = |words: &str| RichText::new(words).font(theme::font(size::LABEL)).color(self.t.text_dim);
        match &self.dialog.phase {
            Phase::Listing(_) => {
                ui.label(dim("Reading what the clipboard holds…"));
            }
            Phase::Listed(_) if self.formats.is_empty() => {
                let r = ui.add(egui::Label::new(dim(NOTHING)).wrap());
                self.seen.push(("paste_special.nothing".to_owned(), r.rect, false));
            }
            Phase::Listed(_) | Phase::Unlisted => {}
        }
        // Each row as wide as the list, its name at the left.
        ui.with_layout(egui::Layout::top_down_justified(egui::Align::LEFT), |ui| {
            let mut ok = false;
            for format in self.formats {
                let row =
                    ui.add_enabled(!self.reading, egui::Button::selectable(self.dialog.selected == Some(*format), label(self.t, format.name())));
                self.seen.push((format!("paste_special.as.{}", format.id()), row.rect, !self.reading));
                if row.clicked() {
                    self.dialog.selected = Some(*format);
                    self.dialog.said = None;
                }
                ok |= row.double_clicked();
            }
            ok
        })
        .inner
    }
}
