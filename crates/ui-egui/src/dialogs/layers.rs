//! The Layer Properties, Assign to Layer and New Layer dialogs of Home > Editing > Layers.
//!
//! * **Layer Properties** lists the page's layers with their boxes and colour, and works on a draft: Apply and OK send one `command.batch`,
//!   one undo step, and Apply is greyed while the draft would send nothing (R34 (c)). Remove asks first about a layer that has shapes
//!   And a locked layer cannot be active.
//! * **Assign to Layer** shows a box for each layer, ticked, clear or mixed over the shapes selected, and OK sends one `command.batch`,
//!   "Assign to layer". On a page with no layer it opens with New Layer over it (R34 (a)).
//! * **New Layer** (R34 (b)) is New... of either: OK gives the name to the dialog under it, which makes the layer with its own OK.
//!
//! A name the engine refuses is said in the dialog, which stays open. `docs/commands/page.md`, "Layers", gives the rules.

mod assign_dialog;
mod assign_view;
mod properties_dialog;
mod properties_view;
mod row;

pub(crate) use assign_dialog::AssignDialog;
pub(crate) use properties_dialog::PropertiesDialog;

use assign_view::{Pressed, assign_actions, assign_footer, assign_keys, assign_layers};
use properties_view::{properties_actions, properties_colour_row, properties_name_box, properties_remove_question, properties_transparency};
use row::Row;

use diacraft_engine::draw::layers::{Layer, MAX_NAME_CHARS, check_new_name, lists_of, page_layers};
use egui::{Context, CornerRadius, Id, Key, Modifiers, RichText, Sense, Stroke, StrokeKind, Ui, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::{follow_keyboard, room_of_rows, rows_in_view};

/// The swatches the Layer color row offers: the document's colour table from 0 up, this many.
const SWATCHES: i64 = 16;

/// From a row of Layer Properties to the next, in points, and the widgets of one, which the rows that are not laid out still count for.
const ROW_PITCH: f32 = 24.0;
const IDS_OF_A_ROW: usize = 9;

/// The state of the dialogs.
#[derive(Default)]
pub(crate) struct LayersState {
    pub properties: Option<PropertiesDialog>,
    pub assign: Option<AssignDialog>,
}

/// The tri-state of a box of Assign to Layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tri {
    Off,
    On,
    Mixed,
}

#[derive(Clone, Debug, PartialEq)]
struct AssignRow {
    /// The layer's number, or `None` for one made in the dialog.
    ix: Option<u32>,
    name: String,
    locked: bool,
    start: Tri,
    now: Tri,
}

/// The New Layer dialog while it is open, over Layer Properties or the Layer dialog, which holds it and takes the name it gives.
#[derive(Default)]
struct NewLayer {
    name: String,
    /// The words the last name given was refused with.
    error: Option<String>,
    /// Assign to Layer opened it by itself, on a page with no layer.
    prompt: bool,
    /// It has waited a frame: it is drawn from the frame after the one that asked for it, so that the dialog under it is drawn first and the key that asked for it is not its own.
    waited: bool,
    /// Its name box has had the keyboard since it was last given it.
    focused: bool,
}

/// What a frame of the New Layer dialog ended it with.
enum NewLayerAnswer {
    Add(String),
    Cancel,
}

impl DiacraftApp {
    /// Whether the Layer Properties dialog is open.
    pub fn layer_properties_open(&self) -> bool {
        self.ui.layers.properties.is_some()
    }

    /// Whether the Assign to Layer dialog is open.
    pub fn assign_layer_open(&self) -> bool {
        self.ui.layers.assign.is_some()
    }

    /// The names of the rows the Layer Properties dialog shows now, in order (for tests and agents).
    pub fn layer_properties_names(&self) -> Vec<String> {
        self.ui.layers.properties.as_ref().map(|d| d.rows.iter().map(|r| r.name.clone()).collect()).unwrap_or_default()
    }

    /// What the Assign to Layer dialog shows now: each layer's name and box (for tests and agents).
    pub fn assign_layer_boxes(&self) -> Vec<(String, Tri)> {
        self.ui.layers.assign.as_ref().map(|d| d.rows.iter().map(|r| (r.name.clone(), r.now)).collect()).unwrap_or_default()
    }

