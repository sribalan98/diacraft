//! The Behavior dialog: Developer › Shape Design › Behavior.
//!
//! Two tabs. The Behavior tab has the boxes: Interaction style (greyed: DiaCraft does not turn a line into a box), Selection highlighting, Resize
//! behavior, Connector splitting, Miscellaneous and Group behavior. The Double-Click tab is greyed, with a tip. Every box is a cell of the shape's
//! own, read by `shape.behavior` (what each shape holds, and the boxes that fit it) and written by `shape.set_behavior`. It opens on the selection: a
//! box is ticked when every shape it fits has the value, clear when none has and mixed when they differ, and a choice shows no mark when the shapes
//! differ; a box that fits none of the shapes is greyed, with a tip that says what it is for. OK writes each box the person changed to the shapes it
//! fits that do not hold the value already: one `shape.set_behavior`, or one `command.batch` of them when the boxes fit different shapes, in one undo
//! step, "Shape behavior", and none when nothing changed. Cancel and Escape write nothing.

use std::collections::BTreeMap;

use diacraft_engine::{EngineError, Result};
use egui::{Context, CornerRadius, Id, Key, Modifiers, RichText, Sense, Stroke, StrokeKind, Ui, vec2};
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::commands::bad;
use crate::features::format::Pressed;
use crate::window::theme::{self, Tokens, size};

/// The height of a box's row, in points.
const ROW_H: f32 = 24.0;

/// What the Double-Click tab's tip says.
const DOUBLE_CLICK_TIP: &str = "The Double-Click tab is not available yet.";

const SELECTION_HIGHLIGHTING: [Tick; 3] =
    [("show_handles", "Show shape handles"), ("show_control_handles", "Show control handles"), ("show_box", "Show alignment box")];

const RESIZE_BEHAVIOR: [Pick; 3] = [("group", "Use group's setting"), ("reposition", "Reposition only"), ("scale", "Scale with group")];
const CONNECTOR_SPLITTING: [Tick; 2] = [("can_be_split", "Connector can be split by shapes"), ("splits", "Shape can split connectors")];
const MISCELLANEOUS: [Tick; 2] = [("non_printing", "Non-printing shape"), ("joins_groups", "Add shape to groups on drop")];
const SELECTION: [Pick; 3] = [("group_only", "Group only"), ("group_first", "Group first"), ("members_first", "Members first")];
const GROUP_DATA: [Pick; 3] = [("hide", "Hide"), ("behind", "Behind member shapes"), ("front", "In front of member shapes")];

const GROUP_TICKS: [Tick; 3] =
    [("edit_group_text", "Edit text of group"), ("snap_to_members", "Snap to member shapes"), ("takes_drops", "Accept dropped shapes")];

/// Every key the dialog writes, in the order the tab lists them.
const KEYS: [&str; 13] = [
    "show_handles",
    "show_control_handles",
    "show_box",
    "in_group",
    "can_be_split",
    "splits",
    "non_printing",
    "joins_groups",
    "select",
    "own_content",
    "edit_group_text",
    "snap_to_members",
    "takes_drops",
];

/// The Behavior dialog while it is open.
#[derive(Clone, Debug)]
pub(crate) struct BehaviorDialog {
    /// The shapes it was opened on, and their page.
    ids: Vec<u32>,
    page: u32,
    /// What `shape.behavior` said of each: its `id`, each box's value and the `fits` list.
    shapes: Vec<Value>,
    /// What the person made of each box: a key is absent when it is left as it showed.
    draft: BTreeMap<&'static str, Value>,
    /// What the engine said when OK failed.
    error: Option<String>,
}

/// What a press in the dialog chose, taken after the card is drawn.
#[derive(Default)]
struct Press {
    ok: bool,
    cancel: bool,
}

/// A box that ticks: its key and its caption.
type Tick = (&'static str, &'static str);

/// A choice of a list: its word and its caption.
type Pick = (&'static str, &'static str);

