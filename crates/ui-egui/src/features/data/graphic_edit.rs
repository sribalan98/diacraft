//! **Edit Data Graphic** and **New Data Graphic**:
//! the definition of a data graphic of the drawing, as a list of items.
//!
//! `docs/commands/data.md`, "Edit Data Graphic and New Data Graphic", gives the dialog, what OK and Apply send and DiaCraft's own rules.
//! The window commands are `window.newDataGraphic {close?}` and `window.editDataGraphic {name?, close?}`. The window
//! is thin: it reads the definition, keeps a draft of it, and OK and Apply send one command; with Only selected shapes the shapes selected
//! when the dialog opened get a copy under the next free name. New Item and Edit Item open Edit Item over this dialog
//! (`graphic_item.rs`), whose OK gives the item to the draft and sends nothing; a double click on a row is Edit Item.
//! The arrows move only the items that draw: a Color by Value item has no member.

mod data_graphic_edit_dialog;
mod press;
mod scope;

pub(crate) use data_graphic_edit_dialog::DataGraphicEditDialog;

use press::Press;
use scope::Scope;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use diacraft_engine::draw::data_graphic::MAX_HOSTS;
use diacraft_engine::draw::data_graphic::definition::{self, Definition, Horizontal, Item, MAX_ITEMS, Vertical};
use diacraft_engine::{EngineError, Result, shown};
use egui::{Context, CornerRadius, Id, Key, Modifiers, Rect, RichText, Sense, Shape, Stroke, StrokeKind, Ui, UiBuilder, pos2, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::commands::bad;
use crate::dialogs::ask::Card;
use crate::features::data::graphic_item::{
    PageField, Seen, braced, button, captioned, field_caption, heading, label_text, list, page_fields, retarget,
};
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets;

const NEW_ID: &str = "window.newDataGraphic";
const EDIT_ID: &str = "window.editDataGraphic";

/// Counts the openings, so that each has a card of its own (egui keeps the size and the scroll of a card by its id).
static OPENINGS: AtomicU64 = AtomicU64::new(0);

/// The most rows of the table the card shows before the table scrolls.
const TABLE_ROWS: usize = 8;
/// The height of a row of the table, and of its header.
const ROW: f32 = 26.0;
/// The label of the undo step New Data Graphic makes, whether or not it gives the data graphic to shapes.
const NEW_LABEL: &str = "New Data Graphic";

/// The data graphic Edit Data Graphic opens on, with the shapes selected.
struct Target {
    page: u32,
    name: String,
    shapes: Vec<u32>,
}

/// What Edit Item over this dialog is given: the draft, the page's data fields, the page and the shape selected first.
pub(crate) type DraftView = (Definition, Arc<Vec<PageField>>, u32, Option<u32>);

impl DiacraftApp {
    /// The data graphic Edit Data Graphic opens on, or why there is none: the first shape selected that names a data graphic the drawing has.
    fn data_edit_target(&self) -> std::result::Result<Target, String> {
        let (page, name) = self.edited_graphic()?;
        Ok(Target { page, name, shapes: self.ui.edit.selection().iter().copied().take(MAX_HOSTS).collect() })
    }

    /// The page on view and the name of the data graphic of the first shape selected that has one the drawing holds, or why there is none.
    fn edited_graphic(&self) -> std::result::Result<(u32, String), String> {
        self.command_enabled("data_graphic.edit")?;
        let page = self.page_on_view().ok_or_else(|| "no page is on view".to_owned())?;
        if self.ui.edit.selection_page() != Some(page) || self.ui.edit.selection().is_empty() {
            return Err("select a shape that has a data graphic".to_owned());
        }
        let name = self.kept_verdict(|a| &mut a.edited_graphic, || self.read_edited_graphic(page))?;
        Ok((page, name))
    }

    /// [`Self::edited_graphic`]'s name, read from page `page`: the shapes of the page that have a data graphic are found once, and asked for each shape selected.
    fn read_edited_graphic(&self, page: u32) -> std::result::Result<String, String> {
        let doc = self.session.document().ok_or_else(|| "no document open".to_owned())?;
        let hosts = definition::hosts_on(doc, page, None).map_err(|_| "the page holds too many shapes to look for data graphics".to_owned())?;
        // Every name of an `ID` is kept: a file may hold two shapes of one.
        let mut named: HashMap<u32, Vec<String>> = HashMap::with_capacity(hosts.len());
        for host in hosts {
            named.entry(host.shape).or_default().push(host.definition);
        }
        let selected = self.ui.edit.selection().iter();
        let found = selected.filter_map(|id| named.get(id)).flatten().find(|name| definition::find(doc, name).is_some());
        found.cloned().ok_or_else(|| "no shape selected has a data graphic of the drawing".to_owned())
    }

    /// Why Create New Data Graphic or Edit Data Graphic cannot open.
    pub(crate) fn data_graphic_edit_verdict(&self, id: &str) -> std::result::Result<(), String> {
        if id == NEW_ID { self.command_enabled("data_graphic.define") } else { self.edited_graphic().map(|_| ()) }
    }

    /// The data graphic `name` Edit Data Graphic opens on, named by the gallery's tile menu: the shapes selected that have it are the ones Only selected shapes means, and there may be none.
    fn data_edit_target_named(&self, name: &str) -> std::result::Result<Target, String> {
        self.command_enabled("data_graphic.edit")?;
        let page = self.page_on_view().ok_or_else(|| "no page is on view".to_owned())?;
        let doc = self.session.document().ok_or_else(|| "no document open".to_owned())?;
        let found = definition::find(doc, name).ok_or_else(|| format!("the drawing has no data graphic called `{}`", shown(name, 64)))?;
        let hosts = definition::hosts_on(doc, page, None).map_err(|_| "the page holds too many shapes to look for data graphics".to_owned())?;
        let selected: &[u32] = if self.ui.edit.selection_page() == Some(page) { self.ui.edit.selection() } else { &[] };
        let has_it: HashSet<u32> = hosts.iter().filter(|h| h.definition.eq_ignore_ascii_case(&found.name)).map(|h| h.shape).collect();
        let shapes = selected.iter().copied().filter(|id| has_it.contains(id)).take(MAX_HOSTS).collect();
        Ok(Target { page, name: found.name, shapes })
    }

    /// `window.newDataGraphic` and `window.editDataGraphic {name?}`: opens the dialog, or closes it.
    pub(crate) fn data_graphic_edit_command(&mut self, id: &str, close: bool, named: Option<&str>) -> Result<()> {
        if close {
            self.close_data_graphic_edit();
            return Ok(());
        }
        if self.ui.data_graphic_edit.is_some() {
            return Ok(());
        }
        let target = if id == NEW_ID {
            None
        } else {
            let found = match named {
                Some(name) => self.data_edit_target_named(name),
                None => self.data_edit_target(),
            };
            Some(found.map_err(|reason| EngineError::Disabled { cmd: EDIT_ID.to_owned(), reason })?)
        };
        let page = match &target {
            Some(t) => t.page,
            None => self.page_on_view().or_else(|| self.current_page()).ok_or_else(|| bad(NEW_ID, "no document open"))?,
        };
        let shapes: Vec<u32> = match &target {
            Some(t) => t.shapes.clone(),
            None if self.ui.edit.selection_page() == Some(page) => self.ui.edit.selection().iter().copied().take(MAX_HOSTS).collect(),
            None => Vec::new(),
        };
        let doc = self.session.document().ok_or_else(|| bad(id, "no document open"))?;
        let (name, draft) = match target {
            Some(t) => {
                let found = definition::find(doc, &t.name)
                    .ok_or_else(|| bad(EDIT_ID, format!("there is no data graphic called `{}`", shown(&t.name, 64))))?;
                (Some(found.name.clone()), found)
            }
            None => (None, Definition::new("")),
        };
        let fields = Arc::new(page_fields(doc, page));
        self.ui.data_graphic_edit = Some(DataGraphicEditDialog {
            opening: OPENINGS.fetch_add(1, Ordering::Relaxed),
            name,
            page,
            shapes,
            original: draft.clone(),
            draft,
            fields,
            row: None,
            scope: Scope::All,
            error: None,
            asking: None,
        });
        Ok(())
    }

    /// Closes the dialog, and Edit Item over it.
    pub(crate) fn close_data_graphic_edit(&mut self) {
        if self.ui.data_graphic_edit.take().is_some() && self.ui.data_graphic_item.as_ref().is_some_and(|d| d.is_for_draft()) {
            self.close_data_graphic_item();
        }
    }

    /// The dialog for the window state and the tests: `null` when it is closed.
    pub(crate) fn data_graphic_edit_state(&self) -> Value {
        let Some(d) = &self.ui.data_graphic_edit else { return Value::Null };
        let items: Vec<Value> = d
            .draft
            .items
            .iter()
            .map(|i| json!({"field": field_caption(&i.field), "displayedAs": i.kind.caption(), "position": DataGraphicEditDialog::position_caption(i), "style": i.style}))
            .collect();
        json!({
            "title": d.title(),
            "name": d.name,
            "items": items,
            "selectedRow": d.row,
            "defaultPosition": {"horizontal": d.draft.default_position.horizontal.caption(), "vertical": d.draft.default_position.vertical.caption()},
            "showBorder": d.draft.show_border,
            "hidesText": d.draft.hides_text,
            "scope": d.scope.word(),
            "scopeEnabled": d.scope_enabled(),
            "changed": d.changed(),
            "asking": d.asking.is_some(),
            "shapes": d.shapes,
            "why": d.why(),
            "error": d.error,
        })
    }

    /// The draft the dialog holds, the page's data fields, its page and the shape that Edit Item looks at (the first selected), for the item dialog over it.
    pub(crate) fn edit_dialog_draft(&self) -> Option<DraftView> {
        let d = self.ui.data_graphic_edit.as_ref()?;
        Some((d.draft.clone(), Arc::clone(&d.fields), d.page, d.shapes.first().copied()))
    }

    /// The item Edit Item over this dialog finished with: it replaces the item of row `index` (from 1), or is added.
    pub(crate) fn give_item_to_edit_dialog(&mut self, index: Option<usize>, item: Item) {
        let Some(d) = self.ui.data_graphic_edit.as_mut() else { return };
        match index.and_then(|n| n.checked_sub(1)) {
            Some(at) => {
                if let Some(slot) = d.draft.items.get_mut(at) {
                    // An item edited is the item it was.
                    let number = slot.number;
                    *slot = Item { number, ..item.clone() };
                }
            }
            None if d.draft.items.len() < MAX_ITEMS => d.draft.items.push(item.clone()),
            None => {}
        }
        d.settle_around(&item);
        d.error = None;
    }

    /// OK or Apply: sends the commands of the draft as one undo step. A refusal stays in the dialog, in words. → whether the drawing took it.
    fn send_data_graphic_edit(&mut self, give: bool) -> bool {
        let Some(d) = self.ui.data_graphic_edit.as_ref() else { return false };
        if d.why().is_some() {
            return false;
        }
        let next = self.session.document().map(definition::next_name).unwrap_or_default();
        let new = d.name.is_none();
        let sent = d.commands(&next, give);
        let result = match sent.as_slice() {
            [(command, params)] if !new => self.execute(command, params),
            _ => {
                // New Data Graphic is one undo step named so, whether it makes the data graphic alone or gives it to shapes too.
                let commands: Vec<Value> = sent.iter().map(|(command, params)| json!({"command": command, "params": params})).collect();
                self.execute("command.batch", &json!({"label": NEW_LABEL, "commands": commands}))
            }
        };
        match result {
            Ok(answer) => {
                // The name the drawing holds: the answer of `data_graphic.edit`, and the name a new data graphic was given.
                let made = answer["name"].as_str().map(str::to_owned).unwrap_or(next);
                self.reread_data_graphic_edit(&made);
                true
            }
            Err(e) => {
                if let Some(d) = self.ui.data_graphic_edit.as_mut() {
                    d.error = Some(e.to_string());
                }
                false
            }
        }
    }

    /// After Apply the dialog is the Edit Data Graphic of `name` as the drawing holds it.
    fn reread_data_graphic_edit(&mut self, name: &str) {
        let found = self.session.document().and_then(|doc| definition::find(doc, name));
        let Some(d) = self.ui.data_graphic_edit.as_mut() else { return };
        if let Some(found) = found {
            d.name = Some(found.name.clone());
            d.original = found.clone();
            d.draft = found;
        }
        d.row = None;
        d.scope = Scope::All;
        d.error = None;
    }

    pub(crate) fn data_graphic_edit_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut d) = self.ui.data_graphic_edit.take() else { return };
        let screen = ctx.content_rect();
        let width = (screen.width() - 60.0).clamp(300.0, 600.0);
        // Edit Item over this dialog, a list that is open, and the Colors dialog or the Field dialog take Escape and Enter first.
        let on_top = self.ui.data_graphic_item.is_none()
            && self.ui.colors_dialog.is_none()
            && self.ui.insert.field.is_none()
            && d.asking.is_none()
            && !egui::Popup::is_any_open(ctx);
        let mut press = Press::default();
        // Enter is OK while no control has the keyboard.
        if on_top && ctx.memory(|m| m.focused().is_none()) && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
            press.ok = true;
        }
        let mut seen = Seen::new();
        let modal = egui::Modal::new(Id::unique(("data_graphic_edit_dialog", d.opening))).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(
            ctx,
            |ui| {
                ui.set_width(width);
                ui.label(RichText::new(d.title()).font(theme::font(size::TAB + 1.0)).color(t.text));
                ui.add_space(4.0);
                toolbar(ui, &t, &d, &mut seen, &mut press);
                ui.add_space(4.0);
                table(ui, &t, &mut d, width, &mut seen, &mut press);
                ui.add_space(6.0);
                default_position(ui, &t, &mut d, &mut seen);
                options(ui, &t, &mut d, &mut seen);
                scope(ui, &t, &mut d, &mut seen);
                let why = d.why();
                if let Some(words) = d.error.as_deref().or(why) {
                    ui.add_space(4.0);
                    let said = ui.add(egui::Label::new(RichText::new(words).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
                    seen.push((if d.error.is_some() { "dgedit.error" } else { "dgedit.why" }.to_owned(), said.rect, true));
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    widgets::dialog_help(ui, "data_graphic_edit", None);
                    press.apply |= button(ui, "dgedit.apply", "Apply", d.can_apply(), &mut seen);
                    press.ok |= button(ui, "dgedit.ok", "OK", why.is_none(), &mut seen);
                    press.cancel |= button(ui, "dgedit.cancel", "Cancel", true, &mut seen);
                });
            },
        );
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if on_top && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            press.cancel = true;
        }
        if press.up {
            d.move_row(true);
        }
        if press.down {
            d.move_row(false);
        }
        if press.delete {
            d.delete_row();
        }
        let row = d.row;
        self.ui.data_graphic_edit = Some(d);
        let asked = press.any();
        self.act_on_press(press, row);
        self.apply_question_card(ctx, t);
        if asked {
            ctx.request_repaint();
        }
    }

    /// OK (`close`) or Apply: New Data Graphic with shapes selected asks first whether the data graphic goes to them, and any other sends at once.
    fn press_ok_or_apply(&mut self, close: bool) {
        let asks = self.ui.data_graphic_edit.as_ref().is_some_and(|d| d.name.is_none() && !d.shapes.is_empty() && d.why().is_none());
        if asks {
            if let Some(d) = self.ui.data_graphic_edit.as_mut() {
                d.asking = Some(close);
            }
        } else if self.send_data_graphic_edit(false) && close {
            self.close_data_graphic_edit();
        }
    }

    /// New Data Graphic's question: Yes makes the data graphic and gives it to the shapes selected, in place of the data graphic they have, and No only makes it. The words are DiaCraft's
    /// own (the reference's are not read), and so are the two buttons' names; Escape goes back to the dialog and makes nothing.
    fn apply_question_card(&mut self, ctx: &Context, t: Tokens) {
        let Some(close) = self.ui.data_graphic_edit.as_ref().and_then(|d| d.asking) else { return };
        let card = Card {
            id: "card_apply_new_graphic",
            heading: "Apply this data graphic to the selected shapes?",
            detail: "Yes makes the data graphic and gives it to the shapes selected, in place of the data graphic they have. No only makes it, and you can choose it in Available Data Graphics later.",
            buttons: &[("Yes", "apply_new.yes", true), ("No", "apply_new.no", true)],
            cancel: 2,
        };
        let Some(answer) = self.show_card(ctx, t, &card) else { return };
        if let Some(d) = self.ui.data_graphic_edit.as_mut() {
            d.asking = None;
        }
        if answer < 2 && self.send_data_graphic_edit(answer == 0) && close {
            self.close_data_graphic_edit();
        }
    }

    /// What a press of the dialog does once the card is drawn: Cancel, OK and Apply, and the item dialog over this one for New Item and Edit Item.
    fn act_on_press(&mut self, press: Press, row: Option<usize>) {
        if press.cancel {
            self.close_data_graphic_edit();
        } else if press.ok || press.apply {
            self.press_ok_or_apply(press.ok);
        } else if press.new_item || press.edit_item {
            let index = if press.edit_item { row.map(|at| at.saturating_add(1)) } else { None };
            if let Err(e) = self.open_data_graphic_item_for_draft(index)
                && let Some(d) = self.ui.data_graphic_edit.as_mut()
            {
                d.error = Some(e.to_string());
            }
        }
    }
}

