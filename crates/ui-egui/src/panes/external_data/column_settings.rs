//! Column Settings: the columns of a data set, each to show or hide, put in order, rename, give a type (Types and Units, `types_units.rs`) and a
//! width.
//!
//! **Everything is a draft until OK**, and Cancel discards it. OK sends one `data.columns` for each column that was changed, as one step of Undo named Column Settings. A name
//! that is empty or that another column has, and a width outside 16 to 2,000 pixels, are refused: nothing is sent and the dialog says why.
//!
//! The order the changes are sent in matters twice over, and [`changes`] holds to both: a column is moved after those that end before it, and where one column takes the name
//! another is giving up (two swapping theirs), the names are changed first, in an order in which each is free when it is given.
//!
//! **Provisional**: the name of the undo step is DiaCraft's own.

mod line;

use diacraft_engine::doc::{MAX_NAME_CHARS, lang, page_name_key};
use diacraft_engine::{EngineError, MAX_BATCH_STEPS, Result};
use egui::{Context, Id, Key, Modifiers, RichText, TextEdit, Ui, WidgetInfo, vec2};
use serde_json::{Map, Value, json};

use super::currency_names::currencies;
use super::types_units::{Outcome, TypesUnits};
use crate::app::DiacraftApp;
use crate::dialogs::shape_data::words as refusal_words;
use crate::insert::links::{heading, list_row};
use crate::window::theme::{self, Tokens, size};
use line::Line;

/// The window command that opens the dialog.
const ID: &str = "window.columnSettings";
/// The name of the dialog's one step of Undo.
const STEP: &str = "Column Settings";
const WIDTH_WORDS: &str = "Width in pixels is a whole number from 16 to 2,000.";
/// The width of the dialog's column of action buttons, in points.
const BUTTONS_W: f32 = 112.0;

/// Why OK is refused: the line it is about, and the words.
enum Refusal {
    /// A name that is empty, or that another column has. The name the column had comes back.
    Name(usize, String),
    Width(usize),
}

/// A name being typed in its line: which, what it held before, and whether its box has yet to take the keyboard.
struct Renaming {
    line: usize,
    before: String,
    focus: bool,
}

/// What a button or a line asked.
#[derive(Clone, Copy)]
enum Press {
    Choose(usize),
    Up,
    Down,
    Rename,
    Reset,
    Type,
    Ok,
    Cancel,
}

/// What a frame of the dialog asked: the press, and whether a renamed line ended with its name kept.
#[derive(Default)]
struct Pressed {
    press: Option<Press>,
    rename_ended: Option<bool>,
}

/// The Column Settings dialog, while it is open.
pub(super) struct ColumnSettings {
    set: u32,
    /// The columns, in the order the dialog shows them.
    lines: Vec<Line>,
    /// The line highlighted.
    chosen: usize,
    renaming: Option<Renaming>,
    /// Why OK was refused.
    error: Option<String>,
    /// Types and Units, over this dialog.
    types: Option<TypesUnits>,
}

type Seen = Vec<(String, egui::Rect, bool)>;

impl ColumnSettings {
    /// What the window state says of the dialog.
    pub(super) fn state(&self) -> Value {
        let column = |line: &Line| {
            json!({
                "identity": &*line.was.identity,
                "name": line.name,
                "visible": line.visible,
                "width": line.width,
                "type": line.typing.as_ref().map_or(line.was.kind, |t| t.kind).word(),
            })
        };
        json!({
            "set": self.set,
            "columns": self.lines.iter().map(column).collect::<Vec<_>>(),
            "chosen": self.chosen,
            "renaming": self.renaming.is_some(),
            "error": self.error,
            "typesAndUnits": self.types.as_ref().map(TypesUnits::state),
        })
    }