    /// Whether the New Layer dialog is open.
    pub(crate) fn new_layer_open(&self) -> bool {
        self.new_layer().is_some()
    }

    /// The New Layer dialog on view: the Layer dialog is drawn over Layer Properties, so its own comes first.
    fn new_layer(&self) -> Option<&NewLayer> {
        let layers = &self.ui.layers;
        layers.assign.as_ref().and_then(|d| d.new_layer.as_ref()).or_else(|| layers.properties.as_ref().and_then(|d| d.new_layer.as_ref()))
    }

    /// Opens Layer Properties on the page on view.
    pub(crate) fn open_layer_properties(&mut self) -> diacraft_engine::Result<()> {
        if self.ui.layers.properties.is_some() {
            return Ok(());
        }
        let Some(page) = self.current_page() else {
            return Err(diacraft_engine::EngineError::Failed { cmd: "window.layerProperties".to_owned(), msg: "no document open".to_owned() });
        };
        let layers = self.layers_of(page)?;
        self.ui.layers.properties = Some(PropertiesDialog::new(page, &layers));
        Ok(())
    }

    fn layers_of(&self, page: u32) -> diacraft_engine::Result<Vec<Layer>> {
        let doc = self
            .session()
            .document()
            .ok_or_else(|| diacraft_engine::EngineError::Failed { cmd: "layer.list".to_owned(), msg: "no document open".to_owned() })?;
        page_layers(doc, page).map_err(|p| p.into_engine("layer.list"))
    }

    /// Opens Assign to Layer for the shapes selected.
    pub(crate) fn open_assign_layer(&mut self) -> diacraft_engine::Result<()> {
        if self.ui.layers.assign.is_some() {
            return Ok(());
        }
        let Some(page) = self.current_page() else {
            return Err(diacraft_engine::EngineError::Failed { cmd: "window.assignLayer".to_owned(), msg: "no document open".to_owned() });
        };
        let ids: Vec<u32> = self.ui.edit.selection().to_vec();
        let layers = self.layers_of(page)?;
        let doc = self
            .session()
            .document()
            .ok_or_else(|| diacraft_engine::EngineError::Failed { cmd: "window.assignLayer".to_owned(), msg: "no document open".to_owned() })?;
        let lists = lists_of(doc, page, &ids).map_err(|p| p.into_engine("window.assignLayer"))?;
        // A page with no layer asks for the first one's name at once.
        let new_layer = layers.is_empty().then(|| NewLayer { prompt: true, ..NewLayer::default() });
        let rows = layers
            .iter()
            .map(|l| {
                let on = lists.iter().filter(|list| list.contains(&l.ix)).count();
                let start = if on == 0 {
                    Tri::Off
                } else if on == lists.len() {
                    Tri::On
                } else {
                    Tri::Mixed
                };
                AssignRow { ix: Some(l.ix), name: l.name.clone(), locked: l.lock, start, now: start }
            })
            .collect();
        self.ui.layers.assign = Some(AssignDialog { page, ids, rows, new_layer, preserve: false, error: None });
        Ok(())
    }

    pub(crate) fn close_layer_properties(&mut self) {
        self.ui.layers.properties = None;
    }

    pub(crate) fn close_assign_layer(&mut self) {
        self.ui.layers.assign = None;
    }

    /// Sends what the Layer Properties dialog changed. `close` ends the dialog after (OK), else it starts again from the page as it is (Apply). A refusal is said in the dialog.
    fn apply_layer_properties(&mut self, close: bool) {
        let Some(dialog) = self.ui.layers.properties.as_ref() else { return };
        let (page, commands) = (dialog.page, dialog.commands());
        // A batch even for one command, so that the step of Undo is named as the dialog is.
        let result = if commands.is_empty() {
            Ok(())
        } else {
            let steps: Vec<Value> = commands.iter().map(|(id, params)| json!({"command": id, "params": params})).collect();
            self.execute("command.batch", &json!({"commands": steps, "label": "Layer Properties"})).map(|_| ())
        };
        match result {
            Ok(()) if close => self.close_layer_properties(),
            Ok(()) => {
                if let Ok(layers) = self.layers_of(page) {
                    self.ui.layers.properties = Some(PropertiesDialog::new(page, &layers));
                }
            }
            Err(e) => {
                if let Some(d) = self.ui.layers.properties.as_mut() {
                    d.error = Some(e.to_string());
                }
            }
        }
    }

