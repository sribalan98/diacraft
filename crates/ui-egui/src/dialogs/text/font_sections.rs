//! The sections of the Font tab: Font, Size, Style, General, Color and Other.

use diacraft_engine::formatting::Position;
use egui::{RichText, Sense, Stroke, StrokeKind, Ui, vec2};

use super::{
    CASES, Field, POSITIONS, SIZE_LIST, TextDialog, boxed, caption, choice, language_list, number_list, parse_percent, percent_text, style_box,
};
use crate::panes::measure::number_text;
use crate::ribbon::pickers::palette_colours;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets;

/// The Font heading, the face box and the list of faces.
pub(super) fn font_face_section(ui: &mut Ui, t: &Tokens, d: &mut TextDialog, fonts: Option<&[String]>, seen: &mut Vec<(String, egui::Rect, bool)>) {
    widgets::dim_heading(ui, t, "Font");
    let shown = d.draft.font.clone().or_else(|| d.start.font.clone()).unwrap_or_default();
    let mut face = if d.filter.is_empty() && d.draft.font.is_none() { shown.clone() } else { d.draft.font.clone().unwrap_or_default() };
    let r = ui.add(egui::TextEdit::singleline(&mut face).desired_width(240.0).hint_text("Face").font(theme::font(size::LABEL)));
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Font face"));
    seen.push(("textdialog.font".to_owned(), r.rect, true));
    if r.gained_focus() {
        // What is typed replaces the face the box names.
        let mut state = egui::text_edit::TextEditState::load(ui.ctx(), r.id).unwrap_or_default();
        state.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(face.chars().count()))));
        state.store(ui.ctx(), r.id);
    }
    if r.changed() {
        d.filter = face.clone();
        d.draft.font = Some(face.clone());
    }
    // The list is narrowed by what the person typed, never by the face the box names (which is the face the shapes are drawn in, always, and would leave a list of
    // the one face).
    let needle = d.filter.trim().to_lowercase();
    let list = egui::ScrollArea::vertical().id_salt("text_dialog_fonts").min_scrolled_height(90.0).max_height(90.0).auto_shrink([false, false]).show(
        ui,
        |ui| match fonts {
            None => {
                ui.label(RichText::new("Loading fonts").font(theme::font(size::LABEL)).color(t.text_dim));
            }
            Some(all) => {
                let matching: Vec<&String> = all.iter().filter(|name| needle.is_empty() || name.to_lowercase().contains(&needle)).take(200).collect();
                if matching.is_empty() {
                    ui.label(RichText::new("No font has that in its name").font(theme::font(size::LABEL)).color(t.text_dim));
                }
                for name in matching {
                    let selected =
                        d.draft.font.as_deref() == Some(name.as_str()) || (d.draft.font.is_none() && d.start.font.as_deref() == Some(name.as_str()));
                    let row = ui.add(
                        egui::Button::selectable(selected, RichText::new(name).font(theme::font(size::LABEL)).color(t.text))
                            .min_size(vec2(ui.available_width(), 20.0)),
                    );
                    seen.push((format!("textdialog.font.item.{name}"), row.rect, true));
                    if row.clicked() {
                        d.draft.font = Some(name.clone());
                        d.filter = name.clone();
                    }
                }
            }
        },
    );
    seen.push(("textdialog.font.list".to_owned(), list.inner_rect, true));
    ui.add_space(6.0);
}

/// The Size row.
pub(super) fn font_size_section(ui: &mut Ui, t: &Tokens, d: &mut TextDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.horizontal(|ui| {
        caption(ui, t, "Size (points)", true);
        let shown = d.start.size.map(number_text).unwrap_or_default();
        boxed(ui, Field { label: "Font size", name: "textdialog.size", shown, draft: &mut d.draft.size, enabled: true }, 60.0, seen);
        if let Some(n) = number_list(ui, "Sizes", "textdialog.size.list", &SIZE_LIST, " pt", seen) {
            d.draft.size = Some(n.to_string());
        }
    });
    ui.add_space(6.0);
}

/// The Style heading and the four style boxes.
pub(super) fn font_style_section(ui: &mut Ui, t: &Tokens, d: &mut TextDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    widgets::dim_heading(ui, t, "Style");
    ui.horizontal(|ui| {
        style_box(ui, t, "Bold", "textdialog.bold", d.start.bold, &mut d.draft.bold, seen);
        style_box(ui, t, "Italic", "textdialog.italic", d.start.italic, &mut d.draft.italic, seen);
    });
    ui.horizontal(|ui| {
        style_box(ui, t, "Underline", "textdialog.underline", d.start.underline, &mut d.draft.underline, seen);
        style_box(ui, t, "Strikethrough", "textdialog.strike", d.start.strike, &mut d.draft.strike, seen);
    });
    ui.add_space(6.0);
}

