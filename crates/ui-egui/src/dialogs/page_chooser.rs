//! The Page dialog: every page of the drawing in one column, in the order of the page tabs, to choose one from.
//!
//! Presentation Mode's Go To › Page... opens it (`canvas/presentation.rs`). It is a chooser and nothing more: what the page taken is for is
//! its opener's ([`Outcome`]), so that Shift+F4's Page dialog can open the same one. The first row is selected as
//! it opens, and OK is inactive while the row selected is the page shown. Tab's order is the list, Help, OK and Cancel, with OK passed over
//! while it is inactive; the list is one stop, and the arrows, Home and End move the selection inside it. Enter presses the button that has
//! the focus, and anywhere else takes the page selected. The list is read from the drawing on every frame, so a page a program adds, renames
//! or deletes is shown as it is, and the selection follows its page or moves to the first row. The dialog writes nothing in the drawing, and
//! no command opens it. `docs/commands/window.md`, "Presentation Mode", gives the rules.

use diacraft_engine::doc::Document;
use diacraft_engine::shown;
use egui::{
    Context, CornerRadius, Direction, Event, EventFilter, Id, Key, Layout, Modifiers, Painter, Rect, Response, RichText, Sense, Stroke, StrokeKind,
    Ui, UiBuilder, pos2, vec2,
};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::window::theme::{self, Tokens, size};

/// The most characters of a page's name a row shows: a file may hold a name of 255.
const NAME_CHARS: usize = 64;
/// The most pages the list holds: the drawing's own cap.
const LIST_PAGES: usize = diacraft_engine::doc::MAX_PAGES;
/// The height of a row of the list, in points.
const ROW_H: f32 = 22.0;
/// The rows the list shows before it scrolls, in a window tall enough.
const LIST_ROWS: f32 = 10.0;
/// The size of a button of the dialog, in points.
const BUTTON_W: f32 = 84.0;
const BUTTON_H: f32 = 26.0;

const KEYS: [(Key, DialogKey); 6] = [
    (Key::ArrowUp, DialogKey::List(ListKey::Up)),
    (Key::ArrowDown, DialogKey::List(ListKey::Down)),
    (Key::Home, DialogKey::List(ListKey::Home)),
    (Key::End, DialogKey::List(ListKey::End)),
    (Key::Enter, DialogKey::Take),
    (Key::Escape, DialogKey::Cancel),
];

/// An entry of the list: a page, the name it shows and whether it is a background page.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Entry {
    id: u32,
    name: String,
    background: bool,
}

/// The Page dialog while it is open.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct PageChooser {
    /// The pages in the list's order: the drawing's.
    entries: Vec<Entry>,
    /// The page selected: the first row's as the dialog opens, unless the opener names another.
    selected: Option<u32>,
    /// Where the list is scrolled to, in points from its top.
    offset: f32,
    /// The selection moved by a key or as the dialog opened: the list scrolls it into sight.
    follow: bool,
    /// Help, OK and Cancel as the last frame drew them: Enter on one of them is that button's.
    buttons: [Option<Id>; 3],
}

/// What the person did with the dialog in a frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
    /// Nothing that closes it: it stays open.
    Open,
    /// OK, Enter or a double-click took this page: the dialog is closed.
    Take(u32),
    /// Cancel or Esc: the dialog is closed and nothing is taken.
    Cancel,
}

/// A key of the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ListKey {
    Up,
    Down,
    Home,
    End,
}

/// The keys the dialog takes, each pressed with no modifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DialogKey {
    List(ListKey),
    Take,
    Cancel,
}

impl PageChooser {
    /// The dialog as it opens on `doc`: every page, with `selected` selected while the drawing has it, else the first row.
    pub(crate) fn open(doc: &Document, selected: Option<u32>) -> PageChooser {
        let entries = entries_of(doc);
        let selected = selected.filter(|id| entries.iter().any(|e| e.id == *id)).or_else(|| entries.first().map(|e| e.id));
        PageChooser { entries, selected, offset: 0.0, follow: true, buttons: [None; 3] }
    }

    /// What `window.state` says of the dialog: the pages in the list's order and the page selected.
    pub(crate) fn state(&self) -> Value {
        json!({ "pages": self.entries.iter().map(|e| e.id).collect::<Vec<_>>(), "selected": self.selected })
    }

