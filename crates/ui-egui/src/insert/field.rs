//! Insert, Text, Field: the Field dialog.
//!
//! A Category list, the Field name list of the category chosen, a Custom formula box, a sample and a Data Format list. The lists are the
//! engine's (`text.field_choices`), and the sample is its answer to `text.field_sample`, which changes nothing. OK sends one `text.insert_field`,
//! one undo step, at the caret of an open text box, which ends its edit first and opens again after the field, or at the end of the text of the
//! one shape selected; a refusal is said in the dialog, which stays open. More Fields... of a data graphic item's editor opens it with the
//! categories, a Custom formula box live for Custom Formula alone and no sample or Data Format list, and its OK gives the editor the
//! field and sends nothing. `docs/commands/clipboard.md`, "Fields" and "The Insert tab in the window", gives the rules.

mod dialog_phases;

use dialog_phases::{field_custom_formula, field_enter_key, field_error_and_buttons, field_escape_key, field_formats, field_lists};

use std::sync::atomic::{AtomicU64, Ordering};

use diacraft_engine::Result;
use diacraft_engine::doc::Document;
use diacraft_engine::draw::shapedata;
use egui::{Context, Id, RichText};
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::commands::bad;
use crate::window::theme::{self, Tokens, size};

/// Counts the openings, so that each has a card of its own: egui keeps the size and the scroll of a card by its id.
static OPENINGS: AtomicU64 = AtomicU64::new(0);

/// The categories More Fields... lists, in its order.
const ITEM_CATEGORIES: [&str; 7] = ["shape_data", "date_time", "document", "page", "geometry", "user_cell", "custom"];

/// A field of a category, as `text.field_choices` lists it.
#[derive(Clone, Debug, PartialEq)]
struct FieldChoice {
    id: String,
    label: String,
    /// `text`, `number`, `date`, `duration` or `currency`: which formats the Data Format list offers.
    kind: String,
    formula: String,
}

/// A category of the dialog.
#[derive(Clone, Debug, PartialEq)]
struct Category {
    id: String,
    label: String,
    fields: Vec<FieldChoice>,
    /// What the Field name list says when the category has no field; no words when empty.
    none: &'static str,
}

/// One format of the Data Format list: the text a `Format` cell holds, and how the list says it.
#[derive(Clone, Debug, PartialEq)]
struct Format {
    picture: String,
    label: String,
}

/// What the field chosen is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Purpose {
    /// Insert, Text, Field: it goes into the text of shape `id`.
    Text {
        id: u32,
        /// The character of the shape's text the field goes before (where the caret was), or the end.
        at: Option<usize>,
        /// A text box was open when the dialog was: it opens again after the field is in.
        was_editing: bool,
    },
    /// More Fields... of a data graphic item: it goes into the item editor's Data field. `shape` is the shape selected, whose rows are listed.
    Item { shape: Option<u32> },
}

/// The Field dialog while it is open.
#[derive(Clone, Debug)]
pub(crate) struct FieldDialog {
    /// Which opening this is: each has a card of its own.
    opening: u64,
    page: u32,
    purpose: Purpose,
    categories: Vec<Category>,
    dates: Vec<Format>,
    numbers: Vec<Format>,
    texts: Vec<Format>,
    /// The category chosen; none yet as More Fields... opens.
    cat: Option<usize>,
    field: usize,
    /// The Custom formula box.
    formula: String,
    /// The Data Format list's choice: 0 is the field's own format, the others the formats of its kind.
    format: usize,
    /// How the field would look, or why it cannot.
    sample: std::result::Result<String, String>,
    /// What the last OK was refused with.
    error: Option<String>,
    /// The sample is out of date: asked again before the next frame draws.
    stale: bool,
}

/// What a press in the Field dialog chose, taken after the card is drawn.
#[derive(Default)]
struct Pressed {
    ok: bool,
    cancel: bool,
}

impl FieldDialog {
    fn category(&self) -> Option<&Category> {
        self.cat.and_then(|n| self.categories.get(n))
    }

    fn is_custom(&self) -> bool {
        self.category().is_some_and(|c| c.id == "custom")
    }

    fn for_item(&self) -> bool {
        matches!(self.purpose, Purpose::Item { .. })
    }

