//! The Ruler & Grid dialog: View > Show's launcher (`RulerAndGridDialog`).
//!
//! Each field has a Horizontal and a Vertical column: Rulers, with Subdivisions and Ruler zero, and Grid, with Grid spacing, Minimum spacing and Grid
//! origin. A length is shown in the page's drawing unit, and a number typed with no unit is in it. It opens with the page's values (Fine
//! and 0 in a blank drawing, a page that holds no cell, not the Normal). Nothing is sent until OK, which sends one
//! `page.ruler_grid` with the fields that were changed and nothing else; Cancel and Escape change nothing. A value out of range is refused in words
//! with the dialog left open: a text that is no length, a Minimum spacing below 0, a fixed grid with a Minimum spacing of 0 and a length
//! too large, by the engine's own rule (`draw::ruler_grid::check`), which the command applies again. `docs/commands/page.md`, "Ruler & Grid", gives
//! the rules.

mod axis_draft;

use axis_draft::AxisDraft;

use diacraft_engine::EngineError;
use diacraft_engine::draw::ruler_grid::{self, AxisChange, GridKind, LengthField, RulerGrid, Subdivisions};
use diacraft_engine::draw::units_per_inch;
use diacraft_units::Unit;
use egui::{Context, Id, Key, Modifiers, Rect, RichText, Ui, vec2};
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::panes::measure::parse_length;
use crate::window::theme::{self, Tokens, size};

/// The most characters a length box takes: a length with its unit, or a short sum, and a longer text is no length the dialog could use.
const FIELD_CHARS: usize = 32;

/// The width of a column of boxes, in points, in a window wide enough for it; a narrower one narrows the columns down to [`COLUMN_LEAST`].
const COLUMN_W: f32 = 120.0;
const COLUMN_LEAST: f32 = 64.0;

/// The room the captions' column and the spaces take beside the two columns of boxes, in points.
const CAPTIONS_W: f32 = 150.0;

/// The Ruler & Grid dialog while it is open: the page it opened on, the unit its lengths are shown in, what it opened with and what it holds now.
pub(crate) struct RulerGridDialog {
    page: u32,
    unit: Unit,
    /// Drawing inches to a paper inch on the page (`draw::units_per_inch`): the command takes paper inches.
    k: f64,
    start: [AxisDraft; 2],
    draft: [AxisDraft; 2],
    error: Option<String>,
    /// The width of a column of boxes in this frame.
    column: f32,
}

impl RulerGridDialog {
    /// What the person changed on one axis, lengths in drawing inches; `Err` holds the words that refuse a text that is no length. A choice taken and
    /// given back, and a box whose text is as it opened, are no change: a length the box shows rounded is never written back rounded, and a density no
    /// list names (10, 20) stays while its field is not touched.
    fn change(&self, vertical: bool) -> Result<AxisChange, String> {
        let index = usize::from(vertical);
        let (Some(start), Some(now)) = (self.start.get(index), self.draft.get(index)) else { return Ok(AxisChange::default()) };
        let length = |field: LengthField| -> Result<Option<f64>, String> {
            let (was, is) = (start.text(field).trim(), now.text(field).trim());
            if was == is {
                return Ok(None);
            }
            parse_length(is, self.unit).map(Some).map_err(|words| format!("{} ({}): {words}", caption(field), axis_caption(vertical)))
        };
        Ok(AxisChange {
            grid: (now.grid != start.grid).then_some(now.grid),
            min_spacing: length(LengthField::MinSpacing)?,
            grid_origin: length(LengthField::GridOrigin)?,
            subdivisions: (now.subdivisions != start.subdivisions).then_some(now.subdivisions),
            ruler_zero: length(LengthField::RulerZero)?,
        })
    }
}

