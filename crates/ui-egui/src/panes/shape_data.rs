//! The Shape Data window: the fields of the one shape selected, a label at the
//! left and an editor for the field's type at the right.
//!
//! The rows are the engine's `shapedata.list` (hidden fields left out), and a field's Prompt is its editor's tip. A string, number, date,
//! duration, currency or unknown-type field is a text box that shows the value through its format and sends on Enter or on leaving (`fields.rs`);
//! a date never set shows nothing, and a date's focused box has a `...` button that opens a calendar (`date_picker.rs`). A boolean or a fixed
//! list is a drop-down, and a variable list adds New value..., which turns the row into a text box. A value is one `shapedata.set` (one undo
//! step), and a refusal is said under the field and in the status bar. The page's own shape data is not built, and a selected guide point gets
//! no fields. Ours: with several shapes selected the pane lists nothing and says to select one; a long label follows.

mod away;

use std::sync::Arc;

use egui::{Id, RichText, Sense, Ui, vec2};
use serde_json::{Value, json};

use super::fields::{BoxLook, BoxRow, Field, Target, field_id, label_column_lines};
use crate::app::DiacraftApp;
use crate::dialogs::date_picker::DateValue;
use crate::edit::keyboard::keyboard_menu::opened_again;
use crate::help::ScreenTips as _;
use crate::window::theme::{self, Tokens, size};
use crate::work;

/// The most characters of a label laid out: more than its three lines hold. A file's label may be far longer.
const LABEL_CHARS: usize = 256;

/// A field as the pane shows it: what `shapedata.list` says of it that the editors need.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FieldView {
    pub row: String,
    pub label: String,
    /// The type's word: `string`, `fixed_list`, `number`, `boolean`, `variable_list`, `date`, `duration` or `currency`, or `unknown` for a `Type` cell that holds no number of the eight, whose
    /// value is a string's (a text box).
    pub kind: String,
    pub shown: String,
    /// The `Value` cell's text and unit: what the date picker reads its month, its day and its time of day from.
    pub value: String,
    pub unit: Option<String>,
    pub prompt: String,
    pub items: Vec<String>,
}

/// What `shapedata.list` answered for one shape.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Listing {
    pub name: String,
    pub fields: Vec<FieldView>,
    /// The engine's words when it refused to list the shape.
    pub error: Option<String>,
}

/// What the pane keeps: the last answer and for which drawing, revision, page and shape, the variable list row that is being typed in, and the date picker.
#[derive(Default)]
pub(crate) struct DataCache {
    key: Option<(u64, u64, u32, u32)>,
    read: Option<Arc<Listing>>,
    /// A variable list row turned into a text box for a new value: its page, shape and row.
    typing: Option<(u32, u32, String)>,
    pub(crate) picker: crate::dialogs::date_picker::PickerState,
    /// What the fields of `read` took when they were last laid out: those out of view are left as room.
    rows: away::Rows,
}

/// A drop-down of a shape data field: its shape, field, label, name, tip and whether it works.
struct Combo<'a> {
    shape: (u32, u32),
    field: &'a FieldView,
    label: &'a str,
    name: &'a str,
    tip: &'a str,
    can_set: bool,
}

/// What the selection comes to for the pane.
enum Pick {
    Nothing,
    Many(usize),
    One(u32, u32),
    /// A guide point: its page and its `ID`.
    Point(u32, u32),
    /// Several guides selected: how many.
    Guides(usize),
    /// Shapes and guides selected together: how many of each.
    Mixed(usize, usize),
}

impl DiacraftApp {
    fn data_pick(&mut self) -> Pick {
        if let Some((shapes, guides)) = self.selected_mixed_here() {
            return Pick::Mixed(shapes, guides);
        }
        match self.selection_here() {
            None => match self.selected_guides_here() {
                Some(count) => Pick::Guides(count),
                None => self.selected_point_here().map_or(Pick::Nothing, |(page, id)| Pick::Point(page, id)),
            },
            Some((page, ids)) => match ids.as_slice() {
                [only] => Pick::One(page, *only),
                other => Pick::Many(other.len()),
            },
        }
    }