    /// What a data graphic item holds for the choice: a Shape Data field by its label in braces, a field of another category by the formula Insert > Field would put in the
    /// text, a custom formula as typed. `None` while nothing is chosen.
    fn item_field(&self) -> Option<String> {
        let category = self.category()?;
        if category.id == "custom" {
            let typed = self.formula.trim();
            return (!typed.is_empty()).then(|| typed.to_owned());
        }
        let choice = self.choice()?;
        Some(if category.id == "shape_data" { format!("{{{}}}", choice.label) } else { choice.formula.clone() })
    }

    /// Whether OK can be used: a field whose sample the engine gives, or, for an item, a choice or a formula.
    fn can_ok(&self) -> bool {
        if self.for_item() { self.item_field().is_some() } else { self.sample.is_ok() }
    }

    fn choice(&self) -> Option<&FieldChoice> {
        self.category().and_then(|c| c.fields.get(self.field))
    }

    /// The formats the Data Format list offers for the field chosen.
    fn formats(&self) -> &[Format] {
        match self.choice().map(|c| c.kind.as_str()) {
            Some("date") => &self.dates,
            Some("number" | "currency") => &self.numbers,
            Some("duration") => &[],
            _ => &self.texts,
        }
    }

    /// The params that make the field (and its sample) in a shape's text: the category, the field or the formula, and the format when one of the list is chosen.
    fn params(&self) -> Option<Value> {
        let Purpose::Text { id, .. } = self.purpose else { return None };
        let category = self.category()?;
        let mut map = Map::new();
        map.insert("id".to_owned(), json!(id));
        map.insert("page".to_owned(), json!(self.page));
        map.insert("category".to_owned(), json!(category.id));
        if category.id == "custom" {
            map.insert("formula".to_owned(), json!(self.formula.trim()));
        } else {
            map.insert("field".to_owned(), json!(self.choice()?.id));
        }
        if self.format > 0
            && let Some(f) = self.formats().get(self.format - 1)
        {
            map.insert("format".to_owned(), json!(f.picture));
        }
        Some(Value::Object(map))
    }
}

impl DiacraftApp {
    /// The dialog's state for the window state and the tests: `null` when it is closed.
    pub(crate) fn field_state(&self) -> Value {
        let Some(d) = &self.ui.insert.field else { return Value::Null };
        let (purpose, id, at) = match d.purpose {
            Purpose::Text { id, at, .. } => ("text", Some(id), at),
            Purpose::Item { shape } => ("dataGraphicItem", shape, None),
        };
        json!({
            "for": purpose,
            "id": id,
            "page": d.page,
            "at": at,
            "category": d.category().map(|c| c.id.clone()),
            "names": d.category().map_or_else(Vec::new, |c| c.fields.iter().map(|f| f.label.clone()).collect()),
            "field": d.choice().map(|c| c.id.clone()),
            "formula": d.formula,
            "format": d.format,
            "sample": d.sample.clone().unwrap_or_default(),
            "sampleError": d.sample.clone().err(),
            "error": d.error,
        })
    }

    /// Whether Field can run now, and if not why: a text box is open, or one shape is selected.
    pub(crate) fn field_enabled(&self) -> std::result::Result<(), String> {
        self.command_enabled("text.insert_field")?;
        if self.ui.edit.editing_text() || self.one_shape_selected().is_some() {
            Ok(())
        } else {
            Err("select one shape, or open its text, to put a field in it".to_owned())
        }
    }

    /// Opens the dialog. A text box that is open ends first and its caret is where the field goes; the engine is asked what the dialog lists (`text.field_choices`).
    pub(crate) fn open_field(&mut self) -> Result<()> {
        const ID: &str = "window.field";
        if self.ui.insert.field.is_some() {
            return Ok(());
        }
        let was_editing = self.ui.edit.editing_text();
        let caret = self.edited_text_selection().map(|(start, _)| start);
        // What was typed is kept: the field goes into the text the engine has.
        self.commit_pending_text();
        let (page, id) = self.one_shape_selected().ok_or_else(|| bad(ID, "select one shape, or open its text, to put a field in it"))?;
        let answer = self.execute("text.field_choices", &json!({"id": id, "page": page}))?;
        let categories = categories_of(&answer);
        if categories.is_empty() {
            return Err(bad(ID, "the engine lists no field categories"));
        }
        let formats = answer.get("formats");
        // Date/Time is the category a person most often wants after the text.
        let cat = categories.iter().position(|c| c.id == "date_time").unwrap_or(0);
        self.ui.insert.field = Some(FieldDialog {
            opening: OPENINGS.fetch_add(1, Ordering::Relaxed),
            page,
            purpose: Purpose::Text { id, at: caret, was_editing },
            categories,
            dates: formats_of(formats.and_then(|f| f.get("date"))),
            numbers: formats_of(formats.and_then(|f| f.get("number"))),
            texts: formats_of(formats.and_then(|f| f.get("text"))),
            cat: Some(cat),
            field: 0,
            formula: String::new(),
            format: 0,
            sample: Err(String::new()),
            error: None,
            stale: true,
        });
        Ok(())
    }

