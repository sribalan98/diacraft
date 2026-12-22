//! The Tabs tab's stops list, rows, buttons and actions.

use diacraft_engine::formatting::{MAX_TAB_STOPS, TabAlign, TabStop};
use diacraft_sort::SharedSort as _;
use diacraft_units::Unit;
use egui::{RichText, Stroke, Ui, vec2};

use super::{BOX_CHARS, Field, TextDialog, align_caption, caption, parse_paper, radio, text_box};
use crate::panes::measure::length_text;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets;

/// The list of tab stops, with the one selected marked.
pub(super) fn tab_stops_list(ui: &mut Ui, t: &Tokens, d: &mut TextDialog, stops: &[TabStop], unit: Unit, seen: &mut Vec<(String, egui::Rect, bool)>) {
    widgets::dim_heading(ui, t, "Tab stops");
    egui::Frame::new().stroke(Stroke::new(1.0, t.input_border)).inner_margin(4.0).show(ui, |ui| {
        egui::ScrollArea::vertical().id_salt("text_dialog_stops").min_scrolled_height(90.0).max_height(90.0).auto_shrink([false, false]).show(
            ui,
            |ui| {
                if stops.is_empty() {
                    ui.label(RichText::new("No tab stops").font(theme::font(size::LABEL)).color(t.text_dim));
                }
                for (n, stop) in stops.iter().enumerate() {
                    let words = format!("{}    {}", length_text(stop.position, unit), align_caption(stop.align));
                    let r = ui.add(
                        egui::Button::selectable(d.stops.selected == Some(n), RichText::new(words).font(theme::font(size::LABEL)).color(t.text))
                            .min_size(vec2(ui.available_width(), 18.0)),
                    );
                    seen.push((format!("textdialog.tabs.stop.{n}"), r.rect, true));
                    if r.clicked() {
                        d.stops.selected = Some(n);
                        d.stops.position = length_text(stop.position, unit);
                        d.stops.align = stop.align;
                        d.stops.position_changed = false;
                    }
                }
            },
        );
    });
}

/// The note that the shapes' stops differ and the first shape's list is shown.
pub(super) fn tabs_differ_note(ui: &mut Ui, t: &Tokens, differ: bool) {
    if differ {
        let words = "The shapes' tab stops differ, so this is the list of the first shape selected. On OK each shape takes each stop of this list that you changed or added, slot by slot from the left, and keeps its other stops.";
        ui.add(egui::Label::new(RichText::new(words).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
    }
}

/// The tab stop position box.
pub(super) fn tab_stop_position(ui: &mut Ui, t: &Tokens, d: &mut TextDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.horizontal(|ui| {
        caption(ui, t, "Tab stop position", true);
        let mut text = d.stops.position.clone();
        let r = ui.add(egui::TextEdit::singleline(&mut text).desired_width(90.0).char_limit(BOX_CHARS).font(theme::font(size::LABEL)));
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Tab stop position"));
        seen.push(("textdialog.tabs.position".to_owned(), r.rect, true));
        if r.changed() {
            d.stops.position = text;
            d.stops.position_changed = true;
        }
    });
}

/// The alignment choices of a stop.
pub(super) fn tab_stop_alignment(ui: &mut Ui, t: &Tokens, d: &mut TextDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.horizontal_wrapped(|ui| {
        caption(ui, t, "Alignment", true);
        for align in TabAlign::ALL {
            let caption = align_caption(align);
            let field = Field {
                label: &format!("{caption} tab"),
                name: &format!("textdialog.tabs.align.{}", align.word()),
                shown: caption,
                draft: d.stops.align == align,
                enabled: true,
            };
            if radio(ui, t, field, seen) {
                d.stops.align = align;
            }
        }
    });
}

/// Add, Modify, Remove and Remove All; → which was pressed.
pub(super) fn tab_stop_buttons(
    ui: &mut Ui,
    d: &TextDialog,
    stops: &[TabStop],
    differ: bool,
    seen: &mut Vec<(String, egui::Rect, bool)>,
) -> Option<&'static str> {
    let mut action: Option<&'static str> = None;
    ui.horizontal_wrapped(|ui| {
        let selected = d.stops.selected.is_some_and(|n| n < stops.len());
        for (label, key, enabled) in [
            ("Add", "add", stops.len() < MAX_TAB_STOPS),
            ("Modify", "modify", selected),
            ("Remove", "remove", selected),
            ("Remove All", "remove_all", (differ && !d.draft.tabs_removed_all) || !stops.is_empty()),
        ] {
            let b = ui.add_enabled(enabled, egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(70.0, 22.0)));
            seen.push((format!("textdialog.tabs.{key}"), b.rect, enabled));
            if b.clicked() {
                action = Some(key);
            }
        }
    });
    action
}