/// An arrow button of the toolbar.
fn arrow(ui: &mut Ui, t: &Tokens, name: &str, spoken: &str, up: bool, enabled: bool, seen: &mut Seen) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(30.0, 24.0), if enabled { Sense::click() } else { Sense::hover() });
    widgets::name_button(&resp, enabled, spoken);
    widgets::paint_button_bg(ui, rect, &resp, enabled, false, t, 3);
    let colour = if enabled { t.text } else { t.text_disabled };
    let (c, half, high) = (rect.center(), 5.0, 3.5);
    let points = if up {
        vec![pos2(c.x, c.y - high), pos2(c.x - half, c.y + high), pos2(c.x + half, c.y + high)]
    } else {
        vec![pos2(c.x, c.y + high), pos2(c.x - half, c.y - high), pos2(c.x + half, c.y - high)]
    };
    ui.painter().add(Shape::convex_polygon(points, colour, Stroke::NONE));
    seen.push((name.to_owned(), rect, enabled));
    resp.clicked() && enabled
}

/// The toolbar: New Item, Edit Item, Delete and the arrows.
fn toolbar(ui: &mut Ui, t: &Tokens, d: &DataGraphicEditDialog, seen: &mut Seen, press: &mut Press) {
    ui.horizontal(|ui| {
        let row = d.row.is_some_and(|at| at < d.draft.items.len());
        press.new_item |= button(ui, "dgedit.new_item", "New Item...", d.draft.items.len() < MAX_ITEMS, seen);
        press.edit_item |= button(ui, "dgedit.edit_item", "Edit Item...", row, seen);
        press.delete |= button(ui, "dgedit.delete", "Delete", row, seen);
        press.up |= arrow(ui, t, "dgedit.up", "Move Up", true, d.can_up(), seen);
        press.down |= arrow(ui, t, "dgedit.down", "Move Down", false, d.can_down(), seen);
    });
}

