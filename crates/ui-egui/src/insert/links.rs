//! Insert, Links, Link: the Hyperlinks dialog, and following a link.
//!
//! The dialog lists the links of the shapes selected with their Address, Sub-address and Description, and works on a draft. For one shape OK
//! sends one `hyperlink.set` with the whole list, and for several one `hyperlink.add` of the rows typed, each one undo step,
//! "Insert Hyperlinks"; a refusal is said in the dialog, which stays open. Browse... beside the Sub-address opens the Hyperlink picker
//! (`link_target.rs`), and beside the Address a menu whose Local File... writes the path chosen and opens nothing. A Ctrl+click on a shape with
//! links, with nothing selected, follows the default link, else the first that is not hidden: a link of this drawing shows its page, and a web,
//! FTP or mail address goes to the system for a person's click only (`files/link_open.rs`).
//! `docs/commands/clipboard.md`, "Links" and "The Insert tab in the window", gives the rules.

mod dialog_phases;
mod links_dialog;
mod row;

pub(crate) use links_dialog::LinksDialog;

pub(crate) use row::Row;

use std::path::PathBuf;

use dialog_phases::{links_error_and_buttons, links_fields, links_heading, links_keys_after, links_keys_before, links_list};

use diacraft_engine::snap::bounds_of;
use diacraft_engine::{Result, undo_label};
use egui::{Context, CornerRadius, Id, RichText, Sense, Stroke, StrokeKind, TextEdit, Ui, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::commands::bad;
use crate::features::data::file::chooser_closed;
use crate::files::chooser::{self, Answer};
use crate::files::file_dialog::FileDialog;
use crate::insert::link_target::zoom_of;
use crate::window::theme::{self, Tokens, size};

/// The height of a row of a list, in points.
pub(crate) const ROW_H: f32 = 24.0;

/// The most characters each box takes (the engine's own cap).
pub(crate) const MAX_CHARS: usize = 4_096;

/// The width of a Browse... button beside a box, in points.
const BROWSE_W: f32 = 84.0;

/// Whether the Address menu's **Internet Address...** is built. **Provisional**: what it opens has not been read, so it is listed greyed.
const INTERNET_ADDRESS_BUILT: bool = false;

/// Whether the box **Use relative path for hyperlink** is live on a drawing that has a file. **Provisional**: what the reference app writes ticked and clear there has not
/// been read, so it is greyed there too. On a drawing never saved it is greyed, as observed.
const RELATIVE_PATH_ON_A_SAVED_DRAWING: bool = false;

/// What a press in the dialog chose, taken after the card is drawn.
#[derive(Default)]
struct Pressed {
    ok: bool,
    cancel: bool,
    new: bool,
    delete: bool,
    default: bool,
    /// Sub-address's Browse..., which opens the Hyperlink picker.
    browse_place: bool,
    /// Local File... of the Address's Browse... menu.
    local_file: bool,
}

impl DiacraftApp {
    /// The dialog's state for the window state and the tests: `null` when it is closed, else the shape, the rows and the one chosen.
    pub(crate) fn links_state(&self) -> Value {
        let Some(d) = &self.ui.insert.links else { return Value::Null };
        json!({
            "id": d.ids.first(),
            "ids": d.ids,
            "adding": d.adding(),
            "page": d.page,
            "selected": d.selected,
            "error": d.error,
            "target": d.target.as_ref().map(|p| p.state(&d.pages)),
            "rows": d.rows.iter().map(|r| json!({
                "name": r.name,
                "description": r.description,
                "address": r.address,
                "sub_address": r.sub_address,
                "extra_info": r.extra_info,
                "default": r.default,
            })).collect::<Vec<_>>(),
        })
    }

    /// The one shape selected, with the page it is on: what Field, Symbol and Define Shape Data work on.
    pub(crate) fn one_shape_selected(&self) -> Option<(u32, u32)> {
        match self.shapes_selected()? {
            (page, ids) if ids.len() == 1 => ids.first().map(|id| (page, *id)),
            _ => None,
        }
    }

    /// The shapes selected, one or more, with the page they are on: what Link works on.
    pub(crate) fn shapes_selected(&self) -> Option<(u32, Vec<u32>)> {
        let doc = self.session().document()?;
        let chosen = self.ui.page.filter(|p| doc.page(*p).is_some());
        let page = chosen.or_else(|| crate::window::page_tabs::tab_order(doc).first().map(|(id, _)| *id))?;
        let ids = self.ui.edit.selection();
        (!ids.is_empty()).then(|| (page, ids.to_vec()))
    }

    /// Whether Link can run now, and if not why: one shape or more selected (several).
    pub(crate) fn links_enabled(&self) -> std::result::Result<(), String> {
        self.command_enabled("hyperlink.set")?;
        match self.shapes_selected() {
            None => Err("select one shape or more to give them a hyperlink".to_owned()),
            Some((_, ids)) if ids.len() > 1 => self.command_enabled("hyperlink.add"),
            Some(_) => Ok(()),
        }
    }

    /// Opens the dialog for the shapes selected: for one, its links are asked of the engine (`hyperlink.list`); for several, the dialog starts on one new row.
    /// An open dialog stays as it is.
    pub(crate) fn open_links(&mut self) -> Result<()> {
        const ID: &str = "window.hyperlinks";
        if self.ui.insert.links.is_some() {
            return Ok(());
        }
        let (page, ids) = self.shapes_selected().ok_or_else(|| bad(ID, "select one shape or more to give them a hyperlink"))?;
        // A text box that is open ends first: what was typed is kept.
        self.commit_pending_text();
        // The pages to link to, in the order they are numbered, as the tabs show them.
        let pages: Vec<String> = self.session().document().map(|doc| doc.numbered_pages().map(|p| p.name.to_string()).collect()).unwrap_or_default();
        let id = match ids.as_slice() {
            [only] => *only,
            _ => {
                self.ui.insert.links = Some(LinksDialog::new(page, ids, vec![Row::made()], pages));
                return Ok(());
            }
        };
        let answer = self.execute("hyperlink.list", &json!({"id": id, "page": page}))?;
        let text = |l: &Value, key: &str| l.get(key).and_then(Value::as_str).unwrap_or("").to_owned();
        let rows: Vec<Row> = answer
            .get("links")
            .and_then(Value::as_array)
            .map(|list| {
                list.iter()
                    .map(|l| Row {
                        name: l.get("name").and_then(Value::as_str).map(str::to_owned),
                        description: text(l, "description"),
                        address: text(l, "address"),
                        sub_address: text(l, "sub_address"),
                        extra_info: text(l, "extra_info"),
                        extra_info_changed: false,
                        default: l.get("default").and_then(Value::as_bool).unwrap_or(false),
                    })
                    .collect()
            })
            .unwrap_or_default();
        // A shape with no link starts with one empty row, so that the boxes are there to type in.
        let rows = if rows.is_empty() { vec![Row::made()] } else { rows };
        self.ui.insert.links = Some(LinksDialog::new(page, ids, rows, pages));
        Ok(())
    }

    pub(crate) fn close_links(&mut self) {
        self.ui.insert.links = None;
    }

    /// OK: one `hyperlink.set` with the draft for one shape, one `hyperlink.add` with its rows for several, and the dialog closes; a refusal is said in the dialog, which stays.
    /// Several shapes and no row that goes anywhere send nothing.
    fn apply_links(&mut self) {
        let Some(dialog) = self.ui.insert.links.clone() else { return };
        let links = dialog.links();
        let sent = match dialog.ids.as_slice() {
            // The dialog's OK names its step as the reference app does, whichever way it sends it.
            [id] => self.execute("hyperlink.set", &json!({"id": id, "page": dialog.page, "links": links, "label": undo_label::INSERT_HYPERLINKS})),
            _ if links.is_empty() => Ok(Value::Null),
            ids => self.execute("hyperlink.add", &json!({"ids": ids, "page": dialog.page, "links": links})),
        };
        match sent {
            Ok(answer) => {
                self.close_links();
                if let Some(words) = skipped_words(&answer) {
                    self.set_notice(&words);
                }
            }
            Err(e) => {
                if let Some(open) = self.ui.insert.links.as_mut() {
                    open.error = Some(e.to_string());
                }
            }
        }
    }

    pub(crate) fn links_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut dialog) = self.ui.insert.links.take() else { return };
        let screen = ctx.content_rect();
        let width = (screen.width() - 60.0).clamp(300.0, 560.0);
        let mut pressed = Pressed::default();
        let (own_keys, waiting) = links_keys_before(ctx, &dialog, &mut pressed);
        let local_file_live = self.can_pick_link_file();
        let relative_live = relative_path_live(self.session().path().is_some());
        let mut seen: Vec<(String, egui::Rect, bool)> = Vec::new();
        let modal = egui::Modal::new(Id::unique("hyperlinks_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            ui.label(RichText::new("Hyperlinks").font(theme::font(size::TAB + 1.0)).color(t.text));
            ui.add_space(8.0);
            links_heading(ui, &t, &dialog, &mut seen);
            ui.add_enabled_ui(!waiting, |ui| {
                links_list(ui, &t, &mut dialog, &mut seen, &mut pressed);
                ui.add_space(8.0);
                links_fields(ui, &t, &mut dialog, &mut seen, &mut pressed, local_file_live, relative_live);
            });
            links_error_and_buttons(ui, &t, &dialog, &mut seen, waiting, &mut pressed);
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        self.links_note_seen(seen);
        links_keys_after(ctx, own_keys, &mut pressed);
        self.links_apply_pressed(&mut dialog, &pressed, local_file_live);
        self.links_finish(dialog, pressed);
        // The Hyperlink picker is drawn last, over the dialog that holds it.
        self.link_target_dialog(ctx, t);
    }

    /// Whether Local File... can show the file picker now: the desktop version has one and the browser version has no path to give, and no other file dialog is open.
    pub(crate) fn can_pick_link_file(&self) -> bool {
        self.ui.insert.link_picker.is_some() && !self.has_file_host() && self.file_dialog().is_none()
    }

    /// Whether the picker of the file a link points at is asked for or on the screen. **A caller that waits for a chosen file waits on this.**
    pub fn link_file_dialog_open(&self) -> bool {
        self.ui.insert.want_link_file || self.ui.insert.link_pick.is_some()
    }

    /// Starts the file picker Local File... asked for and takes its answer when it has come. Runs before every frame.
    pub(crate) fn advance_link_file(&mut self, ctx: &Context) {
        if std::mem::take(&mut self.ui.insert.want_link_file) {
            self.start_link_file_picker(ctx);
        }
        let Some(answer) = chooser::answered(&mut self.ui.insert.link_pick, ctx) else { return };
        match answer {
            Answer::Chosen(path) => self.take_link_file(Some(path)),
            Answer::Nothing => self.take_link_file(None),
            Answer::Failed => {
                self.take_link_file(None);
                self.set_notice(chooser_closed());
            }
        }
        ctx.request_repaint();
    }

    /// Shows the file picker on a thread of its own.
    fn start_link_file_picker(&mut self, ctx: &Context) {
        let Some(picker) = self.ui.insert.link_picker.clone() else {
            self.take_link_file(None);
            return;
        };
        match self.start_chooser(ctx, FileDialog::LinkFile, "diacraft-link-file-dialog", move || picker()) {
            Ok(chooser) => self.ui.insert.link_pick = Some(chooser),
            Err(words) => {
                self.take_link_file(None);
                self.set_notice(&words);
            }
        }
    }

    /// Writes the path of the file chosen into the Address of the row that asked for it, and opens nothing. A cancelled picker, or a dialog closed meanwhile, changes nothing. A path the
    /// cell cannot hold is said in the dialog.
    fn take_link_file(&mut self, chosen: Option<PathBuf>) {
        let Some(dialog) = self.ui.insert.links.as_mut() else { return };
        let Some(at) = dialog.awaiting_file.take() else { return };
        let Some(path) = chosen else { return };
        match path.to_str() {
            Some(text) if text.chars().count() <= MAX_CHARS => {
                if let Some(row) = dialog.rows.get_mut(at) {
                    row.address = text.to_owned();
                    dialog.error = None;
                }
            }
            Some(_) => dialog.error = Some(format!("The path of the file is longer than {MAX_CHARS} characters, and a link cannot hold it.")),
            None => dialog.error = Some("The name of the file is not text, and a link cannot hold it.".to_owned()),
        }
    }

    /// Follows the first link of shape `id` on a page the way a Ctrl+click does. → whether the shape had a link: `false` leaves the click to what it did before (the shape joins the selection).
    /// A link that is refused (a file, another program) is the notice, in the engine's words, and is still a link: the click did what it could.
    pub(crate) fn follow_link_of(&mut self, page: u32, id: u32) -> bool {
        let has = self
            .execute("hyperlink.list", &json!({"id": id, "page": page}))
            .ok()
            .and_then(|a| a.get("links").and_then(Value::as_array).map(|l| !l.is_empty()))
            .unwrap_or(false);
        if !has {
            return false;
        }
        match self.execute("hyperlink.follow", &json!({"id": id, "page": page})) {
            Ok(go) => self.go_to_link(&go),
            Err(e) => self.set_notice(&e.to_string()),
        }
        true
    }

    /// Follows the link `name` of shape `id`, as the row of its name in the shape's right-click menu does: a click's follow.
    pub(crate) fn follow_named_link(&mut self, page: u32, id: u32, name: &str) {
        match self.execute("hyperlink.follow", &json!({"id": id, "page": page, "link": name})) {
            Ok(go) => self.go_to_link(&go),
            Err(e) => self.set_notice(&e.to_string()),
        }
    }

    /// Does what a click on a link does with what the engine said of it (`hyperlink.follow`'s answer): shows the page or the shape of this drawing, or has the next frame hand the address to the
    /// system. A click a program sent opens no address and says so.
    pub(crate) fn go_to_link(&mut self, go: &Value) {
        let kind = go.get("kind").and_then(Value::as_str).unwrap_or("");
        let target_page = go.get("target_page").and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok());
        match (kind, target_page) {
            ("page", Some(page)) => match self.execute("page.select", &json!({"id": page})) {
                Ok(_) => {
                    self.show_at_links_zoom(go, page, None);
                    // A shape's name that the page does not hold (R24 (a)).
                    if let Some(note) = go.get("note").and_then(Value::as_str) {
                        self.set_notice(&crate::insert::picture::capitalised(note));
                    }
                }
                Err(e) => self.set_notice(&e.to_string()),
            },
            ("shape", Some(page)) => match self.execute("page.select", &json!({"id": page})) {
                Ok(_) => {
                    let shape = go.get("target_shape").and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok());
                    if let Some(shape) = shape {
                        self.select(&[shape]);
                    }
                    self.show_at_links_zoom(go, page, shape);
                }
                Err(e) => self.set_notice(&e.to_string()),
            },
            ("web" | "mail", _) => {
                if let Some(url) = go.get("url").and_then(Value::as_str) {
                    if self.automated() {
                        self.refuse_programs_click(url);
                    } else {
                        self.ui.insert.open_url = Some(url.to_owned());
                    }
                }
            }
            _ => self.set_notice("The link goes nowhere DiaCraft follows."),
        }
    }

    /// A link of this drawing whose `ExtraInfo` is a zoom (R24 (b)) shows its page, which is on view, at that zoom, with the shape it names, if any, in the middle of the view. Any other
    /// `ExtraInfo` leaves the view as it was.
    fn show_at_links_zoom(&mut self, go: &Value, page: u32, shape: Option<u32>) {
        let Some(percent) = go.get("extra_info").and_then(Value::as_str).and_then(zoom_of) else { return };
        let shape_box = shape.and_then(|id| bounds_of(self.session().document()?, page, &[id]));
        self.zoom_to(f64::from(percent) / 100.0, None);
        if let Some(b) = shape_box {
            let middle = (f64::midpoint(b.rect.x0, b.rect.x1), f64::midpoint(b.rect.y0, b.rect.y1));
            self.with_view(|view, _| view.centre_on(middle));
        }
    }

    /// The `window.followLink {id}` command, and refuses in words for a shape with none: a link of this drawing is followed as a click follows it; a web, FTP or mail address is **answered and not
    /// opened**, with `opened: false` and a `note` that says only a person's click opens one. A program started with `--automation-open-links` has it opened under the same rules (`opened: true`: it
    /// passed the last check and was handed to the system; a browser that could not be started is then said in the status bar).
    pub(crate) fn command_follow_link(&mut self, id: u32) -> Result<Value> {
        const ID: &str = "window.followLink";
        let page = self.current_page().ok_or_else(|| bad(ID, "no document open"))?;
        let mut go = self.execute("hyperlink.follow", &json!({"id": id, "page": page}))?;
        let address = go.get("url").and_then(Value::as_str).map(str::to_owned);
        let Some(url) = address else {
            self.go_to_link(&go);
            return Ok(go);
        };
        let refused = if self.automation_open_links {
            // One address waits at a time: a second in the same frame would take the first one's place.
            match self.can_open_address(&url) {
                Ok(()) if self.ui.insert.open_url.is_some() => Some("another address is still being opened: try again when it has opened".to_owned()),
                Ok(()) => None,
                Err(why) => Some(why),
            }
        } else {
            Some(
                "this call opened nothing: only a person's click opens an address, unless DiaCraft was started with --automation-open-links"
                    .to_owned(),
            )
        };
        if let Some(map) = go.as_object_mut() {
            map.insert("opened".to_owned(), json!(refused.is_none()));
            if let Some(note) = &refused {
                map.insert("note".to_owned(), json!(note));
            }
        }
        match refused {
            None => self.ui.insert.open_url = Some(url),
            Some(why) if self.automation_open_links => self.set_notice(&format!("The address was not opened: {why}.")),
            Some(_) => {}
        }
        Ok(go)
    }
}