    /// Opens the dialog for the Data field of a data graphic item of page `page` (More Fields...): no category is chosen yet. `shape` is the shape selected, whose Shape Data and
    /// user-defined cells are listed; with none selected, Shape Data lists nothing.
    pub(crate) fn open_item_field(&mut self, page: u32, shape: Option<u32>) -> Result<()> {
        const ID: &str = "window.dataGraphicItem";
        if self.ui.insert.field.is_some() {
            return Ok(());
        }
        let mut params = json!({"page": page});
        if let (Some(id), Some(map)) = (shape, params.as_object_mut()) {
            map.insert("id".to_owned(), json!(id));
        }
        let answer = self.execute("text.field_choices", &params)?;
        let mut listed = categories_of(&answer);
        let mut categories: Vec<Category> =
            ITEM_CATEGORIES.iter().filter_map(|id| listed.iter().position(|c| c.id == *id).map(|at| listed.remove(at))).collect();
        if categories.is_empty() {
            return Err(bad(ID, "the engine lists no field categories"));
        }
        for category in &mut categories {
            match category.id.as_str() {
                "shape_data" => list_item_shape_data(category, self.session.document(), page, shape),
                "user_cell" if shape.is_none() => category.none = "Select a shape to list its cells.",
                _ => {}
            }
        }
        self.ui.insert.field = Some(FieldDialog {
            opening: OPENINGS.fetch_add(1, Ordering::Relaxed),
            page,
            purpose: Purpose::Item { shape },
            categories,
            dates: Vec::new(),
            numbers: Vec::new(),
            texts: Vec::new(),
            cat: None,
            field: 0,
            formula: String::new(),
            format: 0,
            sample: Ok(String::new()),
            error: None,
            stale: false,
        });
        Ok(())
    }

    pub(crate) fn close_field(&mut self) {
        self.ui.insert.field = None;
    }

    /// Closes the dialog when it is the one More Fields... opened: it goes with the item's dialog.
    pub(crate) fn close_item_field(&mut self) {
        if self.ui.insert.field.as_ref().is_some_and(FieldDialog::for_item) {
            self.close_field();
        }
    }

    /// Asks the engine how the field chosen would look.
    fn refresh_field_sample(&mut self) {
        let Some(params) = self.ui.insert.field.as_ref().and_then(FieldDialog::params) else {
            if let Some(d) = self.ui.insert.field.as_mut() {
                d.sample = Err("this category has no fields on this shape".to_owned());
                d.stale = false;
            }
            return;
        };
        let custom_empty = params.get("formula").and_then(Value::as_str).is_some_and(str::is_empty);
        let sample = if custom_empty {
            Err("type a formula".to_owned())
        } else {
            self.execute("text.field_sample", &params)
                .map(|a| a.get("shown").and_then(Value::as_str).unwrap_or("").to_owned())
                .map_err(|e| e.to_string())
        };
        if let Some(d) = self.ui.insert.field.as_mut() {
            d.sample = sample;
            d.stale = false;
        }
    }

    /// OK: one `text.insert_field`, and the dialog closes; a refusal is said in the dialog, which stays. For a data graphic item the choice goes to the item's dialog, and nothing is sent.
    fn apply_field(&mut self) {
        let Some(dialog) = self.ui.insert.field.clone() else { return };
        let Purpose::Text { id, at, was_editing } = dialog.purpose else {
            if let Some(field) = dialog.item_field() {
                self.close_field();
                self.set_data_graphic_item_field(field);
            }
            return;
        };
        let Some(mut params) = dialog.params() else { return };
        if let (Some(at), Some(map)) = (at, params.as_object_mut()) {
            map.insert("at".to_owned(), json!(at));
        }
        match self.execute("text.insert_field", &params) {
            Ok(_) => {
                self.close_field();
                if was_editing {
                    // The box opens again over the shape, with the caret where it was.
                    let caret = at.map(|n| (n, n));
                    self.reopen_text(dialog.page, id, caret);
                }
            }
            Err(e) => {
                if let Some(open) = self.ui.insert.field.as_mut() {
                    open.error = Some(e.to_string());
                }
            }
        }
    }