    fn apply_assign_layer(&mut self) {
        let Some(dialog) = self.ui.layers.assign.as_ref() else { return };
        let commands = dialog.commands();
        let result = match commands.as_slice() {
            [] => Ok(()),
            [(id, params)] => self.execute(id, params).map(|_| ()),
            many => {
                let steps: Vec<Value> = many.iter().map(|(id, params)| json!({"command": id, "params": params})).collect();
                self.execute("command.batch", &json!({"commands": steps, "label": "Assign to layer"})).map(|_| ())
            }
        };
        match result {
            Ok(()) => self.close_assign_layer(),
            Err(e) => {
                if let Some(d) = self.ui.layers.assign.as_mut() {
                    d.error = Some(e.to_string());
                }
            }
        }
    }

    /// The first [`SWATCHES`] colours of the document's table.
    fn swatch_table(&self) -> Vec<(u8, u8, u8)> {
        let Some(doc) = self.session().document() else { return Vec::new() };
        (0..SWATCHES).filter_map(|i| doc.color(i)).map(|c| (c.r, c.g, c.b)).collect()
    }

    /// The dialogs of the Layers menu over the window.
    pub(crate) fn layers_dialogs(&mut self, ctx: &Context, t: Tokens) {
        if self.ui.layers.properties.is_some() {
            self.properties_dialog(ctx, t);
        }
        if self.ui.layers.assign.is_some() {
            self.assign_dialog(ctx, t);
        }
        // New Layer is drawn last, over the dialog that holds it.
        self.new_layer_dialog(ctx, t);
    }

    /// The New Layer dialog, if one of the two dialogs holds one, and what the person does with it.
    fn new_layer_dialog(&mut self, ctx: &Context, t: Tokens) {
        let over_assign = self.ui.layers.assign.as_ref().is_some_and(|d| d.new_layer.is_some());
        let taken: Vec<String> =
            if over_assign { self.assign_layer_boxes().into_iter().map(|(name, _)| name).collect() } else { self.layer_properties_names() };
        let held = if over_assign {
            self.ui.layers.assign.as_mut().and_then(|d| d.new_layer.take())
        } else {
            self.ui.layers.properties.as_mut().and_then(|d| d.new_layer.take())
        };
        let Some(mut new) = held else { return };
        match self.show_new_layer(ctx, t, &mut new, &taken) {
            Some(NewLayerAnswer::Add(name)) => {
                if over_assign {
                    if let Some(d) = self.ui.layers.assign.as_mut() {
                        d.add(name, new.prompt);
                    }
                } else if let Some(d) = self.ui.layers.properties.as_mut() {
                    d.add(&name);
                }
                ctx.request_repaint();
            }
            // The dialog under it stays as it was: the prompt of a page with no layer leaves the Layer dialog open with its empty list (provisional, R34 (a)).
            Some(NewLayerAnswer::Cancel) => ctx.request_repaint(),
            None => {
                let slot = if over_assign {
                    self.ui.layers.assign.as_mut().map(|d| &mut d.new_layer)
                } else {
                    self.ui.layers.properties.as_mut().map(|d| &mut d.new_layer)
                };
                if let Some(slot) = slot {
                    *slot = Some(new);
                }
            }
        }
    }