/// Whether the box **Use relative path for hyperlink** can be ticked, for a drawing that has a file or not.
fn relative_path_live(saved: bool) -> bool {
    saved && RELATIVE_PATH_ON_A_SAVED_DRAWING
}

/// The notice an add gives when it passed over shapes (`hyperlink.add`'s `skipped`): how many, on locked layers. `None` when it passed over none.
fn skipped_words(answer: &Value) -> Option<String> {
    let skipped = answer.get("skipped").and_then(Value::as_array).map_or(0, Vec::len);
    if skipped == 0 {
        return None;
    }
    let linked = answer.get("ids").and_then(Value::as_array).map_or(0, Vec::len);
    let shapes = |n: usize| if n == 1 { format!("{n} shape") } else { format!("{n} shapes") };
    let (on, was) = if skipped == 1 { ("a locked layer", "was") } else { ("locked layers", "were") };
    Some(format!("Hyperlinks added to {}; {} on {on} {was} skipped.", shapes(linked), shapes(skipped)))
}

pub(crate) fn heading(ui: &mut Ui, t: &Tokens, words: &str) {
    ui.label(RichText::new(words).font(theme::font(size::LABEL)).color(t.text_dim));
    ui.add_space(2.0);
}

/// A selectable row of a list, as wide as the list. → whether it was pressed. A caption wider than the row is cut at its edge.
pub(crate) fn list_row(ui: &mut Ui, t: &Tokens, label: &str, on: bool, key: String, seen: &mut Vec<(String, egui::Rect, bool)>) -> bool {
    // An overlay's rows sense the drag as well as the click, so that a press on one never reaches the drawing under the dialog.
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width().max(60.0), ROW_H), Sense::click_and_drag());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::ListItem, true, on, label));
    let painter = ui.painter_at(rect);
    if on {
        painter.rect_filled(rect, CornerRadius::same(3), t.accent_soft);
    } else if resp.hovered() {
        painter.rect_filled(rect, CornerRadius::same(3), t.hover);
    }
    if resp.has_focus() {
        painter.rect_stroke(rect.shrink(0.5), CornerRadius::same(3), Stroke::new(1.0, t.accent), StrokeKind::Inside);
    }
    painter.text(egui::pos2(rect.left() + 8.0, rect.center().y), egui::Align2::LEFT_CENTER, label, theme::font(size::LABEL), t.text);
    seen.push((key, rect, true));
    resp.clicked()
}