/// Applies Add, Modify, Remove or Remove All to the draft's list.
pub(super) fn tab_action(d: &mut TextDialog, stops: &[TabStop], action: &str, unit: Unit) {
    d.error = None;
    let mut list = stops.to_vec();
    let stored = d.stops.selected.and_then(|n| stops.get(n)).map(|stop| stop.position);
    // Where the marked stop will be: the sort below moves the places of the list, and the mark goes with its stop.
    let mut marked = stored.filter(|_| action == "add");
    let place = || match (action, d.stops.position_changed, stored) {
        ("modify", false, Some(position)) => Ok(position),
        _ => parse_paper(&d.stops.position, unit, "Tab stop position"),
    };
    match action {
        "add" | "modify" => match place() {
            Ok(position) if (0.0..=100.0).contains(&position) => {
                let stop = TabStop { position, align: d.stops.align };
                let duplicate = match action {
                    "modify" => list.iter().enumerate().any(|(n, s)| Some(n) != d.stops.selected && (s.position - position).abs() < 1.0e-9),
                    _ => list.iter().any(|s| (s.position - position).abs() < 1.0e-9),
                };
                if duplicate {
                    d.error = Some("There is a tab stop at that position already.".to_owned());
                } else if action == "modify"
                    && let Some(slot) = d.stops.selected.and_then(|n| list.get_mut(n))
                {
                    *slot = stop;
                    marked = Some(position);
                } else {
                    list.push(stop);
                }
            }
            Ok(_) => d.error = Some(format!("A tab stop is from 0 to {} from the edge of the block.", length_text(100.0, unit))),
            Err(words) => d.error = Some(words),
        },
        "remove" => {
            if let Some(n) = d.stops.selected.filter(|n| *n < list.len()) {
                list.remove(n);
            }
            d.stops.selected = None;
        }
        _ => {
            list.clear();
            d.stops.selected = None;
        }
    }
    list.shared_sort_by(|a, b| a.position.total_cmp(&b.position));
    list.dedup_by(|a, b| (a.position - b.position).abs() < 1.0e-9);
    if let Some(position) = marked {
        d.stops.selected = list.iter().position(|s| (s.position - position).abs() < 1.0e-9);
    }
    // A refused Add or Modify leaves the draft as it was. What the list comes to is judged on OK (`tabs_params`).
    if d.error.is_none() {
        d.draft.tabs = Some(list);
        d.draft.tabs_removed_all |= action == "remove_all";
    }
}

/// The default tab stop distance and its explanation.
pub(super) fn default_tab_stops(ui: &mut Ui, t: &Tokens, d: &mut TextDialog, unit: Unit, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let shown = d.start.default_tab.map(|inches| length_text(inches, unit)).unwrap_or_default();
    let field = Field { label: "Default tab stops", name: "textdialog.tabs.default", shown, draft: &mut d.draft.default_tab, enabled: true };
    text_box(ui, t, field, seen);
    ui.add(
        egui::Label::new(
            RichText::new(
                "The stops are those of the whole text. Pressing Tab past the last stop goes to the next multiple of the default distance.",
            )
            .font(theme::font(size::LABEL))
            .color(t.text_dim),
        )
        .wrap(),
    );
}