    /// The place of the page selected in the list.
    fn at(&self) -> Option<usize> {
        self.selected.and_then(|id| self.entries.iter().position(|e| e.id == id))
    }

    /// Moves the selection by a key of the list, and has the list scroll it into sight.
    fn press(&mut self, key: ListKey) {
        if let Some(entry) = moved(self.at(), self.entries.len(), key).and_then(|at| self.entries.get(at)) {
            self.selected = Some(entry.id);
            self.follow = true;
        }
    }
}

impl DiacraftApp {
    /// Draws the Page dialog `chooser` for a frame, over everything else and modal, with `on_show` the page on show (whose row OK cannot take). → what the person did.
    pub(crate) fn page_chooser(&mut self, ctx: &Context, t: &Tokens, chooser: &mut PageChooser, on_show: Option<u32>) -> Outcome {
        // The list as the drawing is now: the selection follows its page, and goes to the first row when its page is gone.
        if let Some(doc) = self.session().document() {
            chooser.entries = entries_of(doc);
        }
        if chooser.at().is_none() {
            chooser.selected = chooser.entries.first().map(|e| e.id);
            chooser.follow = true;
        }
        let on_button = ctx.memory(|m| m.focused()).is_some_and(|focused| chooser.buttons.contains(&Some(focused)));
        for key in take_keys(ctx, on_button) {
            match key {
                DialogKey::List(key) => chooser.press(key),
                DialogKey::Take => {
                    if let Some(id) = chooser.selected.filter(|_| can_take(chooser.selected, on_show)) {
                        return Outcome::Take(id);
                    }
                }
                DialogKey::Cancel => return Outcome::Cancel,
            }
        }
        let screen = ctx.content_rect();
        let width = (screen.width() - 60.0).clamp(240.0, 340.0);
        // A fixed height (a dialog that finds its size as its parts are drawn takes frames to settle in the middle of the window); in a window too short for ten rows the
        // list is shorter, and scrolls.
        let height = (screen.height() - 170.0).clamp(ROW_H * 3.0, ROW_H * LIST_ROWS);
        let mut outcome = Outcome::Open;
        let mut seen: Vec<(String, egui::Rect, bool)> = Vec::new();
        let modal = egui::Modal::new(Id::unique("page_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(t)).show(ctx, |ui| {
            ui.set_width(width);
            let title = ui.label(RichText::new("Page").font(theme::font(size::TAB + 1.0)).color(t.text));
            title.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, "Page"));
            ui.add_space(6.0);
            if let Some(taken) = page_list(ui, t, chooser, on_show, height, &mut seen) {
                outcome = Outcome::Take(taken);
            }
            ui.add_space(8.0);
            let active = can_take(chooser.selected, on_show);
            let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), BUTTON_H), Sense::hover());
            let gap = ui.spacing().item_spacing.x;
            let size = vec2(BUTTON_W, BUTTON_H);
            let ok_rect = Rect::from_min_size(row.min, size);
            let cancel_rect = Rect::from_min_size(pos2(ok_rect.right() + gap, row.top()), size);
            let help_rect = Rect::from_min_size(pos2(cancel_rect.right() + gap, row.top()), size);
            // The reference's Tab order is the list, Help, OK, Cancel, so Help is built first although it is drawn last. It opens the dialog's help topic in the Help pane,
            // and the dialog stays open.
            let help = place_button(ui, help_rect, true, egui::Button::new(RichText::new("Help").font(theme::font(size::LABEL))));
            seen.push(("pageDialog.help".to_owned(), help.rect, true));
            crate::help::record_dialog(
                ui.ctx(),
                crate::help::DrawnDialog { dialog: "page", tab: None, button: help.rect, clicked: help.clicked(), window: None },
            );
            let ok = place_button(ui, ok_rect, active, egui::Button::new(RichText::new("OK").font(theme::font(size::LABEL))));
            seen.push(("pageDialog.ok".to_owned(), ok.rect, active));
            if ok.clicked()
                && let Some(id) = chooser.selected
            {
                outcome = Outcome::Take(id);
            }
            let cancel = place_button(ui, cancel_rect, true, egui::Button::new(RichText::new("Cancel").font(theme::font(size::LABEL))));
            seen.push(("pageDialog.cancel".to_owned(), cancel.rect, true));
            chooser.buttons = [Some(help.id), Some(ok.id), Some(cancel.id)];
            if cancel.clicked() {
                outcome = Outcome::Cancel;
            }
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        outcome
    }
}