/// The column captions of the table.
fn table_header(ui: &mut Ui, t: &Tokens, widths: (f32, f32, f32)) {
    let (rect, _) = ui.allocate_exact_size(vec2(widths.0 + widths.1 + widths.2, 20.0), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(2), t.panel_header_fill);
    let mut left = rect.left() + 6.0;
    for (caption, wide) in [("Data Field", widths.0), ("Displayed as", widths.1), ("Position", widths.2)] {
        ui.painter().text(pos2(left, rect.center().y), egui::Align2::LEFT_CENTER, caption, theme::font(size::GROUP), t.text_dim);
        left += wide;
    }
}

/// The table of items: a row for each, the row last used marked, a double click on a row asking for Edit Item.
fn table(ui: &mut Ui, t: &Tokens, d: &mut DataGraphicEditDialog, width: f32, seen: &mut Seen, press: &mut Press) {
    let widths = ((width * 0.44).floor(), (width * 0.24).floor(), width - (width * 0.44).floor() - (width * 0.24).floor());
    table_header(ui, t, widths);
    let shown_rows = d.draft.items.len().clamp(3, TABLE_ROWS);
    let height = shown_rows as f32 * ROW;
    // The table takes its height at once: left to the room the card had the frame before, a card whose table grows would grow over several frames.
    let scroll = egui::ScrollArea::vertical().id_salt("data_graphic_edit_rows").min_scrolled_height(height).max_height(height);
    scroll.auto_shrink([false, false]).show(ui, |ui| {
        if d.draft.items.is_empty() {
            ui.add_space(4.0);
            ui.label(label_text("This data graphic has no item. New Item adds one.", t));
        }
        let fields = Arc::clone(&d.fields);
        for n in 0..d.draft.items.len() {
            let Some(item) = d.draft.items.get(n).cloned() else { break };
            let (rect, resp) = ui.allocate_exact_size(vec2(widths.0 + widths.1 + widths.2, ROW), Sense::click());
            let on = d.row == Some(n);
            if on {
                ui.painter().rect_filled(rect, CornerRadius::same(2), t.accent_soft);
            }
            ui.painter().rect_stroke(rect, CornerRadius::same(2), Stroke::new(1.0, t.separator), StrokeKind::Inside);
            seen.push((format!("dgedit.row.{n}"), rect, true));
            let cell = |from: f32, wide: f32| Rect::from_min_size(pos2(rect.left() + from, rect.top() + 1.0), vec2(wide, ROW - 2.0));
            // The list of the Data Field column.
            let element = format!("dgedit.row.{n}.field");
            let mut entries: Vec<(String, String, bool)> =
                fields.iter().enumerate().map(|(k, f)| (format!("{element}.{k}"), f.label.clone(), braced(&f.label) == item.field)).collect();
            if !fields.iter().any(|f| braced(&f.label) == item.field) {
                entries.insert(0, (format!("{element}.own"), field_caption(&item.field).to_owned(), true));
            }
            let held = shown(field_caption(&item.field), 40);
            let mut inside = ui.new_child(UiBuilder::new().max_rect(cell(2.0, widths.0 - 4.0)));
            if let Some(k) = list(&mut inside, &element, "Data Field", &held, &entries, widths.0 - 14.0, seen) {
                // An entry that is the item's own formula keeps it; any other is a field of the page.
                let own = entries.get(k).is_some_and(|(e, _, _)| e.ends_with(".own"));
                let label = entries.get(k).map(|(_, caption, _)| caption.clone());
                if let (false, Some(label), Some(slot)) = (own, label, d.draft.items.get_mut(n)) {
                    retarget(slot, &braced(&label), &fields);
                }
                d.row = Some(n);
                d.error = None;
            }
            for (from, wide, text) in [
                (widths.0, widths.1, item.kind.caption().to_owned()),
                (widths.0 + widths.1, widths.2, DataGraphicEditDialog::position_caption(&item)),
            ] {
                let at = cell(from + 6.0, wide - 8.0);
                ui.painter().with_clip_rect(at).text(
                    pos2(at.left(), at.center().y),
                    egui::Align2::LEFT_CENTER,
                    text,
                    theme::font(size::LABEL),
                    t.text,
                );
            }
            if resp.clicked() || resp.double_clicked() {
                d.row = Some(n);
            }
            if resp.double_clicked() {
                press.edit_item = true;
            }
        }
    });
}