impl BehaviorDialog {
    fn fitting<'a>(&'a self, key: &'a str) -> impl Iterator<Item = &'a Value> + 'a {
        self.shapes
            .iter()
            .filter(move |shape| shape.get("fits").and_then(Value::as_array).is_some_and(|fits| fits.iter().any(|f| f.as_str() == Some(key))))
    }

    /// Whether the box fits some shape selected.
    fn live(&self, key: &str) -> bool {
        self.fitting(key).next().is_some()
    }

    /// What a tick box shows: the person's choice, else what the shapes it fits agree on, else mixed.
    fn tick(&self, key: &str) -> Pressed {
        if let Some(on) = self.draft.get(key).and_then(Value::as_bool) {
            return if on { Pressed::On } else { Pressed::Off };
        }
        let (mut on, mut off) = (0usize, 0usize);
        for shape in self.fitting(key) {
            if shape.get(key).and_then(Value::as_bool).unwrap_or(false) {
                on += 1;
            } else {
                off += 1;
            }
        }
        match (on, off) {
            (0, _) => Pressed::Off,
            (_, 0) => Pressed::On,
            _ => Pressed::Part,
        }
    }

    /// What a list shows: the person's choice, else the word the shapes it fits agree on, else none.
    fn chosen(&self, key: &str) -> Option<String> {
        if let Some(word) = self.draft.get(key).and_then(Value::as_str) {
            return Some(word.to_owned());
        }
        let mut words = self.fitting(key).filter_map(|shape| shape.get(key).and_then(Value::as_str));
        let first = words.next()?;
        words.all(|word| word == first).then(|| first.to_owned())
    }

    /// The calls OK makes, each the boxes that changed for the shapes they fit that do not hold the value: grouped by those shapes, the boxes in the tab's order.
    fn changes(&self) -> Vec<(Vec<u32>, Map<String, Value>)> {
        let mut by_shapes: BTreeMap<Vec<u32>, Map<String, Value>> = BTreeMap::new();
        for key in KEYS {
            let Some(want) = self.draft.get(key) else { continue };
            let ids: Vec<u32> = self
                .fitting(key)
                .filter(|shape| shape.get(key) != Some(want))
                .filter_map(|shape| shape.get("id").and_then(Value::as_u64).and_then(|id| u32::try_from(id).ok()))
                .collect();
            if !ids.is_empty() {
                by_shapes.entry(ids).or_default().insert(key.to_owned(), want.clone());
            }
        }
        by_shapes.into_iter().collect()
    }

    /// What the Interaction style shows: `Some(true)` when every shape selected is a line (a connector, which is the one the box `can_be_split` fits), `Some(false)` when none is, and `None` when they differ.
    fn is_line(&self) -> Option<bool> {
        let lines = self
            .shapes
            .iter()
            .filter(|shape| shape.get("fits").and_then(Value::as_array).is_some_and(|f| f.iter().any(|k| k.as_str() == Some("can_be_split"))))
            .count();
        match lines {
            0 => Some(false),
            n if n == self.shapes.len() => Some(true),
            _ => None,
        }
    }
}

impl BehaviorDialog {
    /// The place the person's choice of a box is kept: a key only the tab's own keys name.
    fn draft_slot(&mut self, key: &str) -> Option<&mut Value> {
        let key: &'static str = KEYS.iter().copied().find(|k| *k == key)?;
        Some(self.draft.entry(key).or_insert(Value::Null))
    }
}

impl DiacraftApp {
    /// The dialog for the window state and tests: `null` when it is closed, else the shapes, what each box shows (`true`, `false` or `"mixed"`), what each list shows (its word,
    /// or `null` when the shapes differ) and which boxes are live.
    pub(crate) fn behavior_state(&self) -> Value {
        let Some(d) = &self.ui.behavior else { return Value::Null };
        let mut boxes = Map::new();
        let mut choices = Map::new();
        let mut live = Map::new();
        for key in KEYS {
            live.insert(key.to_owned(), json!(d.live(key)));
            if matches!(key, "in_group" | "select" | "own_content") {
                choices.insert(key.to_owned(), d.chosen(key).map_or(Value::Null, Value::String));
            } else {
                let shown = match d.tick(key) {
                    Pressed::On => json!(true),
                    Pressed::Off => json!(false),
                    Pressed::Part => json!("mixed"),
                };
                boxes.insert(key.to_owned(), shown);
            }
        }
        json!({"ids": d.ids, "page": d.page, "tab": "behavior", "boxes": boxes, "choices": choices, "live": live, "error": d.error})
    }