    /// A frame of the New Layer dialog. `taken` is the names the new layer must not repeat. → how the person ended it, if they did.
    fn show_new_layer(&mut self, ctx: &Context, t: Tokens, new: &mut NewLayer, taken: &[String]) -> Option<NewLayerAnswer> {
        if !new.waited {
            new.waited = true;
            ctx.request_repaint();
            return None;
        }
        let width = (ctx.content_rect().width() - 80.0).clamp(240.0, 320.0);
        let (mut ok, mut cancel) = (false, false);
        let typing = ctx.text_edit_focused();
        let mut seen: Vec<(String, egui::Rect, bool)> = Vec::new();
        let modal = egui::Modal::new(Id::unique("new_layer_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            ui.label(RichText::new("New Layer").font(theme::font(size::TAB + 1.0)).color(t.text));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Layer name").font(theme::font(size::LABEL)).color(t.text_dim));
                let edit = ui.add(
                    egui::TextEdit::singleline(&mut new.name)
                        .desired_width(ui.available_width())
                        .char_limit(MAX_NAME_CHARS)
                        .font(theme::font(size::LABEL)),
                );
                let edit = edit.accessible_name("Layer name");
                seen.push(("new_layer.name".to_owned(), edit.rect, true));
                if edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                    ok = true;
                } else if !new.focused {
                    if edit.has_focus() {
                        new.focused = true;
                    } else {
                        edit.request_focus();
                        ui.ctx().request_repaint();
                    }
                }
            });
            if let Some(error) = &new.error {
                ui.add_space(4.0);
                let said = ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
                seen.push(("new_layer.error".to_owned(), said.rect, true));
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                crate::window::widgets::dialog_help(ui, "new_layer", None);
                for (label, key) in [("OK", "new_layer.ok"), ("Cancel", "new_layer.cancel")] {
                    let b = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
                    seen.push((key.to_owned(), b.rect, true));
                    if b.clicked() {
                        if key == "new_layer.ok" { ok = true } else { cancel = true }
                    }
                }
            });
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if !egui::Popup::is_any_open(ctx) && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            cancel = true;
        }
        if !typing && crate::window::widgets::take_default_enter(ctx) {
            ok = true;
        }
        if cancel {
            return Some(NewLayerAnswer::Cancel);
        }
        if !ok {
            return None;
        }
        match check_new_name(&new.name, taken.iter().map(String::as_str)) {
            Ok(name) => Some(NewLayerAnswer::Add(name)),
            Err(refused) => {
                new.error = Some(refused.message);
                // The name box takes the keyboard again, for the name to be changed.
                new.focused = false;
                ctx.request_repaint();
                None
            }
        }
    }

    fn properties_dialog(&mut self, ctx: &Context, t: Tokens) {
        let screen = ctx.content_rect();
        let width = (screen.width() - 60.0).clamp(320.0, 680.0);
        let list_h = (screen.height() - 330.0).clamp(90.0, 230.0);
        let table = self.swatch_table();
        let Some(mut d) = self.ui.layers.properties.take() else { return };
        let (mut ok, mut apply, mut cancel) = (false, false, false);
        let typing = ctx.text_edit_focused();
        // Escape takes the keyboard from the box before the box is drawn, so what Escape ends is what was there before.
        let renaming = d.renaming.is_some();
        let mut seen: Vec<(String, egui::Rect, bool)> = Vec::new();
        let modal = egui::Modal::new(Id::unique("layer_properties_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            ui.label(RichText::new("Layer Properties").font(theme::font(size::TAB + 1.0)).color(t.text));
            ui.add_space(6.0);
            let scroll = egui::ScrollArea::vertical()
                .id_salt("layer_properties_list")
                .min_scrolled_height(list_h)
                .max_height(list_h)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    properties_list(ui, &t, &mut d, &table, &mut seen);
                });
            seen.push(("layers.list".to_owned(), scroll.inner_rect, true));
            ui.add_space(6.0);
            properties_controls(ui, &t, &mut d, &table, &mut seen);
            if let Some(error) = &d.error {
                ui.add_space(4.0);
                let said = ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
                seen.push(("layers.error".to_owned(), said.rect, true));
            }
            ui.add_space(6.0);
            // Apply waits for the draft to have something to send.
            let changed = !d.commands().is_empty();
            ui.horizontal(|ui| {
                crate::window::widgets::dialog_help(ui, "layer_properties", None);
                for (label, key) in [("OK", "layers.ok"), ("Apply", "layers.apply"), ("Cancel", "layers.cancel")] {
                    let enabled = key != "layers.apply" || changed;
                    let b =
                        ui.add_enabled(enabled, egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
                    seen.push((key.to_owned(), b.rect, enabled));
                    if b.clicked() {
                        match key {
                            "layers.ok" => ok = true,
                            "layers.apply" => apply = true,
                            _ => cancel = true,
                        }
                    }
                }
            });
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        // With New Layer over it the keys are New Layer's.
        let own_keys = d.new_layer.is_none() && !egui::Popup::is_any_open(ctx);
        if own_keys && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            // Escape ends the question or the typing before it ends the dialog.
            if d.confirm.is_some() {
                d.confirm = None;
            } else if renaming {
                d.renaming = None;
            } else {
                cancel = true;
            }
        }
        if own_keys && !typing && d.confirm.is_none() && crate::window::widgets::take_default_enter(ctx) {
            ok = true;
        }
        self.ui.layers.properties = Some(d);
        if cancel {
            self.close_layer_properties();
        } else if ok {
            self.apply_layer_properties(true);
        } else if apply {
            self.apply_layer_properties(false);
        }
    }

    fn assign_dialog(&mut self, ctx: &Context, t: Tokens) {
        let screen = ctx.content_rect();
        let width = (screen.width() - 60.0).clamp(280.0, 400.0);
        let list_h = (screen.height() - 300.0).clamp(90.0, 240.0);
        let Some(mut d) = self.ui.layers.assign.take() else { return };
        let mut press = Pressed::default();
        let typing = ctx.text_edit_focused();
        let mut seen: Vec<(String, egui::Rect, bool)> = Vec::new();
        let modal = egui::Modal::new(Id::unique("assign_layer_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            ui.label(RichText::new("Layer").font(theme::font(size::TAB + 1.0)).color(t.text));
            ui.add_space(6.0);
            assign_layers(ui, &t, &mut d, list_h, &mut seen);
            assign_actions(ui, &mut d, &mut seen);
            assign_footer(ui, &t, &mut d, &mut press, &mut seen);
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        self.note_assign_seen(seen);
        assign_keys(ctx, typing, &d, &mut press);
        self.finish_assign(d, press);
    }
}

fn tri_of(t: Tri) -> Option<bool> {
    match t {
        Tri::On => Some(true),
        Tri::Off => Some(false),
        Tri::Mixed => None,
    }
}

/// A check box drawn as the other dialogs' are: filled with a tick when on, a dash when mixed (`None`).
fn paint_tick(painter: &egui::Painter, t: &Tokens, b: egui::Rect, on: Option<bool>, enabled: bool) {
    let filled = on != Some(false);
    let fill = if filled && enabled { t.accent } else { t.input_fill };
    painter.rect(b, CornerRadius::same(2), fill, Stroke::new(1.0, t.input_border), StrokeKind::Inside);
    let mark = if enabled { t.accent_text } else { t.text_dim };
    match on {
        Some(true) => {
            let (a, m, z) = (b.left_top() + vec2(3.0, 7.0), b.left_top() + vec2(6.0, 10.0), b.left_top() + vec2(11.0, 4.0));
            painter.line_segment([a, m], Stroke::new(1.6, mark));
            painter.line_segment([m, z], Stroke::new(1.6, mark));
        }
        None => {
            painter.line_segment([b.left_center() + vec2(3.0, 0.0), b.right_center() - vec2(3.0, 0.0)], Stroke::new(1.6, mark));
        }
        Some(false) => {}
    }
}

/// A box of a row: a press turns it, unless it is greyed out. → whether it was pressed.
fn tick(ui: &mut Ui, t: &Tokens, on: bool, enabled: bool, label: &str, name: String, seen: &mut Vec<(String, egui::Rect, bool)>) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::click());
    follow_keyboard(&resp);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, enabled, on, label));
    let painter = ui.painter_at(rect);
    if resp.hovered() && enabled {
        painter.rect_filled(rect, CornerRadius::same(3), t.hover);
    }
    paint_tick(&painter, t, egui::Rect::from_center_size(rect.center(), vec2(14.0, 14.0)), Some(on), enabled);
    seen.push((name, rect, enabled));
    enabled && resp.clicked()
}