/// Default position: Horizontal and Vertical.
fn default_position(ui: &mut Ui, t: &Tokens, d: &mut DataGraphicEditDialog, seen: &mut Seen) {
    heading(ui, t, "Default position");
    let position = d.draft.default_position;
    captioned(ui, t, "Horizontal", |ui| {
        let entries: Vec<(String, String, bool)> =
            Horizontal::ALL.iter().map(|h| (format!("dgedit.horizontal.{}", h.word()), h.caption().to_owned(), *h == position.horizontal)).collect();
        if let Some(chosen) =
            list(ui, "dgedit.horizontal", "Horizontal", position.horizontal.caption(), &entries, 160.0, seen).and_then(|n| Horizontal::ALL.get(n))
        {
            d.draft.default_position.horizontal = *chosen;
            d.error = None;
        }
    });
    captioned(ui, t, "Vertical", |ui| {
        let entries: Vec<(String, String, bool)> =
            Vertical::ALL.iter().map(|v| (format!("dgedit.vertical.{}", v.word()), v.caption().to_owned(), *v == position.vertical)).collect();
        if let Some(chosen) =
            list(ui, "dgedit.vertical", "Vertical", position.vertical.caption(), &entries, 160.0, seen).and_then(|n| Vertical::ALL.get(n))
        {
            d.draft.default_position.vertical = *chosen;
            d.error = None;
        }
    });
}