    /// `shapedata.list` for the shape, asked again only when the drawing, the page or the shape is not the last answer's.
    fn data_listing(&mut self, page: u32, id: u32) -> Arc<Listing> {
        let key = (self.ui.generation, self.session.revision(), page, id);
        if self.ui.panes.data.key != Some(key) || self.ui.panes.data.read.is_none() {
            work::count(|w| w.data_queries += 1);
            let read = match self.session.execute("shapedata.list", &json!({"id": id, "page": page})) {
                Ok(answer) => listing_of(&answer),
                Err(e) => Listing { error: Some(e.to_string()), ..Listing::default() },
            };
            self.ui.panes.data.read = Some(Arc::new(read));
            self.ui.panes.data.key = Some(key);
            self.ui.panes.data.rows = away::Rows::default();
        }
        self.ui.panes.data.read.clone().unwrap_or_default()
    }

    /// The title: "Shape Data - <the shape's name>", "Shape Data - ThePage" with no shape selected, and "Shape Data" for several.
    pub(super) fn shape_data_title(&mut self) -> String {
        match self.data_pick() {
            Pick::One(page, id) | Pick::Point(page, id) => {
                let listing = self.data_listing(page, id);
                match listing.name.as_str() {
                    "" => "Shape Data".to_owned(),
                    name => format!("Shape Data - {}", diacraft_engine::shown(name, 40)),
                }
            }
            Pick::Nothing => "Shape Data - ThePage".to_owned(),
            Pick::Many(_) | Pick::Guides(_) | Pick::Mixed(..) => "Shape Data".to_owned(),
        }
    }