    /// Opens the dialog on the shapes selected, each box showing what their cells say (`shape.behavior`). An open dialog stays as it is.
    pub(crate) fn open_behavior(&mut self) -> Result<()> {
        const ID: &str = "window.behavior";
        if self.ui.behavior.is_some() {
            return Ok(());
        }
        let page = self.current_page().ok_or_else(|| bad(ID, "no document open"))?;
        let ids: Vec<u32> = self.ui.edit.selection().to_vec();
        if ids.is_empty() {
            return Err(EngineError::Disabled { cmd: ID.to_owned(), reason: "nothing is selected".to_owned() });
        }
        let answer = self.execute("shape.behavior", &json!({"ids": ids, "page": page}))?;
        let shapes = answer.get("shapes").and_then(Value::as_array).cloned().unwrap_or_default();
        self.ui.behavior = Some(BehaviorDialog { ids, page, shapes, draft: BTreeMap::new(), error: None });
        Ok(())
    }

    pub(crate) fn close_behavior(&mut self) {
        self.ui.behavior = None;
    }

    /// OK: the boxes that changed, in one `shape.set_behavior` or one batch of them, and the dialog closes; nothing changed, nothing is sent. A failure stays in the dialog.
    fn apply_behavior(&mut self) {
        let Some(dialog) = &self.ui.behavior else { return };
        let calls = dialog.changes();
        let page = dialog.page;
        let params: Vec<Value> = calls
            .into_iter()
            .map(|(ids, mut keys)| {
                keys.insert("ids".to_owned(), json!(ids));
                keys.insert("page".to_owned(), json!(page));
                Value::Object(keys)
            })
            .collect();
        let result = match params.as_slice() {
            [] => {
                self.close_behavior();
                return;
            }
            [one] => self.execute("shape.set_behavior", one),
            many => {
                let commands: Vec<Value> = many.iter().map(|p| json!({"command": "shape.set_behavior", "params": p})).collect();
                self.execute("command.batch", &json!({"commands": commands, "label": "Shape behavior"}))
            }
        };
        match result {
            Ok(_) => self.close_behavior(),
            Err(e) => {
                if let Some(d) = self.ui.behavior.as_mut() {
                    d.error = Some(e.to_string());
                }
            }
        }
    }

    pub(crate) fn behavior_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut dialog) = self.ui.behavior.take() else { return };
        let screen = ctx.content_rect();
        let width = (screen.width() - 60.0).clamp(280.0, 460.0);
        let content_h = (screen.height() - 160.0).clamp(140.0, 760.0);
        let mut pressed = Press::default();
        // Enter is OK while no control has the keyboard; one that has it (reached by Tab) takes Enter as a press of its own.
        if crate::window::widgets::take_default_enter(ctx) {
            pressed.ok = true;
        }
        let mut seen: Vec<(String, egui::Rect, bool)> = Vec::new();
        let modal = egui::Modal::new(Id::unique("behavior_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            ui.label(RichText::new("Behavior").font(theme::font(size::TAB + 1.0)).color(t.text));
            ui.add_space(6.0);
            tabs(ui, &t, &mut seen);
            ui.add_space(6.0);
            ui.style_mut().spacing.scroll = egui::style::ScrollStyle::solid();
            // The list is longer than the card holds, so the card is as high as it may be from the first frame, and does not grow by the frame as it is measured.
            egui::ScrollArea::vertical()
                .id_salt("behavior_content")
                .min_scrolled_height(content_h)
                .max_height(content_h)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let inner = ui.available_width();
                    ui.set_width(inner);
                    behavior_tab(ui, &t, &mut dialog, &mut seen);
                });
            if let Some(error) = &dialog.error {
                ui.add_space(4.0);
                ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                crate::window::widgets::dialog_help(ui, "behavior", None);
                for (label, key, ok) in [("OK", "behavior.ok", true), ("Cancel", "behavior.cancel", false)] {
                    let b = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
                    seen.push((key.to_owned(), b.rect, true));
                    if b.clicked() {
                        if ok { pressed.ok = true } else { pressed.cancel = true }
                    }
                }
            });
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if !egui::Popup::is_any_open(ctx) && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            pressed.cancel = true;
        }
        self.ui.behavior = Some(dialog);
        if pressed.cancel {
            self.close_behavior();
        } else if pressed.ok {
            self.apply_behavior();
        }
    }
}