/// Places `widget` at `rect`, quiet (disabled) when `enabled` is false. A control is built where the dialog's Tab order wants it and drawn where the dialog wants it.
fn place_button(ui: &mut Ui, rect: Rect, enabled: bool, widget: impl egui::Widget) -> Response {
    let builder = UiBuilder::new().max_rect(rect).layout(Layout::centered_and_justified(Direction::TopDown));
    let builder = if enabled { builder } else { builder.disabled() };
    ui.scope_builder(builder, |ui| ui.add(widget)).inner
}

/// The place in a list of `count` rows that `key` selects, from the place `at` (`None`: no row selected). Home is the first and End the last; Down is the next and Up the
/// one before, and neither leaves the list; from no row both select the first. `None` only for an empty list.
fn moved(at: Option<usize>, count: usize, key: ListKey) -> Option<usize> {
    let last = count.checked_sub(1)?;
    Some(match (key, at) {
        (ListKey::Home, _) | (ListKey::Up | ListKey::Down, None) => 0,
        (ListKey::End, _) => last,
        (ListKey::Down, Some(at)) => at.saturating_add(1).min(last),
        (ListKey::Up, Some(at)) => at.saturating_sub(1).min(last),
    })
}

/// Where a list `height` points tall, scrolled to `offset` with rows `pitch` apart, is to be scrolled so that row `at` is wholly in sight: as it is when the row is.
fn in_sight(offset: f32, at: usize, pitch: f32, height: f32) -> f32 {
    let top = at as f32 * pitch;
    let bottom = top + pitch;
    if top < offset {
        top
    } else if bottom > offset + height {
        (bottom - height).max(0.0)
    } else {
        offset
    }
}

/// Whether the dialog may take the page `selected` while `on_show` is the page shown: OK is inactive while the row selected is the page shown (observed).
fn can_take(selected: Option<u32>, on_show: Option<u32>) -> bool {
    selected.is_some() && selected != on_show
}

/// The words a screen reader says of a row: its name, its kind, and whether it is the page shown (a proposal for the words).
fn spoken(name: &str, background: bool, is_shown: bool) -> String {
    let kind = if background { "background page" } else { "page" };
    if is_shown { format!("{name}, {kind}, shown") } else { format!("{name}, {kind}") }
}

/// The drawing's pages in the order of the list: the order of the page tabs, the foreground pages and then the background pages, each in the drawing's order.
/// The reference has the drawing's order with the background page last (End selected it); DiaCraft's model keeps background pages first, so the tabs' order
/// is the one a person knows the drawing by.
fn entries_of(doc: &Document) -> Vec<Entry> {
    crate::window::page_tabs::tab_order(doc)
        .into_iter()
        .take(LIST_PAGES)
        .map(|(id, name)| Entry { id, name: shown(name, NAME_CHARS), background: doc.page(id).is_some_and(|p| p.background) })
        .collect()
}

/// Takes the dialog's keys out of the frame, in the order they were pressed. Each is pressed with no modifier. With `on_button`, a button of the dialog has the focus: Enter is
/// left for it, as it presses that button.
fn take_keys(ctx: &Context, on_button: bool) -> Vec<DialogKey> {
    let mut keys = Vec::new();
    ctx.input_mut(|i| {
        i.events.retain(|e| {
            let Event::Key { key, pressed, modifiers, .. } = e else { return true };
            let taken = |does: &DialogKey| !(on_button && *does == DialogKey::Take);
            match KEYS.iter().find(|(k, does)| k == key && taken(does)).filter(|_| modifiers.matches_exact(Modifiers::NONE)) {
                Some((_, does)) => {
                    if *pressed {
                        keys.push(*does);
                    }
                    false
                }
                None => true,
            }
        });
    });
    keys
}

/// The id of the list, the one widget of it that takes the keyboard's focus.
fn list_id() -> Id {
    Id::unique("page_dialog_list_focus")
}