    /// One line: a box that shows or hides the column, and its name, which is a box to type in while it is renamed.
    fn line_row(&mut self, ui: &mut Ui, t: &Tokens, at: usize, pressed: &mut Pressed, seen: &mut Seen) {
        let chosen = self.chosen == at;
        let renaming = self.renaming.as_mut().filter(|r| r.line == at);
        let Some(line) = self.lines.get_mut(at) else { return };
        ui.horizontal(|ui| {
            let tick = ui.add(egui::Checkbox::without_text(&mut line.visible));
            let shown = line.visible;
            let name = line.name.clone();
            tick.widget_info(|| WidgetInfo::selected(egui::Role::CheckBox, true, shown, format!("Show {name}")));
            seen.push((format!("columns.check.{at}"), tick.rect, true));
            if tick.clicked() {
                pressed.press = Some(Press::Choose(at));
            }
            let Some(renaming) = renaming else {
                if list_row(ui, t, &line.name, chosen, format!("columns.line.{at}"), seen) {
                    pressed.press = Some(Press::Choose(at));
                }
                return;
            };
            let typed = TextEdit::singleline(&mut line.name)
                .id_salt(("column_name", at))
                .font(theme::font(size::LABEL))
                .text_color(t.text)
                .desired_width(ui.available_width() - 8.0)
                .char_limit(MAX_NAME_CHARS)
                .show(ui)
                .response;
            typed.widget_info(|| WidgetInfo::labeled(egui::Role::TextInput, true, "Column name"));
            seen.push(("columns.name".to_owned(), typed.rect, true));
            if renaming.focus {
                typed.request_focus();
                renaming.focus = false;
            } else if typed.lost_focus() {
                // Escape puts the name back, and is not also the dialog's Cancel.
                pressed.rename_ended = Some(!ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)));
            }
        });
    }

    /// Ends the typing of a name, keeping it or putting back what the line held.
    fn end_rename(&mut self, keep: bool) {
        if let Some(renaming) = self.renaming.take()
            && !keep
            && let Some(line) = self.lines.get_mut(renaming.line)
        {
            line.name = renaming.before;
        }
    }

    /// Does what a button or a line asked, other than OK and Cancel.
    fn apply(&mut self, press: Press) {
        self.error = None;
        let at = self.chosen;
        match press {
            Press::Choose(line) => self.chosen = line,
            Press::Up if at > 0 && at < self.lines.len() => {
                self.lines.swap(at, at - 1);
                self.chosen = at - 1;
            }
            Press::Down if at + 1 < self.lines.len() => {
                self.lines.swap(at, at + 1);
                self.chosen = at + 1;
            }
            Press::Rename => {
                self.renaming = self.lines.get(at).map(|line| Renaming { line: at, before: line.name.clone(), focus: true });
            }
            Press::Reset => {
                if let Some(line) = self.lines.get_mut(at) {
                    line.name = line.was.identity.to_string();
                }
            }
            Press::Type => {
                self.types = self.lines.get(at).map(|line| {
                    let draft = line.typing.clone().unwrap_or_else(|| line.shown.clone());
                    TypesUnits::new(at, &line.name, draft, &line.was)
                });
            }
            Press::Up | Press::Down | Press::Ok | Press::Cancel => {}
        }
    }
}

impl DiacraftApp {
    /// `window.columnSettings {set?}`: opens Column Settings for the data set `set`, or for the one whose tab is in front, its first column highlighted.
    pub(crate) fn open_column_settings(&mut self, set: Option<u32>) -> Result<()> {
        let bad = |msg: String| EngineError::BadParams { cmd: ID.to_owned(), msg };
        let id = set.or_else(|| self.external_data_front()).ok_or_else(|| bad("the drawing holds no data set".to_owned()))?;
        let doc = self.session.document().ok_or_else(|| bad("no document open".to_owned()))?;
        let data = doc.data_sets.get(id).ok_or_else(|| bad(format!("no data set has id {id}")))?;
        let language = lang::document_language(doc, None).as_str().to_owned();
        let first = currencies().first().map_or("", |(code, _)| *code);
        let lines = data.columns_in_window().into_iter().enumerate().map(|(place, column)| Line::of(column, place, &language, first)).collect();
        self.ui.external_data.columns = Some(ColumnSettings { set: id, lines, chosen: 0, renaming: None, error: None, types: None });
        Ok(())
    }