fn swatch(colour: (u8, u8, u8)) -> egui::Color32 {
    theme::document_colour(colour.0, colour.1, colour.2)
}

/// The columns of the list: the row is the name (a press selects it), the number of shapes, and the seven boxes.
fn properties_list(ui: &mut Ui, t: &Tokens, d: &mut PropertiesDialog, table: &[(u8, u8, u8)], seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.spacing_mut().item_spacing = vec2(4.0, 2.0);
    let rows = rows_in_view(ui, ROW_PITCH, d.rows.len());
    // A name box scrolled out of view is not there to hold the keyboard: it asks for it again when it is back.
    if d.renaming.is_some_and(|at| !rows.contains(&at)) {
        d.rename_focused = false;
    }
    // The header stands right above the first row laid out, so that each row is where it would be with all of them laid out.
    room_of_rows(ui, ROW_PITCH, rows.start);
    egui::Grid::new("layer_properties_grid").num_columns(9).min_col_width(26.0).spacing(vec2(6.0, 2.0)).show(ui, |ui| {
        for head in ["Name", "#", "Visible", "Print", "Active", "Lock", "Snap", "Glue", "Color"] {
            ui.label(RichText::new(head).font(theme::font(size::LABEL)).color(t.text_dim));
        }
        ui.end_row();
        ui.skip_ahead_auto_ids(rows.start * IDS_OF_A_ROW);
        for at in rows.clone() {
            let Some(mut row) = d.rows.get(at).cloned() else { continue };
            let selected = d.selected == Some(at);
            if d.renaming == Some(at) {
                properties_name_box(ui, d, at, &mut row.name, seen);
            } else {
                let r = ui.add_sized(
                    [140.0, 22.0],
                    egui::Button::selectable(selected, RichText::new(&row.name).font(theme::font(size::LABEL)).color(t.text)),
                );
                seen.push((format!("layers.row.{at}.name"), r.rect, true));
                follow_keyboard(&r);
                if r.clicked() {
                    d.selected = Some(at);
                }
                if r.double_clicked() {
                    d.selected = Some(at);
                    d.rename(Some(at));
                }
            }
            ui.label(RichText::new(row.shapes().to_string()).font(theme::font(size::LABEL)).color(t.text_dim));
            let mut flags = [row.visible, row.print, row.active, row.lock, row.snap, row.glue];
            for (k, key) in ["visible", "print", "active", "lock", "snap", "glue"].into_iter().enumerate() {
                let enabled = !(key == "active" && row.lock);
                let on = flags.get(k).copied().unwrap_or(false);
                if tick(ui, t, on, enabled, &format!("{} {key}", row.name), format!("layers.row.{at}.{key}"), seen)
                    && let Some(flag) = flags.get_mut(k)
                {
                    *flag = !*flag;
                    d.selected = Some(at);
                }
            }
            // A locked layer cannot be active: locking clears Active.
            let [visible, print, active, lock, snap, glue] = flags;
            row.visible = visible;
            row.print = print;
            row.snap = snap;
            row.glue = glue;
            if lock && !row.lock {
                row.active = false;
            } else {
                row.active = active;
            }
            row.lock = lock;
            let coloured = row.colour.is_some();
            if tick(ui, t, coloured, true, &format!("{} color", row.name), format!("layers.row.{at}.color"), seen) {
                row.colour = if coloured { None } else { d.colour_for_box(table) };
                d.selected = Some(at);
            }
            // The row as the dialog now has it; a rename in the box is kept as it is typed.
            if let Some(slot) = d.rows.get_mut(at) {
                *slot = row;
            }
            ui.end_row();
        }
    });
    room_of_rows(ui, ROW_PITCH, d.rows.len().saturating_sub(rows.end));
}

/// New..., Remove, Rename..., the question Remove asks, the Layer color row, Transparency and the unreferenced box.
fn properties_controls(ui: &mut Ui, t: &Tokens, d: &mut PropertiesDialog, table: &[(u8, u8, u8)], seen: &mut Vec<(String, egui::Rect, bool)>) {
    properties_actions(ui, d, seen);
    properties_remove_question(ui, t, d, seen);
    properties_colour_row(ui, t, d, table, seen);
    properties_transparency(ui, t, d, seen);
}

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../unit-tests/crates/ui-egui/src/dialogs/layers/seams.rs"]
mod seams;