/// Display options: the two boxes.
fn options(ui: &mut Ui, t: &Tokens, d: &mut DataGraphicEditDialog, seen: &mut Seen) {
    heading(ui, t, "Display options");
    let border = ui.checkbox(&mut d.draft.show_border, label_text("Show border around items at default position", t));
    seen.push(("dgedit.border".to_owned(), border.rect, true));
    let hide = ui.checkbox(&mut d.draft.hides_text, label_text("Hide shape text when data graphic is applied", t));
    seen.push(("dgedit.hide_text".to_owned(), hide.rect, true));
    if border.changed() || hide.changed() {
        d.error = None;
    }
}

/// Apply changes to: the two radio buttons (Edit Data Graphic only).
fn scope(ui: &mut Ui, t: &Tokens, d: &mut DataGraphicEditDialog, seen: &mut Seen) {
    if d.name.is_none() {
        return;
    }
    heading(ui, t, "Apply changes to");
    let enabled = d.scope_enabled();
    let all = ui.radio(d.scope == Scope::All, label_text("All shapes with this data graphic", t));
    seen.push(("dgedit.scope.all".to_owned(), all.rect, true));
    let only = ui.add_enabled(enabled, egui::RadioButton::new(d.scope == Scope::Selected, label_text("Only selected shapes", t)));
    seen.push(("dgedit.scope.selected".to_owned(), only.rect, enabled));
    if all.clicked() {
        d.scope = Scope::All;
    }
    if only.clicked() && enabled {
        d.scope = Scope::Selected;
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/features/data/graphic_edit/tests.rs"]
mod tests;