/// What a box that fits none of the shapes selected says: the boxes' own words, by key.
fn is_for(key: &str) -> &'static str {
    match key {
        "in_group" | "splits" => "a two-dimensional shape",
        "can_be_split" => "a connector or a line",
        "select" | "own_content" | "edit_group_text" | "snap_to_members" | "takes_drops" => "a group",
        _ => "a shape that is no guide",
    }
}

/// The tab strip: Behavior, shown, and Double-Click, greyed with its tip.
fn tabs(ui: &mut Ui, t: &Tokens, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.horizontal(|ui| {
        let behavior =
            ui.add(egui::Label::new(RichText::new("Behavior").font(theme::font(size::LABEL)).color(t.accent).underline()).sense(Sense::click()));
        behavior.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, true, "Behavior"));
        seen.push(("behavior.tab.behavior".to_owned(), behavior.rect, true));
        ui.add_space(12.0);
        let double = ui.add_enabled(
            false,
            egui::Label::new(RichText::new("Double-Click").font(theme::font(size::LABEL)).color(t.text_dim)).sense(Sense::hover()),
        );
        double.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, false, false, "Double-Click"));
        let double = double.on_disabled_hover_text(DOUBLE_CLICK_TIP);
        seen.push(("behavior.tab.double_click".to_owned(), double.rect, false));
    });
}

/// A heading of a group of boxes.
fn heading(ui: &mut Ui, t: &Tokens, text: &str) {
    ui.add_space(6.0);
    ui.label(RichText::new(text).font(theme::font(size::LABEL)).color(t.text_dim));
    ui.add_space(2.0);
}

fn behavior_tab(ui: &mut Ui, t: &Tokens, dialog: &mut BehaviorDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.spacing_mut().item_spacing.y = 2.0;
    heading(ui, t, "Interaction style");
    let line = dialog.is_line();
    for (key, label, on) in
        [("behavior.line", "Line (1-dimensional)", line == Some(true)), ("behavior.shape", "Box (2-dimensional)", line == Some(false))]
    {
        radio_row(ui, t, label, on, Some("DiaCraft does not turn a line into a box or a box into a line."), key.to_owned(), seen);
    }
    heading(ui, t, "Selection highlighting");
    ticks(ui, t, dialog, &SELECTION_HIGHLIGHTING, seen);
    heading(ui, t, "Resize behavior");
    choices(ui, t, dialog, "in_group", &RESIZE_BEHAVIOR, seen);
    heading(ui, t, "Connector splitting");
    ticks(ui, t, dialog, &CONNECTOR_SPLITTING, seen);
    heading(ui, t, "Miscellaneous");
    ticks(ui, t, dialog, &MISCELLANEOUS, seen);
    heading(ui, t, "Group behavior");
    ui.label(RichText::new("Selection").font(theme::font(size::LABEL)).color(t.text));
    choices(ui, t, dialog, "select", &SELECTION, seen);
    ui.label(RichText::new("Group data").font(theme::font(size::LABEL)).color(t.text));
    choices(ui, t, dialog, "own_content", &GROUP_DATA, seen);
    ticks(ui, t, dialog, &GROUP_TICKS, seen);
}

fn ticks(ui: &mut Ui, t: &Tokens, dialog: &mut BehaviorDialog, boxes: &[Tick], seen: &mut Vec<(String, egui::Rect, bool)>) {
    for (key, label) in boxes {
        let (state, live) = (dialog.tick(key), dialog.live(key));
        let tip = (!live).then(|| format!("This box is for {}, and none of the shapes selected is one.", is_for(key)));
        if tick_row(ui, t, label, state, tip.as_deref(), format!("behavior.box.{key}"), seen)
            && live
            && let Some(slot) = dialog.draft_slot(key)
        {
            // A press ticks a clear or mixed box and clears a ticked one.
            *slot = json!(state != Pressed::On);
        }
    }
}

