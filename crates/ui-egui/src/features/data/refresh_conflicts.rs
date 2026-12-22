//! The Refresh Conflicts pane and the Select Matching Row box: the shapes a refresh left in
//! conflict, a shape whose row is gone from the file (a deleted row) or whose row has the key of another row (a repeated row).
//!
//! `docs/commands/data.md` gives the list and the buttons. The pane opens by itself after a refresh that leaves some, unless the data
//! set says its no conflict window is on, and `window.pane {pane: "refresh_conflicts"}` opens it too. Delete Shape and Keep Shape act on the
//! deleted row selected; the All buttons act on every deleted row listed, and on no conflict the list leaves out; Automatically Link...
//! (`window.linkData`) needs a shape selected; Select Matching Row... (`window.selectMatchingRow`) links a repeated row's shape to the row
//! picked; Ignore All Conflicts unlinks every shape of a repeated row. Each is one or more `data.resolve`, one for each data set the All
//! buttons reach, which name the undo step: Keep says Delete Conflict. The pane reads `data.conflicts` again whenever the revision moves.

mod answer;
mod conflicts_state;
mod listed;

use answer::Answer;
pub(crate) use conflicts_state::ConflictsState;
use listed::Listed;

use std::collections::BTreeMap;

use diacraft_engine::{Result, shown};
use egui::{Context, Id, Key, Modifiers, RichText, Sense, Ui, pos2, vec2};
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::commands::{bad, flag, optional_whole};
use crate::dialogs::shape_data::words;
use crate::features::data::file::Seen;
use crate::features::data::refresh::id_of;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::{self, label_colour, paint_button_bg};

/// The height of a row of the list, in points.
const ROW_H: f32 = 24.0;
/// The most characters of a name or a row the pane repeats.
const NAME_CHARS: usize = 40;
const ROW_CHARS: usize = 60;
const MOST_ROWS: usize = 64;

/// What the pane says over a list, and when there is none.
const INTRO: &str = "These shapes were linked to rows the file no longer has, or to rows that can no longer be told apart.";
const NONE: &str = "No shape is in conflict.";

/// The box of Select Matching Row, while it is open.
#[derive(Clone, Debug)]
struct Matching {
    set: u32,
    page: u32,
    shape: u32,
    name: String,
    /// The rows it could be: the row's id and its values.
    rows: Vec<(u32, String)>,
    /// The line under the list when the shape could have more rows than the list shows.
    rows_line: Option<String>,
    chosen: Option<usize>,
    error: Option<String>,
}

/// What a press of the pane asks for.
#[derive(Clone, Copy)]
enum Act {
    Delete,
    DeleteAll,
    Keep,
    KeepAll,
    Link,
    Match,
    Ignore,
}

impl DiacraftApp {
    /// Reads `data.conflicts` again if the window's generation or the drawing's revision has changed since.
    fn read_conflicts(&mut self) {
        let at = (self.ui.generation, self.session.revision());
        if self.ui.refresh.conflicts.read_at == Some(at) {
            return;
        }
        let answer = match self.session.execute("data.conflicts", &json!({})) {
            Ok(answer) => Answer::of(&answer),
            // No data set: nothing is in conflict.
            Err(_) => Answer::default(),
        };
        let state = &mut self.ui.refresh.conflicts;
        if state.selected.is_some_and(|key| !answer.listed.iter().any(|l| l.key() == key)) {
            state.selected = None;
        }
        state.listed = answer.listed;
        state.left_out = answer.left_out;
        state.conflict_count = answer.conflict_count;
        state.line = answer.line;
        state.read_at = Some(at);
    }

    /// After a refresh that left conflicts in a data set that does not turn the pane off, the pane opens.
    pub(crate) fn show_conflicts_after_refresh(&mut self) {
        let any = self
            .session
            .document()
            .is_some_and(|doc| doc.data_sets.iter().any(|set| !set.conflicts().is_empty() && !set.settings().no_conflict_window));
        if any {
            // The pane is a convenience: a refusal leaves the refresh as it is.
            let _ = self.execute("window.pane", &json!({"pane": "refresh_conflicts", "shown": true}));
        }
    }