impl DiacraftApp {
    /// The Ruler & Grid dialog as tests and agents see it: `null` while it is closed, else what each field of each axis holds, the unit and the words of a refusal.
    pub(crate) fn ruler_grid_state(&self) -> Value {
        match self.ui.ruler_grid.as_ref() {
            None => Value::Null,
            Some(d) => json!({
                "page": d.page,
                "unit": d.unit.code(),
                "x": d.draft.first().map(AxisDraft::json),
                "y": d.draft.get(1).map(AxisDraft::json),
                "error": d.error,
            }),
        }
    }

    /// Opens the dialog on the page on view with what its cells say; one that is open stays as it is.
    pub(crate) fn open_ruler_grid(&mut self) -> diacraft_engine::Result<()> {
        if self.ui.ruler_grid.is_some() {
            return Ok(());
        }
        let refuse = |msg: &str| EngineError::BadParams { cmd: "window.rulerGrid".to_owned(), msg: msg.to_owned() };
        let page = self.current_page().ok_or_else(|| refuse("no document open"))?;
        let doc = self.session().document().ok_or_else(|| refuse("no document open"))?;
        let now = ruler_grid::ruler_grid(doc, page).map_err(|e| e.into_engine("window.rulerGrid"))?;
        let k = units_per_inch(doc, page);
        let start = [AxisDraft::of(&now.x, now.unit), AxisDraft::of(&now.y, now.unit)];
        self.ui.ruler_grid = Some(RulerGridDialog { page, unit: now.unit, k, draft: start.clone(), start, error: None, column: COLUMN_W });
        Ok(())
    }

    pub(crate) fn close_ruler_grid(&mut self) {
        self.ui.ruler_grid = None;
    }

    /// The page's fields now, to check a change against.
    fn ruler_grid_now(&self, page: u32) -> Option<RulerGrid> {
        ruler_grid::ruler_grid(self.session().document()?, page).ok()
    }

    /// OK: one `page.ruler_grid` with what was changed, or nothing when nothing was. A text that is no length, or a value out of range, is refused in words and the
    /// dialog stays open.
    fn apply_ruler_grid(&mut self) {
        let Some(d) = self.ui.ruler_grid.as_ref() else { return };
        let (page, k) = (d.page, d.k);
        let changes = d.change(false).and_then(|x| d.change(true).map(|y| (x, y)));
        let result = match changes {
            Err(words) => Err(words),
            Ok((x, y)) if x.is_empty() && y.is_empty() => Ok(()),
            Ok((x, y)) => match self.ruler_grid_now(page).map(|now| ruler_grid::check(&now, &x, &y)) {
                Some(Err(r)) => Err(format!("{} ({}) {}.", caption(r.field), axis_caption(r.vertical), r.why)),
                _ => {
                    let mut map = Map::new();
                    map.insert("page".to_owned(), json!(page));
                    axis_params(&mut map, axis_word(false), &x, k);
                    axis_params(&mut map, axis_word(true), &y, k);
                    self.execute("page.ruler_grid", &Value::Object(map)).map(|_| ()).map_err(|e| match e {
                        EngineError::BadParams { msg, .. } => msg,
                        other => other.to_string(),
                    })
                }
            },
        };
        match result {
            Ok(()) => self.close_ruler_grid(),
            Err(words) => {
                if let Some(d) = self.ui.ruler_grid.as_mut() {
                    d.error = Some(words);
                }
            }
        }
    }