fn choices(ui: &mut Ui, t: &Tokens, dialog: &mut BehaviorDialog, key: &'static str, list: &[Pick], seen: &mut Vec<(String, egui::Rect, bool)>) {
    let (now, live) = (dialog.chosen(key), dialog.live(key));
    let tip = (!live).then(|| format!("This list is for {}, and none of the shapes selected is one.", is_for(key)));
    for (word, label) in list {
        let on = now.as_deref() == Some(*word);
        let name = format!("behavior.choice.{key}.{word}");
        if radio_row(ui, t, label, on, tip.as_deref(), name, seen)
            && live
            && let Some(slot) = dialog.draft_slot(key)
        {
            *slot = json!(word);
        }
    }
}

/// A box with three states, as wide as its column: ticked, clear, or mixed (a dash); greyed with `tip` when it is not live. → whether it was pressed.
fn tick_row(
    ui: &mut Ui,
    t: &Tokens,
    label: &str,
    state: Pressed,
    tip: Option<&str>,
    key: String,
    seen: &mut Vec<(String, egui::Rect, bool)>,
) -> bool {
    let enabled = tip.is_none();
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width().max(60.0), ROW_H), sense);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, enabled, state == Pressed::On, label));
    let painter = ui.painter_at(rect);
    if enabled && resp.hovered() {
        painter.rect_filled(rect, CornerRadius::same(3), t.hover);
    }
    if resp.has_focus() {
        painter.rect_stroke(rect.shrink(0.5), CornerRadius::same(3), Stroke::new(1.0, t.accent), StrokeKind::Inside);
    }
    let b = egui::Rect::from_center_size(egui::pos2(rect.left() + 11.0, rect.center().y), vec2(14.0, 14.0));
    let fill = if state == Pressed::On && enabled { t.accent } else { t.input_fill };
    painter.rect(b, CornerRadius::same(2), fill, Stroke::new(1.0, t.input_border), StrokeKind::Inside);
    let ink = if enabled { t.accent_text } else { t.text_dim };
    match state {
        Pressed::On => {
            let (p, m, q) = (b.left_top() + vec2(3.0, 7.0), b.left_top() + vec2(6.0, 10.0), b.left_top() + vec2(11.0, 4.0));
            painter.line_segment([p, m], Stroke::new(1.6, ink));
            painter.line_segment([m, q], Stroke::new(1.6, ink));
        }
        Pressed::Part => {
            painter.line_segment([b.left_center() + vec2(3.0, 0.0), b.right_center() - vec2(3.0, 0.0)], Stroke::new(2.0, t.text_dim));
        }
        Pressed::Off => {}
    }
    let colour = if enabled { t.text } else { t.text_dim };
    painter.text(egui::pos2(rect.left() + 26.0, rect.center().y), egui::Align2::LEFT_CENTER, label, theme::font(size::LABEL), colour);
    seen.push((key, rect, enabled));
    let resp = match tip {
        Some(words) => resp.on_hover_text(words),
        None => resp,
    };
    enabled && resp.clicked()
}

/// A round choice, as wide as its column: marked or not; greyed with `tip` when it is not live. → whether it was pressed.
fn radio_row(ui: &mut Ui, t: &Tokens, label: &str, on: bool, tip: Option<&str>, key: String, seen: &mut Vec<(String, egui::Rect, bool)>) -> bool {
    let enabled = tip.is_none();
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width().max(60.0), ROW_H), sense);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, enabled, on, label));
    let painter = ui.painter_at(rect);
    if enabled && resp.hovered() {
        painter.rect_filled(rect, CornerRadius::same(3), t.hover);
    }
    if resp.has_focus() {
        painter.rect_stroke(rect.shrink(0.5), CornerRadius::same(3), Stroke::new(1.0, t.accent), StrokeKind::Inside);
    }
    let centre = egui::pos2(rect.left() + 11.0, rect.center().y);
    painter.circle(centre, 7.0, t.input_fill, Stroke::new(1.0, t.input_border));
    if on {
        painter.circle_filled(centre, 3.5, if enabled { t.accent } else { t.text_dim });
    }
    let colour = if enabled { t.text } else { t.text_dim };
    painter.text(egui::pos2(rect.left() + 26.0, rect.center().y), egui::Align2::LEFT_CENTER, label, theme::font(size::LABEL), colour);
    seen.push((key, rect, enabled));
    let resp = match tip {
        Some(words) => resp.on_hover_text(words),
        None => resp,
    };
    enabled && resp.clicked()
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/dialogs/behavior/tests.rs"]
mod tests;