/// The list of pages, `height` points tall: a click selects a page, and a double-click takes it unless it is the page shown. **The list is one stop of Tab's order**: the rows are
/// clicked but take no focus, and the list as a whole does, with a ring round it; the arrows move the selection inside it. → the page a double-click took.
fn page_list(
    ui: &mut Ui,
    t: &Tokens,
    chooser: &mut PageChooser,
    on_show: Option<u32>,
    height: f32,
    seen: &mut Vec<(String, egui::Rect, bool)>,
) -> Option<u32> {
    let mut taken = None;
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.style_mut().spacing.scroll = egui::style::ScrollStyle::solid();
        let mut area =
            egui::ScrollArea::vertical().id_salt("page_dialog_list").min_scrolled_height(height).max_height(height).auto_shrink([false, false]);
        if std::mem::take(&mut chooser.follow)
            && let Some(at) = chooser.at()
        {
            chooser.offset = in_sight(chooser.offset, at, ROW_H, height);
            area = area.vertical_scroll_offset(chooser.offset);
        }
        let count = chooser.entries.len();
        let mut clicked = false;
        let out = area.show_rows(ui, ROW_H, count, |ui, rows| {
            for at in rows {
                let Some(entry) = chooser.entries.get(at).cloned() else { continue };
                let on = chooser.selected == Some(entry.id);
                let is_shown = on_show == Some(entry.id);
                let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width().max(60.0), ROW_H), Sense::CLICK);
                let words = spoken(&entry.name, entry.background, is_shown);
                resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::ListItem, true, on, &words));
                paint_row(ui.painter_at(rect), t, rect, &entry, on, is_shown, resp.hovered());
                seen.push((format!("pageDialog.page.{}", entry.id), rect, true));
                if resp.clicked() {
                    chooser.selected = Some(entry.id);
                    clicked = true;
                }
                // egui counts a double-click that closely follows another click as a third click: either takes the page.
                if (resp.double_clicked() || resp.triple_clicked()) && !is_shown {
                    taken = Some(entry.id);
                }
            }
        });
        chooser.offset = out.state.clamped_offset().y;
        seen.push(("pageDialog.list".to_owned(), out.inner_rect, true));
        list_focus(ui, t, out.inner_rect, chooser, on_show, clicked);
    });
    taken
}

/// The focus of the list, over its `rect`: a click on a row gives it, the arrows stay with it, a ring shows it, and a screen reader hears the row selected.
fn list_focus(ui: &mut Ui, t: &Tokens, rect: Rect, chooser: &PageChooser, on_show: Option<u32>, clicked: bool) {
    let list = ui.interact(rect, list_id(), Sense::focusable_noninteractive());
    if clicked {
        list.request_focus();
    }
    let selected = chooser.entries.iter().find(|e| chooser.selected == Some(e.id));
    let words = selected.map_or_else(|| "Pages".to_owned(), |e| format!("Pages: {}", spoken(&e.name, e.background, on_show == Some(e.id))));
    list.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ListBox, true, &words));
    if list.has_focus() {
        // Without this egui would move the focus away with the arrows that move the selection.
        let keep = EventFilter { horizontal_arrows: true, vertical_arrows: true, ..EventFilter::default() };
        ui.memory_mut(|m| m.set_focus_lock_filter(list.id, keep));
        ui.painter().rect_stroke(rect, CornerRadius::same(3), Stroke::new(1.5, t.accent), StrokeKind::Inside);
    }
}

/// A row of the list: the selection's or the pointer's ground, the dot of the page shown, the sheet of its kind (two stacked sheets for a background page) and its name.
fn paint_row(painter: Painter, t: &Tokens, rect: Rect, entry: &Entry, on: bool, is_shown: bool, hovered: bool) {
    if on {
        painter.rect_filled(rect, CornerRadius::same(3), t.accent_soft);
    } else if hovered {
        painter.rect_filled(rect, CornerRadius::same(3), t.hover);
    }
    let mid = rect.center().y;
    if is_shown {
        painter.circle_filled(pos2(rect.left() + 9.0, mid), 3.0, t.accent);
    }
    let sheet = Rect::from_center_size(pos2(rect.left() + 24.0, mid), vec2(9.0, 12.0));
    let ink = Stroke::new(1.0, t.icon_ink);
    if entry.background {
        let behind = sheet.translate(vec2(2.5, -2.5));
        painter.rect(behind, CornerRadius::ZERO, t.icon_fill, ink, StrokeKind::Inside);
    }
    painter.rect(sheet, CornerRadius::ZERO, t.icon_fill, ink, StrokeKind::Inside);
    painter.text(pos2(rect.left() + 38.0, mid), egui::Align2::LEFT_CENTER, &entry.name, theme::font(size::LABEL), t.text);
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/dialogs/page_chooser/tests.rs"]
mod tests;
