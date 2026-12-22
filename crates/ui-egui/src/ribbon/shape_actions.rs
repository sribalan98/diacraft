//! The items of a shape's own in its right-click menu (item 1):
//! the rows of its Actions section, as `shape.actions` answers them, above the usual rows with a divider, and those whose text starts with a percent sign below all of them.
//! An item with items of its own opens them in a submenu beside it. An item DiaCraft cannot run is drawn quiet with the reason as its tip, so that it never looks like a command that does
//! nothing. The rows are `menu.ShapeAction.<row>`. Choosing one, by the pointer, by Enter or by the letter its label underlines, runs `shape.run_action`, and the window opens what the answer
//! says it opens (a program that calls the command opens nothing) and says what the item could not do in the status bar.

use diacraft_engine::draw::actions::row_dialog;
use egui::containers::menu::{MenuConfig, MenuState, SubMenu};
use egui::text::{LayoutJob, TextFormat};
use egui::{Color32, CornerRadius, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};
use serde_json::{Value, json};

use super::controls::{self, Cx, Side};
use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::window::icons;
use crate::window::theme::{self, size};
use crate::window::widgets::{self, label_colour, menu_scroll, paint_button_bg, text_width};

/// The most items a menu draws: `shape.actions` reads at most 256 rows.
const MAX_ITEMS: usize = 256;

/// The most characters of a row, its label and its reason the menu keeps: the engine's cap on a row's text.
const MAX_TEXT_CHARS: usize = 256;

/// The room before a label, for its mark, and after it, for the arrow of a submenu.
const BEFORE: f32 = 30.0;
const AFTER: f32 = 34.0;

/// One item of a shape's own.
#[derive(Clone, Debug)]
pub(crate) struct ShapeAction {
    row: String,
    label: String,
    /// The letter that chooses the item, and its place in the label.
    access: Option<(char, usize)>,
    enabled: bool,
    checked: bool,
    begins_group: bool,
    at_bottom: bool,
    why: String,
    children: Vec<ShapeAction>,
}

/// `text` cut to [`MAX_TEXT_CHARS`] before it is copied.
fn cut(text: &str) -> String {
    text.chars().take(MAX_TEXT_CHARS).collect()
}

/// The items of the shape `id` of `page`, none where the engine refuses to list them.
pub(crate) fn read(app: &mut DiacraftApp, page: u32, id: u32) -> Vec<ShapeAction> {
    let Ok(answer) = app.session.execute("shape.actions", &json!({"page": page, "id": id})) else { return Vec::new() };
    let mut items = listed(answer.get("items"));
    for (item, answered) in items.iter_mut() {
        item.children = listed(answered.get("children")).into_iter().map(|(child, _)| child).collect();
    }
    items.into_iter().map(|(item, _)| item).collect()
}

/// The items of a list of an answer, each with what it was read from and without those of its submenu.
fn listed(items: Option<&Value>) -> Vec<(ShapeAction, &Value)> {
    let Some(items) = items.and_then(Value::as_array) else { return Vec::new() };
    let text = |v: &Value, key: &str| cut(v.get(key).and_then(Value::as_str).unwrap_or(""));
    let flag = |v: &Value, key: &str| v.get(key).and_then(Value::as_bool).unwrap_or(false);
    let access = |v: &Value| {
        let key = v.get("access_key").and_then(Value::as_str)?.chars().next()?;
        Some((key, usize::try_from(v.get("access_at").and_then(Value::as_u64)?).ok()?))
    };
    items
        .iter()
        .take(MAX_ITEMS)
        .map(|item| {
            let read = ShapeAction {
                row: text(item, "row"),
                label: text(item, "label"),
                access: access(item),
                enabled: flag(item, "enabled"),
                checked: flag(item, "checked"),
                begins_group: flag(item, "begins_group"),
                at_bottom: flag(item, "at_bottom"),
                why: text(item, "why"),
                children: Vec::new(),
            };
            (read, item)
        })
        .filter(|(item, _)| !item.row.is_empty() && !item.label.is_empty())
        .collect()
}

/// How wide the menu is made by the items: the widest label with room for a mark before it.
pub(crate) fn width(ui: &Ui, items: &[ShapeAction]) -> f32 {
    let font = theme::font(size::LABEL);
    items.iter().map(|item| BEFORE + text_width(ui, &item.label, &font) + AFTER).fold(0.0_f32, f32::max)
}