    /// What the window says of the pane and of Select Matching Row for the tests and the control channel.
    pub(crate) fn refresh_conflicts_state(&self) -> Value {
        let c = &self.ui.refresh.conflicts;
        let listed: Vec<Value> = c
            .listed
            .iter()
            .map(|l| {
                json!({
                    "set": l.set, "setName": l.set_name, "page": l.page, "pageName": l.page_name, "shape": l.shape, "shapeName": l.shape_name,
                    "line": l.line(), "kind": if l.repeated { "repeated_row" } else { "deleted_row" }, "rows": l.rows,
                })
            })
            .collect();
        let matching = c.matching.as_ref().map(|m| {
            json!({
                "set": m.set, "page": m.page, "shape": m.shape, "rows": m.rows.iter().map(|(id, _)| id).collect::<Vec<_>>(),
                "rowsLine": m.rows_line, "chosen": m.chosen.and_then(|n| m.rows.get(n)).map(|(id, _)| id), "error": m.error,
            })
        });
        json!({
            "listed": listed, "leftOut": c.left_out, "conflictCount": c.conflict_count, "line": c.line,
            "selected": c.selected, "matching": matching, "said": c.said,
        })
    }

    /// Whether Select Matching Row can run: the drawing holds a data set.
    pub(crate) fn select_matching_row_enabled(&self) -> std::result::Result<(), String> {
        self.command_enabled("data.resolve")
    }

    /// `window.selectMatchingRow {set?, shape?, page?, close?}`: opens the box for a shape in conflict because its row has the key of another: the one named, else the one selected in the
    /// pane, else the first.
    pub(crate) fn select_matching_row_command(&mut self, p: &Map<String, Value>) -> Result<()> {
        const ID: &str = "window.selectMatchingRow";
        if flag(ID, p, "close")?.unwrap_or(false) {
            self.ui.refresh.conflicts.matching = None;
            return Ok(());
        }
        let (set, shape, page) = (optional_whole(ID, p, "set")?, optional_whole(ID, p, "shape")?, optional_whole(ID, p, "page")?);
        if self.ui.refresh.conflicts.matching.is_some() {
            return Ok(());
        }
        self.read_conflicts();
        let named = set.is_some() || shape.is_some() || page.is_some();
        let selected = self.ui.refresh.conflicts.selected;
        let found = self
            .ui
            .refresh
            .conflicts
            .listed
            .iter()
            .find(|l| {
                l.repeated
                    && if named {
                        set.is_none_or(|s| s == l.set) && shape.is_none_or(|s| s == l.shape) && page.is_none_or(|p| p == l.page)
                    } else {
                        selected.is_none_or(|key| key == l.key())
                    }
            })
            .or_else(|| self.ui.refresh.conflicts.listed.iter().find(|l| l.repeated && !named))
            .cloned()
            .ok_or_else(|| bad(ID, "no shape is in conflict for a row that cannot be told from another"))?;
        let mut rows = Vec::new();
        if let Ok(answer) = self.session.execute("data.rows", &json!({"set": found.set})) {
            let listed = answer.get("rows").and_then(Value::as_array).cloned().unwrap_or_default();
            for id in found.rows.iter().take(MOST_ROWS) {
                let values = listed
                    .iter()
                    .find(|r| id_of(r, "id") == Some(*id))
                    .and_then(|r| r.get("values"))
                    .and_then(Value::as_array)
                    .map(|v| v.iter().map(|x| x.as_str().unwrap_or_default()).collect::<Vec<_>>().join(", "))
                    .unwrap_or_default();
                rows.push((*id, shown(&values, ROW_CHARS)));
            }
        }
        if rows.is_empty() {
            rows = found.rows.iter().take(MOST_ROWS).map(|id| (*id, String::new())).collect();
        }
        let line = rows_line(rows.len(), found.rows.len().saturating_add(found.rows_left_out));
        self.ui.refresh.conflicts.matching = Some(Matching {
            set: found.set,
            page: found.page,
            shape: found.shape,
            name: found.shape_name,
            rows,
            rows_line: line,
            chosen: None,
            error: None,
        });
        Ok(())
    }