    /// Column Settings, and Types and Units over it, while Column Settings is open.
    pub(super) fn column_settings_dialogs(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut d) = self.ui.external_data.columns.take() else { return };
        // A script or an agent can take the data set away under the dialog, which is then about nothing.
        if self.session.document().is_none_or(|doc| doc.data_sets.get(d.set).is_none()) {
            return;
        }
        let pressed = self.column_settings_card(ctx, t, &mut d);
        if let Some(mut types) = d.types.take() {
            match self.types_units_dialog(ctx, t, &mut types) {
                Outcome::Open => d.types = Some(types),
                Outcome::Chosen => {
                    if let Some(line) = d.lines.get_mut(types.line) {
                        line.typing = Some(types.draft);
                    }
                    ctx.request_repaint();
                }
                Outcome::Cancelled => ctx.request_repaint(),
            }
        }
        match pressed {
            Some(Press::Cancel) => ctx.request_repaint(),
            Some(Press::Ok) => self.ui.external_data.columns = self.apply_column_settings(d),
            Some(press) => {
                d.apply(press);
                ctx.request_repaint();
                self.ui.external_data.columns = Some(d);
            }
            None => self.ui.external_data.columns = Some(d),
        }
    }

    /// OK: sends the changes, or says why not. → the dialog, when it stays open.
    fn apply_column_settings(&mut self, mut d: ColumnSettings) -> Option<ColumnSettings> {
        match refusal(&d.lines) {
            Some(Refusal::Name(at, why)) => {
                if let Some(line) = d.lines.get_mut(at) {
                    line.name = line.was.display_name.to_string();
                }
                d.chosen = at;
                d.error = Some(why);
                return Some(d);
            }
            Some(Refusal::Width(at)) => {
                d.chosen = at;
                d.error = Some(WIDTH_WORDS.to_owned());
                return Some(d);
            }
            None => {}
        }
        let calls = changes(d.set, &d.lines);
        if calls.len() > MAX_BATCH_STEPS {
            d.error = Some("That is too many changes for one step of Undo. Make some of them and press OK, then the rest.".to_owned());
            return Some(d);
        }
        let sent = match calls.as_slice() {
            [] => Ok(Value::Null),
            [one] => self.execute("data.columns", one),
            many => {
                let steps: Vec<Value> = many.iter().map(|params| json!({"command": "data.columns", "params": params})).collect();
                self.execute("command.batch", &json!({"commands": steps, "label": STEP}))
            }
        };
        match sent {
            Ok(_) => None,
            Err(e) => {
                d.error = Some(refusal_words(&e));
                Some(d)
            }
        }
    }

    /// Draws Column Settings. → what was pressed in it.
    fn column_settings_card(&mut self, ctx: &Context, t: Tokens, d: &mut ColumnSettings) -> Option<Press> {
        let screen = ctx.content_rect();
        let width = (screen.width() - 60.0).clamp(340.0, 480.0);
        let list_w = width - BUTTONS_W - 16.0;
        // The list is this tall from the first frame, so that the card does not grow into its place over several of them.
        let list_h = (screen.height() - 290.0).clamp(80.0, 230.0);
        let mut pressed = Pressed::default();
        // Types and Units, over this dialog, has the keys while it is open.
        let covered = d.types.is_some();
        let list_open = egui::Popup::is_any_open(ctx);
        column_settings_enter_key(ctx, d, covered, list_open, &mut pressed);
        let mut seen = Seen::new();
        let modal = egui::Modal::new(Id::unique("column_settings_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            column_settings_title(ui, &t);
            column_settings_columns(ui, &t, d, &mut pressed, &mut seen, list_w, list_h);
            column_settings_width(ui, &t, d, &mut seen);
            column_settings_error(ui, &t, d, &mut seen);
            column_settings_buttons(ui, &mut pressed, &mut seen);
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        self.note_column_settings_seen(seen);
        apply_column_settings_rename(d, &pressed);
        column_settings_escape_key(ctx, covered, list_open, &mut pressed);
        pressed.press
    }

    /// Notes the rects the dialog drew, for the control channel.
    fn note_column_settings_seen(&mut self, seen: Seen) {
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
    }
}

/// The dialog's title.
fn column_settings_title(ui: &mut Ui, t: &Tokens) {
    ui.label(words(STEP).font(theme::font(size::TAB + 1.0)).color(t.text));
    ui.add_space(8.0);
}

/// The source columns list and the buttons that act on the chosen one.
fn column_settings_columns(ui: &mut Ui, t: &Tokens, d: &mut ColumnSettings, pressed: &mut Pressed, seen: &mut Seen, list_w: f32, list_h: f32) {
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.set_width(list_w);
            heading(ui, t, "Source columns");
            egui::ScrollArea::vertical()
                .id_salt("column_settings_list")
                .min_scrolled_height(list_h)
                .max_height(list_h)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_width(list_w - 8.0);
                    ui.spacing_mut().item_spacing.y = 2.0;
                    for at in 0..d.lines.len() {
                        d.line_row(ui, t, at, pressed, seen);
                    }
                });
        });
        ui.add_space(8.0);
        ui.vertical(|ui| {
            ui.add_space(20.0);
            let (at, count) = (d.chosen, d.lines.len());
            for (label, name, enabled, press) in [
                ("Move Up", "columns.up", at > 0, Press::Up),
                ("Move Down", "columns.down", at + 1 < count, Press::Down),
                ("Rename", "columns.rename", at < count, Press::Rename),
                ("Reset Name", "columns.reset", at < count, Press::Reset),
                ("Data Type...", "columns.type", at < count, Press::Type),
            ] {
                let button = ui.add_enabled(enabled, egui::Button::new(words(label)).min_size(vec2(BUTTONS_W, 24.0)));
                seen.push((name.to_owned(), button.rect, enabled));
                if button.clicked() {
                    pressed.press = Some(press);
                }
            }
        });
    });
}