/// Draws the items that go above the usual rows, or with `bottom` those that go below them, with the divider between the two; nothing where there are none.
pub(crate) fn rows(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, page: u32, id: u32, items: &[ShapeAction], bottom: bool) {
    let drawn = list(app, ui, cx, (page, id), items, Some(bottom));
    if drawn && !bottom {
        ui.separator();
    }
}

/// Draws the items of one menu, or of the part of it that `bottom` names, each with the separator above it that it asks for: the first of a part has none, but the first of the bottom is
/// always parted from the usual rows. → whether it drew one.
fn list(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, of: (u32, u32), items: &[ShapeAction], bottom: Option<bool>) -> bool {
    let asked = by_letter(ui, items);
    let mut drawn = false;
    for (at, item) in items.iter().enumerate().filter(|(_, item)| bottom.is_none_or(|bottom| item.at_bottom == bottom)) {
        let parted = if drawn { item.begins_group } else { bottom == Some(true) };
        if parted {
            ui.separator();
        }
        row(app, ui, cx, of, item, asked == Some(at));
        drawn = true;
    }
    drawn
}

/// Which item of the menu `ui` is in is chosen by the letter pressed in this frame: the first that can be chosen and underlines it. None while a submenu of the menu is open: the letter is then
/// for that one's items.
fn by_letter(ui: &Ui, items: &[ShapeAction]) -> Option<usize> {
    if MenuState::from_ui(ui, |state, _| state.open_item.is_some()) {
        return None;
    }
    let letters: Vec<String> = ui.input(|input| input.events.iter().filter_map(|event| letter_of(event).map(str::to_lowercase)).collect());
    if letters.is_empty() {
        return None;
    }
    items.iter().position(|item| item.enabled && item.access.is_some_and(|(key, _)| letters.contains(&key.to_lowercase().to_string())))
}

/// The letter an event types: a key pressed with no command key, or a text.
fn letter_of(event: &egui::Event) -> Option<&str> {
    match event {
        egui::Event::Key { key, pressed: true, modifiers, .. } if !modifiers.ctrl && !modifiers.command => Some(key.name()),
        egui::Event::Text(text) => Some(text),
        _ => None,
    }
}

/// Draws one item; `asked` says that its letter was pressed.
fn row(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, of: (u32, u32), item: &ShapeAction, asked: bool) {
    let opens = !item.children.is_empty();
    let (rect, mut resp) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), if item.enabled { Sense::click() } else { Sense::hover() });
    if asked {
        // The letter is used here: the submenu it opens, and the drawing once the menu has closed, do not see it.
        ui.input_mut(|input| input.events.retain(|event| letter_of(event).is_none()));
        if opens {
            // As Enter on the row: the submenu opens and takes the keyboard.
            resp.request_focus();
            resp.flags.insert(egui::response::Flags::FAKE_PRIMARY_CLICKED);
        }
    }
    if item.checked {
        widgets::name_check(&resp, item.enabled, true, &item.label);
    } else {
        widgets::name_button(&resp, item.enabled, &item.label);
    }
    paint(ui, cx, rect, &resp, item);
    app.note(format!("menu.ShapeAction.{}", item.row), rect, item.enabled);
    if !item.enabled {
        resp.menu_tip(item.why.clone());
    } else if opens {
        submenu(app, ui, cx, of, item, &resp);
    } else if asked || resp.clicked() {
        run(app, of.0, of.1, &item.row);
        controls::chosen(app, ui);
    }
}