    // ---------------------------------------------------------------------------------------------------------- the pane

    /// The body of the Refresh Conflicts pane.
    pub(crate) fn refresh_conflicts_body(&mut self, ui: &mut Ui, t: &Tokens) {
        self.read_conflicts();
        let listed = self.ui.refresh.conflicts.listed.clone();
        let line = self.ui.refresh.conflicts.line.clone();
        let selected = self.ui.refresh.conflicts.selected;
        say(ui, t, if listed.is_empty() { NONE } else { INTRO });
        if let Some(line) = line {
            say_label(ui, t, &line);
        }
        ui.add_space(4.0);
        let mut pages: Vec<(u32, &str)> = Vec::new();
        for l in &listed {
            if !pages.iter().any(|(page, _)| *page == l.page) {
                pages.push((l.page, l.page_name.as_str()));
            }
        }
        let mut pick = None;
        for (page, name) in pages {
            let head = ui.add(egui::Label::new(RichText::new(name).font(theme::font_strong(size::LABEL)).color(t.text)).truncate());
            self.note(format!("pane.refresh_conflicts.page.{page}"), head.rect, true);
            for l in listed.iter().filter(|l| l.page == page) {
                let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::hover());
                let response = ui.interact(rect, ui.scope_id().with(("refresh_conflict", l.set, l.page, l.shape)), Sense::click());
                let on = selected == Some(l.key());
                widgets::name_toggle(&response, true, on, &l.line());
                paint_button_bg(ui, rect, &response, true, on, t, 3);
                let clip = ui.painter().with_clip_rect(rect.shrink2(vec2(4.0, 0.0)).intersect(ui.clip_rect()));
                clip.text(
                    pos2(rect.left() + 16.0, rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    l.line(),
                    theme::font(size::LABEL),
                    label_colour(t, true),
                );
                self.note(format!("pane.refresh_conflicts.row.{}.{}.{}", l.set, l.page, l.shape), rect, true);
                if response.clicked() {
                    pick = Some(l.key());
                }
            }
        }
        if let Some(key) = pick {
            self.ui.refresh.conflicts.selected = Some(key);
        }
        ui.add_space(8.0);
        let selected = pick.or(selected);
        let one = selected.and_then(|key| listed.iter().find(|l| l.key() == key)).cloned();
        let (deleted, repeated) = (listed.iter().any(|l| !l.repeated), listed.iter().any(|l| l.repeated));
        let linking = self.command_enabled("window.linkData").is_ok();
        let buttons = [
            ("Delete Shape", "delete", one.as_ref().is_some_and(|l| !l.repeated), Act::Delete),
            ("Delete All Listed Shapes", "delete_all", deleted, Act::DeleteAll),
            ("Keep Shape", "keep", one.as_ref().is_some_and(|l| !l.repeated), Act::Keep),
            ("Keep All Listed Shapes", "keep_all", deleted, Act::KeepAll),
            ("Automatically Link...", "autolink", one.is_some() && linking, Act::Link),
            ("Select Matching Row...", "match", one.as_ref().is_some_and(|l| l.repeated), Act::Match),
            ("Ignore All Conflicts", "ignore", repeated, Act::Ignore),
        ];
        let mut act = None;
        for (label, name, enabled, action) in buttons {
            let b = ui.add_enabled(
                enabled,
                egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(ui.available_width(), 26.0)),
            );
            self.note(format!("pane.refresh_conflicts.{name}"), b.rect, enabled);
            if b.clicked() {
                act = Some(action);
            }
        }
        if let Some(said) = self.ui.refresh.conflicts.said.clone() {
            ui.add_space(4.0);
            ui.add(egui::Label::new(RichText::new(said).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
        }
        if let Some(act) = act {
            self.conflict_press(act, one.as_ref());
        }
    }

    /// Does what a press of the pane asks for.
    fn conflict_press(&mut self, act: Act, one: Option<&Listed>) {
        self.ui.refresh.conflicts.said = None;
        match act {
            Act::Delete => self.resolve_listed("delete", one),
            Act::DeleteAll => self.resolve_listed("delete", None),
            Act::Keep => self.resolve_listed("keep", one),
            Act::KeepAll => self.resolve_listed("keep", None),
            Act::Ignore => self.resolve_listed("ignore_all", None),
            Act::Link => {
                if let Some(l) = one
                    && let Err(e) = self.execute("window.linkData", &json!({"set": l.set}))
                {
                    self.ui.refresh.conflicts.said = Some(words(&e));
                }
            }
            Act::Match => {
                if let Some(l) = one
                    && let Err(e) = self.execute("window.selectMatchingRow", &json!({"set": l.set, "page": l.page, "shape": l.shape}))
                {
                    self.ui.refresh.conflicts.said = Some(words(&e));
                }
            }
        }
    }

    /// `data.resolve` with `action` for the shape `one`, or once for each data set that has a conflict the action settles. Delete and Keep name the shapes of the list, so a conflict the
    /// pane left out stays. Says in the status bar how many shapes it settled.
    fn resolve_listed(&mut self, action: &str, one: Option<&Listed>) {
        let listed = self.ui.refresh.conflicts.listed.clone();
        let repeated = action == "ignore_all";
        let mut calls: Vec<Value> = Vec::new();
        match one {
            Some(l) => calls.push(json!({"set": l.set, "action": action, "shape": l.shape, "page": l.page})),
            None => {
                let mut sets: BTreeMap<u32, Vec<Value>> = BTreeMap::new();
                for l in listed.iter().filter(|l| l.repeated == repeated) {
                    sets.entry(l.set).or_default().push(json!({"page": l.page, "shape": l.shape}));
                }
                // Ignore All Conflicts is for every one of its data set, the list or not: its name says all.
                calls.extend(sets.into_iter().map(|(set, shapes)| {
                    if repeated { json!({"set": set, "action": action}) } else { json!({"set": set, "action": action, "shapes": shapes}) }
                }));
            }
        }
        let mut settled = 0_usize;
        for call in calls {
            match self.execute("data.resolve", &call) {
                Ok(answer) => settled += answer.get("resolved").and_then(Value::as_array).map_or(0, Vec::len),
                Err(e) => {
                    self.ui.refresh.conflicts.said = Some(words(&e));
                    break;
                }
            }
        }
        self.ui.refresh.conflicts.selected = None;
        if settled > 0 {
            let shapes = if settled == 1 { "1 shape".to_owned() } else { format!("{settled} shapes") };
            let did = match action {
                "delete" => "Deleted",
                "keep" => "Kept",
                _ => "Unlinked",
            };
            self.set_drawing_notice(&format!("{did} {shapes}."));
        }
    }

    // ---------------------------------------------------------------------------------------------------------- Select Matching Row

    /// The Select Matching Row box.
    pub(crate) fn matching_row_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut m) = self.ui.refresh.conflicts.matching.take() else { return };
        let screen = ctx.content_rect();
        let width = (screen.width() - 60.0).clamp(300.0, 460.0);
        let mut ok = false;
        let mut cancel = false;
        let mut seen = Seen::new();
        let modal = egui::Modal::new(Id::unique("select_matching_row_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            ui.add(egui::Label::new(RichText::new("Select Matching Row").font(theme::font(size::TAB + 1.0)).color(t.text)).wrap());
            ui.add_space(6.0);
            let words = format!("Choose the row that {} belongs to.", shown(&m.name, NAME_CHARS));
            ui.add(egui::Label::new(RichText::new(words).font(theme::font(size::LABEL)).color(t.text)).wrap());
            ui.add_space(4.0);
            egui::ScrollArea::vertical().id_salt("select_matching_row").max_height((screen.height() - 300.0).clamp(80.0, 240.0)).show(ui, |ui| {
                for (n, (id, values)) in m.rows.iter().enumerate() {
                    let line = if values.is_empty() { format!("Row {id}") } else { format!("Row {id}: {values}") };
                    let entry = ui.selectable_label(m.chosen == Some(n), RichText::new(line).font(theme::font(size::LABEL)));
                    seen.push((format!("selectrow.row.{n}"), entry.rect, true));
                    if entry.clicked() {
                        m.chosen = Some(n);
                        m.error = None;
                    }
                }
            });
            if let Some(line) = m.rows_line.as_deref() {
                ui.add_space(4.0);
                ui.add(egui::Label::new(RichText::new(line).font(theme::font(size::LABEL)).color(label_colour(&t, true))).wrap());
            }
            if let Some(error) = &m.error {
                ui.add_space(4.0);
                let said = ui.add(egui::Label::new(RichText::new(error.as_str()).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
                seen.push(("selectrow.error".to_owned(), said.rect, true));
            }
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                widgets::dialog_help(ui, "select_matching_row", None);
                let chosen = m.chosen.is_some();
                let b = ui.add_enabled(chosen, egui::Button::new(RichText::new("OK").font(theme::font(size::LABEL))).min_size(vec2(76.0, 26.0)));
                seen.push(("selectrow.ok".to_owned(), b.rect, chosen));
                ok = b.clicked();
                let b = ui.add(egui::Button::new(RichText::new("Cancel").font(theme::font(size::LABEL))).min_size(vec2(76.0, 26.0)));
                seen.push(("selectrow.cancel".to_owned(), b.rect, true));
                cancel = b.clicked();
            });
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        // The Automatic Link wizard is the only box that can stand over this one, and it is drawn after.
        let covered = self.ui.link_data.is_open();
        if !covered {
            if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
                cancel = true;
            } else if m.chosen.is_some() && ctx.memory(|mem| mem.focused().is_none()) && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter))
            {
                ok = true;
            }
        }
        if cancel {
            return;
        }
        if ok && let Some((row, _)) = m.chosen.and_then(|n| m.rows.get(n)).cloned() {
            let params = json!({"set": m.set, "action": "row", "shape": m.shape, "page": m.page, "row": row});
            match self.execute("data.resolve", &params) {
                Ok(_) => {
                    self.ui.refresh.conflicts.selected = None;
                    self.set_drawing_notice(&format!("Linked {} to row {row}.", shown(&m.name, NAME_CHARS)));
                    return;
                }
                Err(e) => m.error = Some(words(&e)),
            }
        }
        self.ui.refresh.conflicts.matching = Some(m);
    }
}

/// A whole number of an answer that may be left out.
fn count_of(value: Option<&Value>) -> usize {
    value.and_then(Value::as_u64).and_then(|n| usize::try_from(n).ok()).unwrap_or(0)
}

/// The line under Select Matching Row's list when the shape could have more rows than the list shows.
fn rows_line(listed: usize, could: usize) -> Option<String> {
    (could > listed).then(|| format!("Listed: {listed} of {could} rows."))
}

/// A line of words over the list.
fn say(ui: &mut Ui, t: &Tokens, words: &str) {
    ui.add(egui::Label::new(RichText::new(words).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
}

/// A line of words over the list in the pane's label colour.
fn say_label(ui: &mut Ui, t: &Tokens, words: &str) {
    ui.add(egui::Label::new(RichText::new(words).font(theme::font(size::LABEL)).color(label_colour(t, true))).wrap());
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/features/data/refresh_conflicts/tests.rs"]
mod tests;