/// The General heading: Case, Position, Language and Transparency.
pub(super) fn font_general_section(ui: &mut Ui, t: &Tokens, d: &mut TextDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    widgets::dim_heading(ui, t, "General");
    ui.horizontal(|ui| {
        caption(ui, t, "Case", true);
        let now = d.draft.case.or(d.start.case);
        let shown = CASES.iter().find(|(w, _)| Some(*w) == now).map_or("", |(_, c)| c);
        let choices: Vec<(&'static str, &str, String)> = CASES.iter().map(|(w, c)| (*w, *w, (*c).to_owned())).collect();
        if let Some(word) = choice(ui, "Case", "textdialog.case", shown, &choices, now, seen) {
            d.draft.case = Some(word);
        }
    });
    ui.horizontal(|ui| {
        caption(ui, t, "Position", true);
        let now = d.draft.position.or(d.start.position);
        let shown = POSITIONS.iter().find(|(p, _)| Some(*p) == now).map_or("", |(_, c)| c);
        let choices: Vec<(Position, &str, String)> = POSITIONS.iter().map(|(p, c)| (*p, p.word(), (*c).to_owned())).collect();
        if let Some(position) = choice(ui, "Position", "textdialog.position", shown, &choices, now, seen) {
            d.draft.position = Some(position);
        }
    });
    ui.horizontal(|ui| {
        caption(ui, t, "Language", true);
        language_list(ui, d, seen);
    });
    ui.horizontal(|ui| {
        caption(ui, t, "Transparency", true);
        let shown = d.start.transparency.map(percent_text).unwrap_or_default();
        let field = Field { label: "Text transparency", name: "textdialog.transparency", shown, draft: &mut d.draft.transparency, enabled: true };
        let r = boxed(ui, field, 60.0, seen);
        // The slider beside the box moves in whole percents and writes the box.
        let mut value =
            d.draft.transparency.as_deref().and_then(|text| parse_percent(text, "").ok()).or(d.start.transparency).unwrap_or(0.0).clamp(0.0, 100.0);
        let slider = ui.add(egui::Slider::new(&mut value, 0.0..=100.0).show_value(false));
        slider.widget_info(|| egui::WidgetInfo::slider(true, value, "Transparency slider"));
        seen.push(("textdialog.transparency.slider".to_owned(), slider.rect, true));
        if slider.changed() && !r.has_focus() {
            d.draft.transparency = Some(percent_text(value.round()));
        }
    });
    ui.add_space(6.0);
}

/// The Color heading and the palette grid.
pub(super) fn font_color_section(ui: &mut Ui, t: &Tokens, d: &mut TextDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    widgets::dim_heading(ui, t, "Color");
    let current = d.draft.colour.clone().or_else(|| d.start.colour.map(|c| c.hex()));
    let colours = palette_colours();
    egui::Grid::new("text_dialog_palette").spacing(vec2(2.0, 2.0)).show(ui, |ui| {
        for (n, rgb) in colours.iter().enumerate() {
            let (rect, resp) = ui.allocate_exact_size(vec2(15.0, 15.0), Sense::click());
            let hex = rgb.hex();
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &hex));
            ui.painter().rect_filled(rect, 2.0, theme::document_colour(rgb.0, rgb.1, rgb.2));
            ui.painter().rect_stroke(rect, 2.0, Stroke::new(1.0, t.input_border), StrokeKind::Inside);
            if current.as_deref() == Some(hex.as_str()) {
                ui.painter().rect_stroke(rect.expand(2.0), 3.0, Stroke::new(2.0, t.accent), StrokeKind::Inside);
            }
            seen.push((format!("textdialog.colour.{hex}"), rect, true));
            if resp.clicked() {
                d.draft.colour = Some(hex);
            }
            if (n + 1) % 10 == 0 {
                ui.end_row();
            }
        }
    });
}

/// The Other heading and the hex box.
pub(super) fn font_other_section(ui: &mut Ui, t: &Tokens, d: &mut TextDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.horizontal(|ui| {
        widgets::dim_heading(ui, t, "Other");
        let mut text = d.draft.colour.clone().unwrap_or_default();
        let r = ui.add(egui::TextEdit::singleline(&mut text).desired_width(86.0).hint_text("#RRGGBB").font(theme::font(size::LABEL)));
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Other colour"));
        seen.push(("textdialog.colour.hex".to_owned(), r.rect, true));
        if r.changed() {
            d.draft.colour = if text.trim().is_empty() { None } else { Some(text) };
        }
    });
}