    pub(crate) fn ruler_grid_dialog(&mut self, ctx: &Context, t: Tokens) {
        // Enter is OK, but not while a box has the keyboard: there Enter ends the typing.
        let typing = ctx.text_edit_focused();
        // Escape with a list open closes the list and not the dialog: egui closes the list on the key in this frame, so whether one was open is read first.
        let list_was_open = egui::Popup::is_any_open(ctx);
        let Some(mut d) = self.ui.ruler_grid.take() else { return };
        let (mut ok, mut cancel) = (false, false);
        let width_now = (ctx.content_rect().width() - 60.0).clamp(240.0, 380.0);
        d.column = ((width_now - CAPTIONS_W) / 2.0).clamp(COLUMN_LEAST, COLUMN_W);
        let mut seen: Vec<(String, Rect, bool)> = Vec::new();
        let width = width_now;
        let modal = egui::Modal::new(Id::unique("ruler_grid_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            ui.label(RichText::new("Ruler & Grid").font(theme::font(size::TAB + 1.0)).color(t.text));
            ui.add_space(6.0);
            // One grid for both groups, so that the Horizontal and Vertical columns line up.
            egui::Grid::new("rulergrid.fields").num_columns(3).spacing(vec2(10.0, 6.0)).show(ui, |ui| {
                ui.label("");
                for vertical in [false, true] {
                    ui.label(RichText::new(axis_caption(vertical)).font(theme::font(size::LABEL)).color(t.text_dim));
                }
                ui.end_row();
                heading(ui, &t, "Rulers");
                choices_row(ui, &t, "Subdivisions", "subdivisions", &mut d, &mut seen);
                length_row(ui, &t, LengthField::RulerZero, &mut d, &mut seen);
                heading(ui, &t, "Grid");
                choices_row(ui, &t, "Grid spacing", "grid", &mut d, &mut seen);
                length_row(ui, &t, LengthField::MinSpacing, &mut d, &mut seen);
                length_row(ui, &t, LengthField::GridOrigin, &mut d, &mut seen);
            });
            ui.add_space(8.0);
            if let Some(error) = &d.error {
                let said = ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
                seen.push(("rulergrid.error".to_owned(), said.rect, true));
                ui.add_space(4.0);
            }
            ui.horizontal(|ui| {
                crate::window::widgets::dialog_help(ui, "ruler_grid", None);
                for (label, key, primary) in [("OK", "rulergrid.ok", true), ("Cancel", "rulergrid.cancel", false)] {
                    let b = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
                    seen.push((key.to_owned(), b.rect, true));
                    if b.clicked() {
                        if primary { ok = true } else { cancel = true }
                    }
                }
            });
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if !list_was_open && !egui::Popup::is_any_open(ctx) {
            if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
                cancel = true;
            }
            if !typing && crate::window::widgets::take_default_enter(ctx) {
                ok = true;
            }
        }
        self.ui.ruler_grid = Some(d);
        if cancel {
            self.close_ruler_grid();
        } else if ok {
            self.apply_ruler_grid();
        }
    }
}

/// A length field's caption.
fn caption(field: LengthField) -> &'static str {
    match field {
        LengthField::MinSpacing => "Minimum spacing",
        LengthField::GridOrigin => "Grid origin",
        LengthField::RulerZero => "Ruler zero",
    }
}

/// An axis's column caption.
fn axis_caption(vertical: bool) -> &'static str {
    if vertical { "Vertical" } else { "Horizontal" }
}

/// The name an axis is known by in the elements and the command's keys.
fn axis_word(vertical: bool) -> &'static str {
    if vertical { "y" } else { "x" }
}

/// The parameters of `page.ruler_grid` for one axis's change, lengths in paper inches.
fn axis_params(map: &mut Map<String, Value>, axis: &str, change: &AxisChange, k: f64) {
    let k = if k.is_finite() && k > 0.0 { k } else { 1.0 };
    if let Some(grid) = change.grid {
        map.insert(format!("grid_{axis}"), json!(grid.word()));
    }
    if let Some(subdivisions) = change.subdivisions {
        map.insert(format!("subdivisions_{axis}"), json!(subdivisions.word()));
    }
    for (key, value) in [("min_spacing", change.min_spacing), ("grid_origin", change.grid_origin), ("ruler_zero", change.ruler_zero)] {
        if let Some(v) = value {
            map.insert(format!("{key}_{axis}"), json!(v / k));
        }
    }
}