    pub(super) fn shape_data_body(&mut self, ui: &mut Ui, t: &Tokens) {
        let words = |ui: &mut Ui, text: &str| {
            ui.add(egui::Label::new(RichText::new(text).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
            ui.add_space(6.0);
        };
        match self.data_pick() {
            Pick::Nothing => {
                words(ui, "Select a shape to see its shape data. The page's own shape data is not shown yet.");
                self.data_menu_area(ui, false);
            }
            Pick::Many(count) => {
                words(ui, &format!("{count} shapes are selected: select one shape to see its shape data."));
                self.data_menu_area(ui, false);
            }
            Pick::Mixed(shapes, guides) => {
                words(ui, &format!("{}: select one shape to see its shape data.", crate::edit::mixed_words(shapes, guides)));
                self.data_menu_area(ui, false);
            }
            Pick::Guides(count) => {
                words(ui, &format!("{count} guides are selected: select one guide to see its shape data."));
                self.data_menu_area(ui, false);
            }
            Pick::One(page, id) => self.data_fields(ui, t, page, id, true),
            Pick::Point(page, id) => self.data_fields(ui, t, page, id, false),
        }
    }

    /// The fields of shape `id`; `shape` is false for a guide point, which is given none.
    fn data_fields(&mut self, ui: &mut Ui, t: &Tokens, page: u32, id: u32, shape: bool) {
        let words = |ui: &mut Ui, text: &str| {
            ui.add(egui::Label::new(RichText::new(text).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
            ui.add_space(6.0);
        };
        let listing = self.data_listing(page, id);
        if let Some(error) = &listing.error {
            words(ui, error);
            return;
        }
        if listing.fields.is_empty() {
            words(
                ui,
                if shape {
                    "This shape has no shape data. Define Shape Data adds fields to type values in."
                } else {
                    "A guide point has no shape data."
                },
            );
        }
        let can_set = shape && self.command_enabled("shapedata.set").is_ok();
        for (at, field) in listing.fields.iter().enumerate() {
            let held = matches!(&self.ui.panes.data.typing, Some((p, i, r)) if (*p, *i) == (page, id) && *r == field.row)
                || self.date_value_armed(page, id, &field.row);
            if !held && let Some(height) = self.ui.panes.data.rows.away(ui, at) {
                ui.add_space(height);
                continue;
            }
            work::count(|w| w.data_rows_laid += 1);
            let start = ui.cursor().top();
            let editor = self.data_row(ui, t, page, id, field, can_set);
            self.ui.panes.data.rows.laid(at, ui.cursor().top() - start, editor);
        }
        self.data_menu_area(ui, shape);
    }

    /// The button that opens the Define Shape Data dialog, and the rest of the pane as the place the right-click menu opens on (**Define Shape Data...**, **Shape Data Sets...**).
    fn data_menu_area(&mut self, ui: &mut Ui, one_shape: bool) {
        ui.add_space(6.0);
        let enabled = one_shape && self.command_enabled("window.defineShapeData").is_ok();
        let button = ui.add_enabled(enabled, egui::Button::new(RichText::new("Define Shape Data...").font(theme::font(size::LABEL))));
        crate::window::widgets::name_button(&button, enabled, "Define Shape Data...");
        self.note("pane.shape_data.define", button.rect, enabled);
        if button.clicked() {
            self.execute_or_say("window.defineShapeData", &json!({}));
        }
        let rest = ui.available_height().clamp(24.0, 400.0);
        let area = ui.allocate_response(vec2(ui.available_width(), rest), Sense::click());
        let popup = egui::Popup::context_menu(&area).close_behavior(egui::PopupCloseBehavior::CloseOnClick);
        let popup = opened_again(popup, &area, &mut self.ui.shape_data.pane_menu);
        popup.show(|ui| {
            ui.set_width(190.0);
            let t = Tokens::get(ui.ctx());
            if self.pane_menu_row(ui, &t, "pane.shape_data.menu.define", "Define Shape Data...", enabled) {
                self.execute_or_say("window.defineShapeData", &json!({}));
            }
            let sets = self.command_enabled("window.pane").is_ok();
            if self.pane_menu_row(ui, &t, "pane.shape_data.menu.sets", "Shape Data Sets...", sets) {
                self.execute_or_say("window.pane", &json!({"pane": "shape_data_sets", "shown": true}));
            }
        });
    }

    /// One field: its label and the editor for its type. → what takes the keyboard in it.
    fn data_row(&mut self, ui: &mut Ui, t: &Tokens, page: u32, id: u32, field: &FieldView, can_set: bool) -> Id {
        let whole = shown_label(field);
        let label = cut(whole, LABEL_CHARS);
        let name = format!("pane.data.{}", field.row);
        let tip = if field.prompt.is_empty() { whole.to_owned() } else { format!("{}: {}", whole, field.prompt) };
        let typing_here = matches!(&self.ui.panes.data.typing, Some((p, i, r)) if (*p, *i) == (page, id) && *r == field.row);
        let combo_kind = matches!(field.kind.as_str(), "boolean" | "fixed_list" | "variable_list");
        if combo_kind && !typing_here {
            return self.data_combo(ui, t, Combo { shape: (page, id), field, label: &label, name: &name, tip: &tip, can_set });
        }
        let ids = [id];
        let target = Some(Target { page, ids: &ids });
        let text_box = Field {
            label: &label,
            name: &name,
            shown: Some(field.shown.clone()),
            enabled: can_set,
            why_not: Some("Shape data cannot be entered now"),
            target,
        };
        let look = BoxLook { label_lines: true, ..BoxLook::LINE };
        if field.kind != "date" {
            self.pane_box(ui, t, text_box, Some(&tip), look);
            return field_id(&name);
        }
        // A date's box has the button of the date picker at its right while its value has the keyboard (`date_picker.rs`).
        self.pane_box_then(
            ui,
            t,
            BoxRow { field: text_box, tip: Some(&tip), look, room: crate::dialogs::date_picker::BUTTON_ROOM },
            |app, ui, value_box| {
                let date = DateValue { page, id, row: &field.row, name: &name, value: &field.value, unit: field.unit.as_deref() };
                app.date_picker_button(ui, t, date, value_box, can_set);
            },
        );
        field_id(&name)
    }

    /// A boolean, a fixed list or a variable list: a drop-down of the choices. → the drop-down's button.
    fn data_combo(&mut self, ui: &mut Ui, t: &Tokens, combo: Combo<'_>) -> Id {
        let Combo { shape, field, label, name, tip, can_set } = combo;
        let (page, id) = shape;
        let mut chosen: Option<String> = None;
        let mut new_value = false;
        let mut editor = Id::NULL;
        ui.horizontal(|ui| {
            label_column_lines(ui, t, label, can_set);
            let width = (ui.available_width() - 6.0).clamp(60.0, 170.0);
            let shown = if field.shown.is_empty() { " ".to_owned() } else { field.shown.clone() };
            let combo = egui::ComboBox::from_id_salt(("shape_data_combo", page, id, &field.row))
                .selected_text(RichText::new(shown).font(theme::font(size::LABEL)).color(t.text))
                .width(width);
            let out = ui.add_enabled_ui(can_set, |ui| {
                combo.show_ui(ui, |ui| {
                    work::count(|w| w.choice_lists_made += 1);
                    for (at, (text, value)) in choices_of(field).enumerate() {
                        let on = value == field.shown || text == field.shown;
                        let resp = ui.selectable_label(on, text);
                        self.note(format!("{name}.item.{at}"), resp.rect, true);
                        if resp.clicked() {
                            chosen = Some(value.to_owned());
                        }
                    }
                    if field.kind == "variable_list" {
                        let resp = ui.selectable_label(false, "New value...");
                        self.note(format!("{name}.new"), resp.rect, true);
                        if resp.clicked() {
                            new_value = true;
                        }
                    }
                })
            });
            editor = out.inner.response.id;
            let response = out.inner.response.screen_tip(tip);
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, can_set, shown_label(field)));
            self.note(name.to_owned(), response.rect, can_set);
        });
        if let Some(value) = chosen {
            match self.execute("shapedata.set", &json!({"id": id, "page": page, "row": field.row, "value": value})) {
                Ok(_) => self.field_accepted(),
                Err(e) => self.field_refused(name, crate::dialogs::shape_data::words(&e), page, &[id]),
            }
        }
        if new_value {
            self.ui.panes.data.typing = Some((page, id, field.row.clone()));
            self.ui.panes.fields.focus_next = Some(name.to_owned());
        }
        if let Some(refusal) = self.pane_field_refusal(name).map(str::to_owned) {
            ui.add(egui::Label::new(RichText::new(refusal).font(theme::font(size::LABEL - 1.0)).color(t.notice_text)).wrap());
        }
        editor
    }

    /// A value typed in a field of this pane, sent at the top of a frame (`fields.rs`): one `shapedata.set` for the shape the field showed.
    pub(super) fn send_data_typed(&mut self, typed: super::fields::Typed) {
        let Some(row) = typed.name.strip_prefix("pane.data.").map(str::to_owned) else { return };
        let Some(id) = typed.ids.first().copied().filter(|_| typed.ids.len() == 1) else { return };
        let params = json!({"id": id, "page": typed.page, "row": row, "value": typed.text});
        match self.execute("shapedata.set", &params) {
            Ok(_) => self.field_accepted(),
            Err(e) => self.field_refused(&typed.name, crate::dialogs::shape_data::words(&e), typed.page, &typed.ids),
        }
        // A value that was typed ends the text box of a variable list, whether it was taken or not.
        if matches!(&self.ui.panes.data.typing, Some((p, i, r)) if (*p, *i) == (typed.page, id) && *r == row) {
            self.ui.panes.data.typing = None;
        }
    }

    /// A drawing replaced the open one: the answer and the text box are forgotten.
    pub(super) fn forget_shape_data_pane(&mut self) {
        self.ui.panes.data = DataCache::default();
    }
}

/// The choices of a drop-down, borrowed from the field: the text shown and the value sent. A boolean has two, and a list its items and (blank).
fn choices_of(field: &FieldView) -> impl Iterator<Item = (&str, &str)> + '_ {
    let boolean = field.kind == "boolean";
    let both = boolean.then_some([("TRUE", "true"), ("FALSE", "false")]).into_iter().flatten();
    let listed = (!boolean).then(|| field.items.iter().map(|item| (item.as_str(), item.as_str())).chain([("(blank)", "")]));
    both.chain(listed.into_iter().flatten())
}

fn cut(text: &str, most: usize) -> String {
    if text.chars().count() <= most {
        return text.to_owned();
    }
    let mut out: String = text.chars().take(most.saturating_sub(1)).collect();
    out.push('\u{2026}');
    out
}

/// The name a field is shown by: its label, or the row's name when the label is empty.
fn shown_label(field: &FieldView) -> &str {
    if field.label.is_empty() { field.row.as_str() } else { field.label.as_str() }
}

fn listing_of(answer: &Value) -> Listing {
    let text = |v: &Value, key: &str| v.get(key).and_then(Value::as_str).unwrap_or("").to_owned();
    let fields = answer
        .get("fields")
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .map(|f| FieldView {
                    row: text(f, "row"),
                    label: text(f, "label"),
                    kind: text(f, "type"),
                    shown: text(f, "shown"),
                    value: text(f, "value"),
                    unit: f.get("unit").and_then(Value::as_str).map(str::to_owned),
                    prompt: text(f, "prompt"),
                    items: f
                        .get("items")
                        .and_then(Value::as_array)
                        .map(|i| i.iter().filter_map(|s| s.as_str().map(str::to_owned)).collect())
                        .unwrap_or_default(),
                })
                .collect()
        })
        .unwrap_or_default();
    Listing { name: text(answer, "name"), fields, error: None }
}