    pub(crate) fn field_dialog(&mut self, ctx: &Context, t: Tokens) {
        self.field_prepare();
        let Some(mut dialog) = self.ui.insert.field.take() else { return };
        let screen = ctx.content_rect();
        let width = (screen.width() - 60.0).clamp(320.0, 580.0);
        let mut pressed = Pressed::default();
        // A list that is open closes on Escape in the frame it is pressed, before the dialog could see it: whether one is open is asked before the dialog is drawn.
        let list_open = egui::Popup::is_any_open(ctx);
        field_enter_key(ctx, list_open, &dialog, &mut pressed);
        let mut seen: Vec<(String, egui::Rect, bool)> = Vec::new();
        let mut changed = false;
        let modal =
            egui::Modal::new(Id::unique(("field_dialog", dialog.opening))).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
                ui.set_width(width);
                ui.label(RichText::new("Field").font(theme::font(size::TAB + 1.0)).color(t.text));
                ui.add_space(8.0);
                changed |= field_lists(ui, &t, width, &mut dialog, &mut seen);
                changed |= field_custom_formula(ui, &t, &mut dialog, &mut seen);
                changed |= field_formats(ui, &t, &mut dialog, &mut seen);
                field_error_and_buttons(ui, &t, &dialog, &mut seen, &mut pressed);
            });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        self.field_note_seen(seen);
        field_escape_key(ctx, list_open, &mut pressed);
        self.field_finish(dialog, pressed, changed);
    }
}

/// The categories `text.field_choices` answers, each with its fields.
fn categories_of(answer: &Value) -> Vec<Category> {
    let text = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).map(str::to_owned);
    answer
        .get("categories")
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .filter_map(|c| {
                    Some(Category {
                        id: text(c, "id")?,
                        label: text(c, "label")?,
                        fields: c
                            .get("fields")?
                            .as_array()?
                            .iter()
                            .filter_map(|f| {
                                Some(FieldChoice {
                                    id: text(f, "id")?,
                                    label: text(f, "label")?,
                                    kind: text(f, "type")?,
                                    formula: text(f, "formula").unwrap_or_default(),
                                })
                            })
                            .collect(),
                        none: "This shape has none.",
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// The Shape Data rows of shape `id` that `listed` names (the ones a formula can write), as a person knows them: by label, in the order the Shape Data window lists them. A label with a
/// brace cannot be written in braces, and of two fields with one label an item reads the first, so it is listed once.
fn by_label(doc: &Document, page: u32, id: u32, listed: &[FieldChoice]) -> Vec<FieldChoice> {
    let Ok(read) = shapedata::read_fields(doc, page, id) else { return Vec::new() };
    let mut out: Vec<FieldChoice> = Vec::new();
    for field in &read.fields {
        let Some(row) = listed.iter().find(|c| c.id == field.row) else { continue };
        let label = if field.label.trim().is_empty() { &field.row } else { &field.label };
        if label.contains(['{', '}']) || out.iter().any(|c| c.label.to_lowercase() == label.to_lowercase()) {
            continue;
        }
        out.push(FieldChoice { label: label.clone(), ..row.clone() });
    }
    out
}

/// The Shape Data list of a data graphic item: the fields of the shape selected, by label, and **with no shape selected nothing, and no words** (the list does not ask for a
/// shape). This function alone holds that rule.
fn list_item_shape_data(data: &mut Category, doc: Option<&Document>, page: u32, shape: Option<u32>) {
    match shape {
        Some(id) => data.fields = doc.map_or_else(Vec::new, |doc| by_label(doc, page, id, &data.fields)),
        None => {
            data.fields = Vec::new();
            data.none = "";
        }
    }
}

fn formats_of(list: Option<&Value>) -> Vec<Format> {
    list.and_then(Value::as_array)
        .map(|l| {
            l.iter()
                .filter_map(|f| {
                    Some(Format {
                        picture: f.get("picture")?.as_str()?.to_owned(),
                        label: f.get("label").and_then(Value::as_str).unwrap_or("").to_owned(),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}