/// A labelled single-line box with a **Browse...** button beside it, as wide as the dialog. The box is noted under `key` and the button under `key.browse`. → the button.
fn edit_with_browse(
    ui: &mut Ui,
    t: &Tokens,
    label: &str,
    text: &mut String,
    key: &str,
    seen: &mut Vec<(String, egui::Rect, bool)>,
) -> egui::Response {
    heading(ui, t, label);
    let browse = ui
        .horizontal(|ui| {
            let width = (ui.available_width() - BROWSE_W - ui.spacing().item_spacing.x).max(60.0);
            let out =
                TextEdit::singleline(text).font(theme::font(size::LABEL)).text_color(t.text).desired_width(width).char_limit(MAX_CHARS).show(ui);
            out.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, label));
            seen.push((key.to_owned(), out.response.rect, true));
            let b = ui.add(egui::Button::new(RichText::new("Browse...").font(theme::font(size::LABEL))).min_size(vec2(BROWSE_W, 22.0)));
            let b = b.accessible_name(format!("Browse for the {label}"));
            seen.push((format!("{key}.browse"), b.rect, true));
            b
        })
        .inner;
    ui.add_space(4.0);
    browse
}

/// The menu of the Address's Browse... button (R24 (c)): Internet Address... and Local File...
fn address_menu(t: &Tokens, button: &egui::Response, local_file_live: bool, pressed: &mut Pressed, seen: &mut Vec<(String, egui::Rect, bool)>) {
    egui::Popup::menu(button).close_behavior(egui::PopupCloseBehavior::CloseOnClick).show(|ui| {
        for (label, key, live) in [("Internet Address...", "internet", INTERNET_ADDRESS_BUILT), ("Local File...", "local", local_file_live)] {
            let item = ui.add_enabled(live, egui::Button::new(RichText::new(label).font(theme::font(size::LABEL)).color(t.text)));
            seen.push((format!("links.address.browse.{key}"), item.rect, live));
            if item.clicked() && key == "local" {
                pressed.local_file = true;
            }
        }
    });
}

/// The box **Use relative path for hyperlink** under the Address (R24 (c)). It is never ticked while it cannot be.
fn relative_path_box(ui: &mut Ui, t: &Tokens, live: bool, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let mut ticked = false;
    let words = RichText::new("Use relative path for hyperlink").font(theme::font(size::LABEL)).color(t.text);
    let check = ui.add_enabled(live, egui::Checkbox::new(&mut ticked, words));
    seen.push(("links.relative_path".to_owned(), check.rect, live));
    ui.add_space(4.0);
}

/// A labelled single-line box, as wide as the dialog. The box is noted under `key` for the tests and `ui.inspect`.
pub(crate) fn edit_row(ui: &mut Ui, t: &Tokens, label: &str, text: &mut String, key: &str, seen: &mut Vec<(String, egui::Rect, bool)>) {
    heading(ui, t, label);
    let out = TextEdit::singleline(text)
        .font(theme::font(size::LABEL))
        .text_color(t.text)
        .desired_width(ui.available_width())
        .char_limit(MAX_CHARS)
        .show(ui);
    out.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, label));
    seen.push((key.to_owned(), out.response.rect, true));
    ui.add_space(4.0);
}