/// The heading of a group of rows, Rulers or Grid, in a row of its own.
fn heading(ui: &mut Ui, t: &Tokens, words: &str) {
    ui.label(RichText::new(words).font(theme::font(size::LABEL)).strong().color(t.text_dim));
    ui.end_row();
}

/// A row of two lists, Subdivisions (`key` `subdivisions`) or Grid spacing (`grid`): each is known by `rulergrid.<key>.<x|y>` and its rows, while it is open, by
/// `rulergrid.<key>.<x|y>.<word>`.
fn choices_row(ui: &mut Ui, t: &Tokens, label: &str, key: &str, d: &mut RulerGridDialog, seen: &mut Vec<(String, Rect, bool)>) {
    ui.label(RichText::new(label).font(theme::font(size::LABEL)).color(t.text));
    for vertical in [false, true] {
        let name = format!("rulergrid.{key}.{}", axis_word(vertical));
        let Some(axis) = d.draft.get_mut(usize::from(vertical)) else { continue };
        let rows: Vec<(&'static str, &'static str)> = if key == "grid" {
            GridKind::ALL.iter().map(|k| (k.word(), k.caption())).collect()
        } else {
            Subdivisions::ALL.iter().map(|k| (k.word(), k.caption())).collect()
        };
        let (current, shown) =
            if key == "grid" { (axis.grid.word(), axis.grid.caption()) } else { (axis.subdivisions.word(), axis.subdivisions.caption()) };
        let mut picked: Option<&'static str> = None;
        let combo = egui::ComboBox::from_id_salt(&name).width(d.column).selected_text(RichText::new(shown).font(theme::font(size::LABEL))).show_ui(
            ui,
            |ui| {
                for (word, words) in &rows {
                    let item = ui.selectable_label(current == *word, RichText::new(*words).font(theme::font(size::LABEL)));
                    seen.push((format!("{name}.{word}"), item.rect, true));
                    if item.clicked() {
                        picked = Some(word);
                    }
                }
            },
        );
        let words = format!("{label}, {}", axis_caption(vertical));
        combo.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, &words));
        seen.push((name, combo.response.rect, true));
        if let Some(word) = picked {
            if key == "grid" {
                if let Some(kind) = GridKind::from_word(word) {
                    axis.grid = kind;
                }
            } else if let Some(kind) = Subdivisions::from_word(word) {
                axis.subdivisions = kind;
            }
            d.error = None;
        }
    }
    ui.end_row();
}

/// A row of two length boxes, each known by `rulergrid.<field>.<x|y>`.
fn length_row(ui: &mut Ui, t: &Tokens, field: LengthField, d: &mut RulerGridDialog, seen: &mut Vec<(String, Rect, bool)>) {
    let key = match field {
        LengthField::MinSpacing => "min_spacing",
        LengthField::GridOrigin => "grid_origin",
        LengthField::RulerZero => "ruler_zero",
    };
    ui.label(RichText::new(caption(field)).font(theme::font(size::LABEL)).color(t.text));
    for vertical in [false, true] {
        let name = format!("rulergrid.{key}.{}", axis_word(vertical));
        let Some(axis) = d.draft.get_mut(usize::from(vertical)) else { continue };
        let text = match field {
            LengthField::MinSpacing => &mut axis.min_spacing,
            LengthField::GridOrigin => &mut axis.grid_origin,
            LengthField::RulerZero => &mut axis.ruler_zero,
        };
        let edit =
            ui.add(egui::TextEdit::singleline(text).id_salt(&name).desired_width(d.column).char_limit(FIELD_CHARS).font(theme::font(size::LABEL)));
        let words = format!("{}, {}", caption(field), axis_caption(vertical));
        edit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, &words));
        if edit.changed() {
            d.error = None;
        }
        seen.push((name, edit.rect, true));
    }
    ui.end_row();
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/dialogs/ruler_grid/tests.rs"]
mod tests;