/// The width box of the chosen column.
fn column_settings_width(ui: &mut Ui, t: &Tokens, d: &mut ColumnSettings, seen: &mut Seen) {
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.label(words("Width in pixels").color(t.text));
        let chosen = d.chosen;
        if let Some(line) = d.lines.get_mut(chosen) {
            let typed = TextEdit::singleline(&mut line.width)
                .id_salt(("column_width", chosen))
                .font(theme::font(size::LABEL))
                .text_color(t.text)
                .desired_width(64.0)
                .char_limit(8)
                .show(ui)
                .response;
            typed.widget_info(|| WidgetInfo::labeled(egui::Role::TextInput, true, "Width in pixels"));
            seen.push(("columns.width".to_owned(), typed.rect, true));
        }
    });
}

/// The refusal of OK, when there is one.
fn column_settings_error(ui: &mut Ui, t: &Tokens, d: &ColumnSettings, seen: &mut Seen) {
    if let Some(error) = &d.error {
        ui.add_space(4.0);
        let said = ui.add(egui::Label::new(words(error.as_str()).color(t.notice_text)).wrap());
        seen.push(("columns.error".to_owned(), said.rect, true));
    }
}

/// Help, OK and Cancel.
fn column_settings_buttons(ui: &mut Ui, pressed: &mut Pressed, seen: &mut Seen) {
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        crate::window::widgets::dialog_help(ui, "column_settings", None);
        for (label, name, press) in [("OK", "columns.ok", Press::Ok), ("Cancel", "columns.cancel", Press::Cancel)] {
            let button = ui.add(egui::Button::new(words(label)).min_size(vec2(84.0, 26.0)));
            seen.push((name.to_owned(), button.rect, true));
            if button.clicked() {
                pressed.press = Some(press);
            }
        }
    });
}

/// Enter is OK while the dialog has the keys.
fn column_settings_enter_key(ctx: &Context, d: &ColumnSettings, covered: bool, list_open: bool, pressed: &mut Pressed) {
    let idle = !covered && !list_open && d.renaming.is_none() && ctx.memory(|m| m.focused().is_none());
    if idle && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
        pressed.press = Some(Press::Ok);
    }
}

/// Escape is Cancel while the dialog has the keys.
fn column_settings_escape_key(ctx: &Context, covered: bool, list_open: bool, pressed: &mut Pressed) {
    if !covered && !list_open && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
        pressed.press = Some(Press::Cancel);
    }
}

/// Keeps or puts back the name of a rename that ended.
fn apply_column_settings_rename(d: &mut ColumnSettings, pressed: &Pressed) {
    if let Some(keep) = pressed.rename_ended {
        d.end_rename(keep);
    }
}

fn words(text: impl Into<String>) -> RichText {
    RichText::new(text).font(theme::font(size::LABEL))
}

/// The first reason to refuse the draft, if there is one.
fn refusal(lines: &[Line]) -> Option<Refusal> {
    for (at, line) in lines.iter().enumerate().filter(|(_, line)| line.renamed()) {
        if line.name.trim().is_empty() {
            return Some(Refusal::Name(at, "A column's name cannot be empty.".to_owned()));
        }
        let wanted = page_name_key(&line.name);
        if lines.iter().enumerate().any(|(i, other)| i != at && page_name_key(&other.name) == wanted) {
            let name = diacraft_engine::shown(&line.name, 40);
            return Some(Refusal::Name(at, format!("Another column is called \"{name}\". Each column needs a name of its own.")));
        }
    }
    lines.iter().position(|line| line.width_changed() && line.width_typed().is_none()).map(Refusal::Width)
}

/// The lines to move, in the order to move them in, so that the columns end in the order of the lines: moving the column of line `at` to place `at`, one after another.
fn moves(lines: &[Line]) -> Vec<usize> {
    let mut standing: Vec<usize> = (0..lines.len()).collect();
    standing.sort_by_key(|&at| lines.get(at).map_or(usize::MAX, |line| line.place));
    let mut moved = Vec::new();
    for at in 0..lines.len() {
        if standing.get(at) == Some(&at) {
            continue;
        }
        let Some(from) = standing.iter().position(|&line| line == at) else { continue };
        standing.remove(from);
        standing.insert(at.min(standing.len()), at);
        moved.push(at);
    }
    moved
}