/// Paints an item: its ground, the tick of one that is on, its label with the letter that chooses it underlined, and the arrow of one that opens a submenu.
fn paint(ui: &Ui, cx: Cx, rect: Rect, resp: &Response, item: &ShapeAction) {
    paint_button_bg(ui, rect, resp, item.enabled, false, &cx.t, 3);
    let painter = ui.painter();
    if item.checked {
        let b = Rect::from_center_size(pos2(rect.left() + 12.0, rect.center().y), Vec2::splat(13.0));
        painter.rect(b, CornerRadius::same(2), cx.t.accent, Stroke::new(1.0, cx.t.input_border), StrokeKind::Inside);
        let (a, m, z) = (b.left_top() + vec2(2.5, 6.5), b.left_top() + vec2(5.5, 9.5), b.left_top() + vec2(10.5, 3.5));
        painter.line_segment([a, m], Stroke::new(1.6, cx.t.accent_text));
        painter.line_segment([m, z], Stroke::new(1.6, cx.t.accent_text));
    }
    let colour = label_colour(&cx.t, item.enabled);
    let opens = !item.children.is_empty();
    let font = theme::font(size::LABEL);
    let room = rect.width() - BEFORE - if opens { 22.0 } else { 6.0 };
    let shown = controls::elided(ui, &item.label, &font, room);
    let galley = painter.layout_job(label_job(&shown, item.access, &font, colour));
    painter.galley(pos2(rect.left() + BEFORE, rect.center().y - galley.size().y * 0.5), galley, colour);
    if opens {
        icons::chevron(painter, pos2(rect.right() - 10.0, rect.center().y), 2.5, colour);
    }
}

/// The label `shown` in one line, with its character at the place of `access` underlined, where the label was not cut before it.
fn label_job(shown: &str, access: Option<(char, usize)>, font: &egui::FontId, colour: Color32) -> LayoutJob {
    let plain = TextFormat::simple(font.clone(), colour);
    let mut job = LayoutJob { break_on_newline: false, ..LayoutJob::default() };
    let found = access.and_then(|(key, at)| shown.char_indices().nth(at).filter(|(_, c)| *c == key));
    let Some((from, key)) = found else {
        job.append(shown, 0.0, plain);
        return job;
    };
    let to = from.saturating_add(key.len_utf8());
    let underlined = TextFormat { underline: Stroke::new(1.0, colour), ..plain.clone() };
    for (range, format) in [(0..from, plain.clone()), (from..to, underlined), (to..shown.len(), plain)] {
        job.append(shown.get(range).unwrap_or_default(), 0.0, format);
    }
    job
}

/// The submenu of `item` beside its row `resp`, on the side that has room for it, as tall as the window lets it be and scrolling past that.
fn submenu(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, of: (u32, u32), item: &ShapeAction, resp: &Response) {
    let wanted = width(ui, &item.children);
    let frame = egui::Frame::menu(ui.style()).total_margin().sum().x;
    let around = frame + egui::style::ScrollStyle::solid().allocated_width();
    let gap = frame * 0.5 + MenuConfig::new().submenu_gap;
    let window = ui.ctx().content_rect();
    let (side, room) = controls::submenu_placement(window.right() - resp.rect.right() - gap, resp.rect.left() - gap - window.left(), wanted + around);
    // egui opens a submenu on the side the interface reads to: it is turned for this one to say which side is wanted.
    let native = ui.style().right_to_left;
    ui.style_mut().right_to_left = side == Side::Left;
    SubMenu::new().show(ui, resp, |ui| {
        menu_scroll::tall_menu(ui, &cx.t, wanted.min((room - around).max(0.0)), |ui| {
            list(app, ui, cx, of, &item.children, None);
        });
    });
    ui.style_mut().right_to_left = native;
}

/// Chooses the item, opens what the answer says it opens (the Shape Data window, or the dialog the shape's master declares for the row) and says in the status bar what was not done.
fn run(app: &mut DiacraftApp, page: u32, id: u32, row: &str) {
    let answer = match app.execute("shape.run_action", &json!({"page": page, "id": id, "row": row})) {
        Ok(answer) => answer,
        Err(e) => {
            app.set_notice(&crate::dialogs::shape_data::words(&e));
            return;
        }
    };
    match answer.get("opens").and_then(Value::as_str) {
        Some("shape_data") => {
            if let Err(e) = app.execute("window.pane", &json!({"pane": "shape_data", "shown": true})) {
                app.set_notice(&crate::dialogs::shape_data::words(&e));
            }
        }
        Some(_) => {
            let dialog = app.session.document().and_then(|doc| row_dialog(doc, page, id, row));
            if let Some(dialog) = dialog {
                app.open_shape_dialog(page, id, dialog);
            }
        }
        None => {}
    }
    let notes: Vec<&str> = answer.get("notes").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).collect();
    if !notes.is_empty() {
        app.set_notice(&notes.join("; "));
    }
}
