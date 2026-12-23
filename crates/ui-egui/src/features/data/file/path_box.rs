//! A box that holds the path of a file.

use std::sync::Arc;

use diacraft_i18n::tl;
use egui::{ComboBox, Rect, RichText, TextEdit, Ui, vec2};

use crate::files::chooser::{Answer, Chooser};
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets;

use super::{Held, HeldFile, PATH_MAX};

/// What a path box was asked for in one frame.
#[derive(Default)]
pub(crate) struct Asked {
    /// The path was typed or chosen from the list.
    pub changed: bool,
    pub browse: bool,
}

/// A box that holds the path of a file.
#[derive(Default)]
pub(crate) struct PathBox {
    pub(crate) path: String,
    /// The file the browser holds in memory for `path`.
    pub(super) held: Option<Held>,
    pub(super) choosing: Option<Chooser>,
}

/// The controls a frame of a dialog drew: name, where, and whether each can be used.
pub(crate) type Seen = Vec<(String, Rect, bool)>;

impl PathBox {
    /// Whether a chooser has been opened and has not answered.
    pub(crate) fn choosing(&self) -> bool {
        self.choosing.is_some()
    }

    /// What the box shows: the path, and in the browser the file's name only.
    fn shown(&self) -> String {
        match &self.held {
            Some((_, held)) if held.to_str() == Some(self.path.as_str()) => {
                held.file_name().map_or_else(String::new, |n| n.to_string_lossy().into_owned())
            }
            _ => self.path.clone(),
        }
    }

    /// Puts `path` in the box, letting go of a file the browser held for another.
    pub(crate) fn set(&mut self, path: String) {
        if self.held.as_ref().is_some_and(|(_, held)| held.to_str() != Some(path.as_str())) {
            self.release();
        }
        self.path = path;
    }

    pub(super) fn release(&mut self) {
        if let Some((host, path)) = self.held.take() {
            host.release(&path);
        }
    }

    /// The file the browser holds for the path in the box, taken out of the box to be held by the dialog that goes on with it; nothing on the desktop.
    pub(crate) fn take_held(&mut self) -> Option<Arc<HeldFile>> {
        self.held.take().map(|held| Arc::new(HeldFile(held)))
    }

    /// Takes the answer of a chooser, when it has come. → whether it changed the path.
    pub(crate) fn poll(&mut self) -> Result<bool, String> {
        let Some(chooser) = self.choosing.as_mut() else { return Ok(false) };
        let Some(answer) = chooser.take() else { return Ok(false) };
        let host = chooser.host();
        self.choosing = None;
        let path = match answer {
            Answer::Chosen(path) => path,
            Answer::Nothing => return Ok(false),
            Answer::Failed => return Err(chooser_closed().to_owned()),
        };
        let Some(text) = path.to_str().map(str::to_owned) else { return Err("The name of the chosen file is not valid text.".to_owned()) };
        self.release();
        if let Some(host) = host {
            self.held = Some((host, path));
        }
        self.path = text;
        Ok(true)
    }

    /// The label, the box with the arrow of the files used before, and Browse...: `prefix` names the controls in `ui.elements`.
    pub(crate) fn show(&mut self, ui: &mut Ui, t: &Tokens, label: &str, prefix: &str, recent: &[String], seen: &mut Seen) -> Asked {
        let mut asked = Asked::default();
        ui.label(RichText::new(label).font(theme::font(size::LABEL)).color(t.text_dim));
        ui.horizontal(|ui| {
            let typed_by_hand = self.held.is_none();
            let mut text = self.shown();
            let width = (ui.available_width() - 132.0).max(80.0);
            let edit = ui.add(
                TextEdit::singleline(&mut text).interactive(typed_by_hand).desired_width(width).font(theme::font(size::LABEL)).char_limit(PATH_MAX),
            );
            widgets::name_text_box(&edit, true, label);
            seen.push((format!("{prefix}.file"), edit.rect, true));
            if edit.changed() && typed_by_hand {
                self.set(text);
                asked.changed = true;
            }
            if let Some(path) = recent_list(ui, prefix, recent, seen) {
                self.set(path);
                asked.changed = true;
            }
            let enabled = !self.choosing();
            let browse =
                ui.add_enabled(enabled, egui::Button::new(RichText::new("Browse...").font(theme::font(size::LABEL))).min_size(vec2(76.0, 24.0)));
            seen.push((format!("{prefix}.browse"), browse.rect, enabled));
            asked.browse = browse.clicked();
        });
        asked
    }
}

impl Drop for PathBox {
    fn drop(&mut self) {
        // A chooser still up is left to the window, which lets go of the file it answers with (`files/chooser.rs`).
        self.release();
    }
}

/// What a dialog says when its chooser failed instead of answering: it could not open.
pub(crate) fn chooser_closed() -> &'static str {
    tl!("The file chooser closed.")
}

/// The arrow of a path box: the files imported before, none at first, when the arrow is greyed.
fn recent_list(ui: &mut Ui, prefix: &str, recent: &[String], seen: &mut Seen) -> Option<String> {
    let mut chosen = None;
    let enabled = !recent.is_empty();
    let arrow = ui.add_enabled_ui(enabled, |ui| {
        ComboBox::from_id_salt((prefix, "recent")).width(20.0).selected_text("").show_ui(ui, |ui| {
            for (n, path) in recent.iter().enumerate() {
                let row = ui.selectable_label(false, RichText::new(path).font(theme::font(size::LABEL)));
                seen.push((format!("{prefix}.recent.{n}"), row.rect, true));
                if row.clicked() {
                    chosen = Some(path.clone());
                }
            }
        })
    });
    // The arrow shows no words of its own: this is its name to a screen reader.
    arrow.inner.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, enabled, "Files used before"));
    seen.push((format!("{prefix}.recent"), arrow.inner.response.rect, enabled));
    chosen
}