/// Whether a new name is one another column still has, so that the names must change in an order of their own.
fn names_in_each_others_way(lines: &[Line]) -> bool {
    lines.iter().enumerate().filter(|(_, line)| line.renamed()).any(|(at, line)| {
        let wanted = page_name_key(&line.name);
        lines.iter().enumerate().any(|(i, other)| i != at && page_name_key(&other.was.display_name) == wanted)
    })
}

/// The renames of a draft with no two columns of one name, in an order in which each name is free when it is given. Names that go round in a ring (two columns swapping theirs)
/// have no such order, so one column of the ring first steps aside to a name no column has.
fn rename_order(lines: &[Line]) -> Vec<(usize, String)> {
    let mut held: Vec<String> = lines.iter().map(|line| page_name_key(&line.was.display_name)).collect();
    let mut waiting: Vec<(usize, &str)> =
        lines.iter().enumerate().filter(|(_, line)| line.renamed()).map(|(at, line)| (at, line.name.as_str())).collect();
    let mut order = Vec::new();
    let mut spare = 0_usize;
    // Each turn gives a name or finds a spare one, and the spare names a column or a draft holds are fewer than twice the lines.
    for _ in 0..lines.len().saturating_mul(4).saturating_add(8) {
        let Some(&(first, _)) = waiting.first() else { break };
        let free = waiting.iter().position(|&(at, name)| {
            let wanted = page_name_key(name);
            !held.iter().enumerate().any(|(i, has)| i != at && *has == wanted)
        });
        if let Some(next) = free {
            let (at, name) = waiting.remove(next);
            if let Some(has) = held.get_mut(at) {
                *has = page_name_key(name);
            }
            order.push((at, name.to_owned()));
            continue;
        }
        spare = spare.saturating_add(1);
        let aside = format!("Column {spare} (renaming)");
        let key = page_name_key(&aside);
        if held.contains(&key) || lines.iter().any(|line| page_name_key(&line.name) == key) {
            continue;
        }
        if let Some(has) = held.get_mut(first) {
            *has = key;
        }
        order.push((first, aside));
    }
    order
}

/// Puts the new name `name` of the column `identity` in `params`: Reset Name when it is the one the source gives.
fn put_name(params: &mut Map<String, Value>, identity: &str, name: &str) {
    if name == identity {
        params.insert("reset_name".to_owned(), json!(true));
    } else {
        params.insert("display_name".to_owned(), json!(name));
    }
}

/// `params` for the column `identity` of data set `set`.
fn for_column(mut params: Map<String, Value>, set: u32, identity: &str) -> Value {
    params.insert("set".to_owned(), json!(set));
    params.insert("column".to_owned(), json!(identity));
    Value::Object(params)
}

/// The parameters of `data.columns` for what the draft changes of data set `set`, in the order they are sent: one for each changed column, those that move first. Renames that
/// are in each other's way go before all of them, one call each.
fn changes(set: u32, lines: &[Line]) -> Vec<Value> {
    let moved = moves(lines);
    let tangled = names_in_each_others_way(lines);
    let mut calls = Vec::new();
    if tangled {
        for (at, name) in rename_order(lines) {
            let Some(line) = lines.get(at) else { continue };
            let mut params = Map::new();
            put_name(&mut params, &line.was.identity, &name);
            calls.push(for_column(params, set, &line.was.identity));
        }
    }
    let others = (0..lines.len()).filter(|at| !moved.contains(at));
    for at in moved.iter().copied().chain(others) {
        let Some(line) = lines.get(at) else { continue };
        let mut params = Map::new();
        if moved.contains(&at) {
            params.insert("order".to_owned(), json!(at));
        }
        if line.renamed() && !tangled {
            put_name(&mut params, &line.was.identity, &line.name);
        }
        if line.visible != line.was.visible {
            params.insert("visible".to_owned(), json!(line.visible));
        }
        if let Some(width) = line.width_typed().filter(|w| line.width_changed() && *w != line.was.width) {
            params.insert("width".to_owned(), json!(width));
        }
        if let Some(typing) = &line.typing {
            typing.write(&line.was, &line.shown, &mut params);
        }
        if !params.is_empty() {
            calls.push(for_column(params, set, &line.was.identity));
        }
    }
    calls
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/panes/external_data/column_settings/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/ui-egui/src/panes/external_data/column_settings/kani_proofs.rs"]
mod kani_proofs;
