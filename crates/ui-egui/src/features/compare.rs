//! Compare Drawings in the window: the **Compare Drawings** button of the
//! Review tab, its dialog, the **Compare pane** and the marks over the page.
//!
//! `docs/commands/review.md` gives the rules: for the pane and the marks, for Save Results,
//! for the Org Chart tab's Compare, the same dialog. The dialog has Drawing to compare it with (a box and Browse), Compare type (this drawing
//! is the newer, the default, or the older), OK and Cancel. OK runs the engine's `drawing.compare` off the window's thread, on a copy of the
//! drawing, as an export is made. Every change of the drawing is the engine's and this window changes none: it sends `drawing.compare`,
//! `page.select` and the selection. What is only view state is not a command: the filters, the line chosen and the text in the dialog's box.

mod ask;
mod body_phases;
mod dialog_phases;

use ask::Ask;
use dialog_phases::{compare_browse, compare_cancel, compare_file_row, compare_keys, compare_message_and_buttons, compare_ok, compare_type};

use std::collections::HashSet;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use diacraft_engine::diff::{GROUPS, Group, group_of};
use diacraft_engine::{EngineError, guard};
use egui::{Context, CornerRadius, Id, Painter, Pos2, Rect, RichText, Sense, Shape, Stroke, StrokeKind, Ui, vec2};
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::commands::{flag, optional_text};
use crate::edit::Cx;
use crate::features::data::file::chooser_closed;
use crate::files::chooser::{self, Answer, Chooser};
use crate::files::export::{ExportPicker, run_in_working_copy};
use crate::files::file_dialog::FileDialog;
use crate::files::file_open::FilePicker;
use crate::host::file_host::Want;
use crate::panes::Pane;
use crate::window::theme::{self, Tokens, size};

/// The most items the pane lists: the engine's cap.
const MOST_ROWS: usize = diacraft_engine::diff::MOST_ITEMS;
/// The longest path the dialog's box takes, in bytes.
const PATH_MAX: usize = 4_096;

/// The Compare dialog while it is open.
#[derive(Clone, Debug)]
pub(crate) struct Dialog {
    /// Compare Organization Data: only the positions of an org chart.
    org: bool,
    /// The drawing to compare with, as typed.
    other: String,
    /// This drawing is the newer (the default).
    newer: bool,
    /// What the last OK said when it did not compare.
    message: Option<String>,
    /// The box takes the keyboard in the first frame.
    fresh: bool,
}

/// What a press in the Compare dialog chose, taken after the card is drawn.
#[derive(Default)]
struct Pressed {
    ok: bool,
    cancel: bool,
    browse: bool,
}

/// How a mark is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MarkStyle {
    /// A shape that changed.
    Changed,
    /// A shape only this drawing holds.
    OnlyHere,
    /// Where a shape stood that only the other drawing holds (dashed).
    OnlyThere,
}

/// The outline an item has on a page of this drawing: the page, the box in paper inches (left, bottom, right, top) and how it is drawn.
#[derive(Clone, Copy, Debug)]
struct Mark {
    page: u32,
    bbox: [f64; 4],
    style: MarkStyle,
}

/// One item of the answer, as the pane lists it.
#[derive(Clone, Debug)]
struct Row {
    words: String,
    kind: String,
    group: &'static str,
    page: Option<(u32, String)>,
    /// The shape in this drawing, for a line that has one.
    shape: Option<u32>,
    mark: Option<Mark>,
}

/// What a comparison found, as the pane shows it.
#[derive(Clone, Debug)]
pub(crate) struct Run {
    org: bool,
    other: String,
    newer: bool,
    this_name: String,
    other_name: String,
    total: u64,
    same: bool,
    cut: bool,
    /// How many changes of each group the walk found.
    groups: Vec<(&'static str, u64)>,
    notes: Vec<String>,
    rows: Arc<Vec<Row>>,
}

/// A comparison on its thread.
struct Job {
    rx: Receiver<Result<Value, EngineError>>,
    ask: Ask,
}

/// What the window keeps of Compare Drawings (not saved).
#[derive(Default)]
pub(crate) struct CompareUi {
    pub(crate) dialog: Option<Dialog>,
    pub(crate) run: Option<Run>,
    /// The groups of the pane's filters that are switched off.
    hidden: HashSet<&'static str>,
    /// The line chosen.
    chosen: Option<usize>,
    /// A comparison a command asked for, which the next frame starts.
    pending: Option<Ask>,
    job: Option<Job>,
    /// The words of the last comparison that did not finish.
    refusal: Option<String>,
    /// The chooser of the other drawing, and of the results file: the desktop app's native dialogs.
    picker: Option<FilePicker>,
    results_picker: Option<ExportPicker>,
    browse: Option<Chooser>,
    save: Option<Chooser>,
    /// Save Results asked for the chooser; the next frame starts it.
    want_save: bool,
    want_browse: bool,
}

impl CompareUi {
    /// The pane's group of a kind id.
    fn group_id(kind: &str) -> &'static str {
        group_of(kind).map_or("other", Group::id)
    }
}

impl DiacraftApp {
    /// Gives the window the native chooser of the other drawing (the same dialog File, Open shows, under another title) and of the results file.
    pub fn with_compare_pickers(mut self, other: FilePicker, results: ExportPicker) -> DiacraftApp {
        self.ui.compare.picker = Some(other);
        self.ui.compare.results_picker = Some(results);
        self
    }

    /// What `ui.inspect` says of Compare Drawings (`null` when nothing is open): the dialog, whether a comparison is running, and the pane's totals and the line chosen.
    pub(crate) fn compare_state(&self) -> Value {
        let c = &self.ui.compare;
        if c.dialog.is_none() && c.run.is_none() && c.job.is_none() {
            return Value::Null;
        }
        let mut hidden: Vec<&str> = c.hidden.iter().copied().collect();
        hidden.sort_unstable();
        json!({
            "dialog": c.dialog.as_ref().map(|d| json!({"org": d.org, "other": d.other, "this_is": if d.newer { "newer" } else { "older" }, "message": d.message})),
            "running": c.job.is_some(),
            "pane": self.pane_open(Pane::Compare),
            "run": c.run.as_ref().map(|r| json!({
                "org": r.org, "this_is": if r.newer { "newer" } else { "older" }, "total": r.total, "same": r.same, "cut": r.cut,
                "rows": r.rows.len(), "kinds": r.rows.iter().map(|row| row.kind.clone()).collect::<Vec<_>>(),
                // The outlines the window draws now: the page, the way each is drawn and its box in paper inches.
                "marks": r.rows.iter().filter(|row| !c.hidden.contains(row.group)).filter_map(|row| row.mark).map(|m| json!({
                    "page": m.page,
                    "style": match m.style { MarkStyle::Changed => "changed", MarkStyle::OnlyHere => "only_here", MarkStyle::OnlyThere => "only_there" },
                    "box": m.bbox,
                })).collect::<Vec<_>>(),
            })),
            "chosen": c.chosen,
            "hidden": hidden,
            "refusal": c.refusal,
        })
    }

    /// The pane's title: Compare Organization Data for a comparison of positions.
    pub(crate) fn compare_title(&self) -> String {
        if self.ui.compare.run.as_ref().is_some_and(|r| r.org) { "Compare Organization Data".to_owned() } else { Pane::Compare.title().to_owned() }
    }

    // ---------------------------------------------------------------------------------------------------------- the command

    /// `window.compareDrawings`: Review, Compare, Compare Drawings, and Org Chart, Organization Data, Compare. **Without `other` it opens the dialog**; **with `other` it compares at once** (what OK
    /// does) and opens the pane; `again` compares again with what the last comparison asked; `results` does that and writes the items as CSV to a path (Save Results; without a path, the pane's
    /// button asks the chooser); `choose` shows the line with that number of the pane; `close` closes the dialog and the pane.
    pub(crate) fn compare_command(&mut self, id: &str, p: &Map<String, Value>) -> diacraft_engine::Result<()> {
        let bad = |msg: String| diacraft_engine::EngineError::BadParams { cmd: id.to_owned(), msg };
        let org = match optional_text(id, p, "scope")? {
            None | Some("drawing") => None,
            Some("org") => Some(true),
            Some(other) => return Err(bad(format!("`scope` is drawing or org, not `{}`", diacraft_engine::shown(other, 32)))),
        };
        let newer = match optional_text(id, p, "this_is")? {
            None => None,
            Some("newer") => Some(true),
            Some("older") => Some(false),
            Some(other) => return Err(bad(format!("`this_is` is newer or older, not `{}`", diacraft_engine::shown(other, 32)))),
        };
        if flag(id, p, "close")?.unwrap_or(false) {
            self.close_compare();
            return Ok(());
        }
        let last = self.ui.compare.run.clone();
        if flag(id, p, "again")?.unwrap_or(false) || optional_text(id, p, "results")?.is_some() {
            let Some(last) = last else { return Err(bad("there is no comparison to run again: give `other` first".to_owned())) };
            let results = optional_text(id, p, "results")?.map(str::to_owned);
            if results.as_deref().is_some_and(|r| !r.to_ascii_lowercase().ends_with(".csv")) {
                return Err(bad("`results` must name a file that ends in .csv".to_owned()));
            }
            self.ui.compare.pending = Some(Ask::new(last.org, &last.other, last.newer, results));
            return Ok(());
        }
        if let Some(n) = p.get("choose").filter(|v| !v.is_null()) {
            let at = n.as_u64().and_then(|n| usize::try_from(n).ok()).ok_or_else(|| bad("`choose` must be a whole number".to_owned()))?;
            return self.choose_compare_row(at);
        }
        if let Some(other) = optional_text(id, p, "other")? {
            if other.trim().is_empty() || other.len() > PATH_MAX {
                return Err(bad("`other` must name a drawing file".to_owned()));
            }
            let org = org.unwrap_or_else(|| last.as_ref().is_some_and(|r| r.org));
            self.ui.compare.pending = Some(Ask::new(org, other.trim(), newer.unwrap_or(true), None));
            self.ui.compare.dialog = None;
            return Ok(());
        }
        self.open_compare_dialog(org.unwrap_or(false), newer);
        Ok(())
    }

    /// Opens the dialog (Compare Drawings, or Compare Organization Data with `org`); what was typed last time is kept.
    pub(crate) fn open_compare_dialog(&mut self, org: bool, newer: Option<bool>) {
        let last = self.ui.compare.run.clone();
        let other = self.ui.compare.dialog.as_ref().map(|d| d.other.clone()).or_else(|| last.as_ref().map(|r| r.other.clone())).unwrap_or_default();
        let newer = newer.or_else(|| last.as_ref().map(|r| r.newer)).unwrap_or(true);
        self.ui.compare.dialog = Some(Dialog { org, other, newer, message: None, fresh: true });
    }

    /// Closes the dialog and the pane, and with them the marks and what a comparison that still runs would open.
    pub(crate) fn close_compare(&mut self) {
        self.let_comparison_go(|_| true);
        self.ui.compare.dialog = None;
        self.ui.compare.run = None;
        self.ui.compare.chosen = None;
        self.ui.compare.refusal = None;
        self.ui.panes.close(Pane::Compare);
    }

    /// Forgets everything of Compare: another drawing replaced the one it was about.
    pub(crate) fn forget_compare(&mut self) {
        let (picker, results_picker) = (self.ui.compare.picker.take(), self.ui.compare.results_picker.take());
        self.ui.compare = CompareUi { picker, results_picker, ..CompareUi::default() };
        self.ui.panes.close(Pane::Compare);
    }

    /// Shows the line `at` of the pane: its page is brought up, and its shape selected when this drawing has it.
    fn choose_compare_row(&mut self, at: usize) -> diacraft_engine::Result<()> {
        let id = "window.compareDrawings";
        let Some(row) = self.ui.compare.run.as_ref().and_then(|r| r.rows.get(at).cloned()) else {
            return Err(diacraft_engine::EngineError::BadParams { cmd: id.to_owned(), msg: format!("the pane has no line {at}") });
        };
        self.ui.compare.chosen = Some(at);
        let page = row.mark.map(|m| m.page).or(row.page.as_ref().map(|p| p.0));
        if let Some(page) = page
            && self.current_page() != Some(page)
            && self.session.document().is_some_and(|d| d.page(page).is_some())
        {
            self.execute("page.select", &json!({ "id": page }))?;
        }
        match row.shape {
            Some(shape) => self.select(&[shape]),
            None => self.select(&[]),
        }
        Ok(())
    }

    // ---------------------------------------------------------------------------------------------------------- the threads

    /// Starts what a command or a button asked for, and takes the answers when they come. Runs before every frame.
    pub(crate) fn advance_compare(&mut self, ctx: &Context) {
        if std::mem::take(&mut self.ui.compare.want_browse) {
            self.start_browse(ctx);
        }
        if std::mem::take(&mut self.ui.compare.want_save) {
            self.start_save_results(ctx);
        }
        if let Some(answer) = chooser::answered(&mut self.ui.compare.browse, ctx) {
            if let Some(dialog) = self.ui.compare.dialog.as_mut() {
                match answer {
                    Answer::Chosen(path) => {
                        dialog.other = path.to_string_lossy().into_owned();
                        dialog.message = None;
                    }
                    Answer::Failed => dialog.message = Some(chooser_closed().to_owned()),
                    Answer::Nothing => {}
                }
            }
            ctx.request_repaint();
        }
        if let Some(answer) = chooser::answered(&mut self.ui.compare.save, ctx) {
            match answer {
                Answer::Chosen(path) => {
                    if let Some(run) = self.ui.compare.run.clone() {
                        let mut text = path.to_string_lossy().into_owned();
                        if !text.to_ascii_lowercase().ends_with(".csv") {
                            text.push_str(".csv");
                        }
                        self.ui.compare.pending = Some(Ask::new(run.org, &run.other, run.newer, Some(text)));
                    }
                }
                Answer::Failed => self.set_notice(chooser_closed()),
                Answer::Nothing => {}
            }
            ctx.request_repaint();
        }
        if self.ui.compare.job.is_none()
            && let Some(ask) = self.ui.compare.pending.take()
        {
            ask.scope.clone().run_beneath(|| self.start_compare(ctx, ask));
        }
        self.take_compare_answer(ctx);
    }

    /// Starts a comparison on a thread, on a copy of the drawing.
    fn start_compare(&mut self, ctx: &Context, ask: Ask) {
        // What is being typed into a label is part of the drawing that is compared.
        self.commit_pending_text();
        let Some(document) = self.session().document().cloned() else { return };
        let (tx, rx) = channel();
        let wake = ctx.clone();
        let params = ask.params();
        let spawned = self.run_in_background("diacraft-compare", move || {
            let outcome = guard::catch_panic(|| run_in_working_copy(document, "drawing.compare", &params))
                .unwrap_or_else(|msg| Err(EngineError::Internal { cmd: "drawing.compare".to_owned(), msg }));
            // The window may have been closed meanwhile; there is nobody to tell.
            let _ = tx.send(outcome);
            wake.request_repaint();
        });
        if spawned.is_err() {
            let words = "The drawings were not compared: this build cannot work in the background.".to_owned();
            self.compare_refused(words);
            return;
        }
        self.set_work_notice("Comparing the drawings...");
        self.ui.compare.job = Some(Job { rx, ask });
        ctx.request_repaint();
    }

    /// A comparison that did not happen: told in the dialog if it is open, else in the pane.
    fn compare_refused(&mut self, words: String) {
        match self.ui.compare.dialog.as_mut() {
            Some(dialog) => dialog.message = Some(words),
            None => {
                self.ui.compare.refusal = Some(words.clone());
                self.set_notice(&words);
            }
        }
    }

    fn take_compare_answer(&mut self, ctx: &Context) {
        let Some(job) = &self.ui.compare.job else { return };
        let outcome = match job.rx.try_recv() {
            Ok(outcome) => outcome,
            Err(TryRecvError::Empty) => {
                ctx.request_repaint_after(std::time::Duration::from_millis(250));
                return;
            }
            Err(TryRecvError::Disconnected) => {
                Err(EngineError::Internal { cmd: "drawing.compare".to_owned(), msg: "the comparison stopped without an answer".to_owned() })
            }
        };
        let Some(Job { ask, .. }) = self.ui.compare.job.take() else { return };
        match outcome {
            Ok(answer) => {
                let this_name = self.display_name();
                let run = run_of(&answer, &ask, &this_name);
                let said = if run.same {
                    "The drawings are the same.".to_owned()
                } else {
                    format!("{} {} found.", run.total, if run.total == 1 { "change" } else { "changes" })
                };
                if !ask.closed {
                    self.ui.compare.dialog = None;
                    self.ui.compare.chosen = None;
                    self.ui.compare.refusal = None;
                    self.ui.compare.run = Some(run);
                    self.ui.panes.open(Pane::Compare);
                }
                match &ask.results {
                    Some(path) => {
                        let name =
                            std::path::Path::new(path).file_name().map_or_else(|| "the results".to_owned(), |n| n.to_string_lossy().into_owned());
                        self.set_notice(&format!("Saved {name}. {said}"));
                        self.hand_over(ctx, std::path::Path::new(path), &format!("Saved {name}."), &said);
                    }
                    None => self.set_notice(&said),
                }
            }
            Err(e) => {
                let words = format!("The drawings were not compared: {e}");
                self.compare_refused(words);
            }
        }
    }

    /// Browse: the chooser of the other drawing, on a thread (the desktop's native dialog), or the host's (the browser's), whose file is in the engine's memory.
    fn start_browse(&mut self, ctx: &Context) {
        if self.ui.compare.browse.is_some() || self.refuse_while_a_file_dialog_is_open() {
            return;
        }
        if self.has_file_host() {
            self.ui.compare.browse = self.host_chooser(ctx, FileDialog::CompareDrawing, Want::Drawing);
            return;
        }
        let Some(picker) = self.ui.compare.picker.clone() else {
            if let Some(dialog) = self.ui.compare.dialog.as_mut() {
                dialog.message = Some("Browse needs a file dialog, which this build does not have: type the path of the drawing.".to_owned());
            }
            return;
        };
        match self.start_chooser(ctx, FileDialog::CompareDrawing, "diacraft-compare-dialog", move || picker()) {
            Ok(chooser) => self.ui.compare.browse = Some(chooser),
            Err(words) => self.set_notice(&words),
        }
    }

    /// Save Results: the chooser of the file, then the comparison again with `results` set.
    fn start_save_results(&mut self, ctx: &Context) {
        if self.ui.compare.save.is_some() || self.ui.compare.run.is_none() || self.refuse_while_a_file_dialog_is_open() {
            return;
        }
        let name = self.display_name();
        let suggestion = format!("{} changes.csv", crate::files::save_kinds::stem_of(&name));
        if self.has_file_host() {
            // The browser keeps no file system: the results are written in the engine's memory and handed over as a download.
            let path = crate::host::file_host::place(&suggestion);
            if let (Some(text), Some(run)) = (path.to_str(), self.ui.compare.run.clone()) {
                self.ui.compare.pending = Some(Ask::new(run.org, &run.other, run.newer, Some(text.to_owned())));
            }
            return;
        }
        let Some(picker) = self.ui.compare.results_picker.clone() else {
            self.set_notice("Save Results needs a file dialog, which this build does not have: use the command with a path.");
            return;
        };
        match self.start_chooser(ctx, FileDialog::CompareResults, "diacraft-compare-results", move || picker(suggestion)) {
            Ok(chooser) => self.ui.compare.save = Some(chooser),
            Err(words) => self.set_notice(&words),
        }
    }

    // ---------------------------------------------------------------------------------------------------------- the dialog

    pub(crate) fn compare_dialog(&mut self, ctx: &Context, t: Tokens) {
        let screen = ctx.content_rect();
        let width = (screen.width() - 60.0).clamp(280.0, 520.0);
        let Some(mut dialog) = self.ui.compare.dialog.take() else { return };
        let mut pressed = Pressed::default();
        let mut seen: Vec<(String, Rect, bool)> = Vec::new();
        let title = if dialog.org { "Compare Organization Data" } else { "Compare Drawings" };
        let busy = self.ui.compare.job.is_some() || self.ui.compare.pending.is_some();
        let modal = egui::Modal::new(Id::unique("compare_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            ui.label(RichText::new(title).font(theme::font(size::TAB + 1.0)).color(t.text));
            ui.add_space(6.0);
            pressed.browse = compare_file_row(ui, &t, &mut dialog, &mut seen);
            compare_type(ui, &t, &mut dialog, &mut seen);
            compare_message_and_buttons(ui, &t, &dialog, &mut seen, busy, &mut pressed);
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        seen.push(("compare.dialog".to_owned(), modal.response.rect, true));
        self.note_compare_seen(seen);
        compare_keys(ctx, &mut pressed);
        if compare_cancel(self, &pressed) {
            return;
        }
        compare_browse(self, &pressed);
        compare_ok(self, &mut dialog, &pressed, busy);
        self.ui.compare.dialog = Some(dialog);
    }

    /// Notes the elements the dialog showed, for the tests and `ui.inspect`.
    fn note_compare_seen(&mut self, seen: Vec<(String, Rect, bool)>) {
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
    }

    // ---------------------------------------------------------------------------------------------------------- the pane

    pub(crate) fn compare_body(&mut self, ui: &mut Ui, t: &Tokens) {
        let run = self.ui.compare.run.clone();
        let running = self.ui.compare.job.is_some() || self.ui.compare.pending.is_some();
        let Some(run) = run else {
            let words = if running {
                "Comparing the drawings..."
            } else {
                "No comparison yet. Review, Compare, Compare Drawings compares this drawing with another one."
            };
            ui.add(egui::Label::new(RichText::new(words).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
            if let Some(refusal) = self.ui.compare.refusal.clone() {
                ui.add(egui::Label::new(RichText::new(refusal).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
            }
            return;
        };
        self.compare_head(ui, t, &run, running);
        self.compare_filters(ui, t, &run);
        self.compare_buttons(ui, t, &run, running);
        self.compare_list(ui, t, &run);
    }

    /// The legend: what the colours and the dashes of the marks say.
    fn compare_legend(&mut self, ui: &mut Ui, t: &Tokens) {
        let newer = self.ui.compare.run.as_ref().is_none_or(|r| r.newer);
        let (here, there) = if newer { (t.compare_added, t.compare_removed) } else { (t.compare_removed, t.compare_added) };
        ui.horizontal_wrapped(|ui| {
            for (label, colour, dashed) in [
                (if newer { "Added" } else { "Removed" }, here, false),
                (if newer { "Removed (where it stood)" } else { "Added (where it stands)" }, there, true),
                ("Changed", t.compare_changed, false),
            ] {
                let (r, _) = ui.allocate_exact_size(vec2(18.0, 12.0), Sense::hover());
                if dashed {
                    let points = [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
                    ui.painter().extend(Shape::dashed_line(&points, Stroke::new(1.6, colour), 3.0, 2.0));
                } else {
                    ui.painter().rect_stroke(r, CornerRadius::same(2), Stroke::new(1.6, colour), StrokeKind::Inside);
                }
                ui.label(RichText::new(label).font(theme::font(size::LABEL)).color(t.text_dim));
            }
        });
    }

    // ---------------------------------------------------------------------------------------------------------- the marks

    /// Paints the marks of the changes on the page `cx.page` over the picture. Nothing when the pane is closed: the marks are the window's, and no part of what a print, an export or a save draws.
    pub(crate) fn paint_compare_marks(&self, painter: &Painter, t: &Tokens, cx: &Cx) {
        let Some(run) = self.ui.compare.run.as_ref().filter(|_| self.pane_open(Pane::Compare)) else { return };
        for (at, row) in run.rows.iter().enumerate() {
            let Some(mark) = row.mark.filter(|m| m.page == cx.page) else { continue };
            if self.ui.compare.hidden.contains(row.group) {
                continue;
            }
            let colour = match (mark.style, run.newer) {
                (MarkStyle::Changed, _) => t.compare_changed,
                (MarkStyle::OnlyHere, true) | (MarkStyle::OnlyThere, false) => t.compare_added,
                (MarkStyle::OnlyHere, false) | (MarkStyle::OnlyThere, true) => t.compare_removed,
            };
            let [x0, y0, x1, y1] = mark.bbox;
            let (a, b) = (cx.screen_at((x0, y1)), cx.screen_at((x1, y0)));
            if ![a.x, a.y, b.x, b.y].iter().all(|v| v.is_finite()) {
                continue;
            }
            let rect = Rect::from_two_pos(a, b).expand(3.0);
            if !cx.area.expand(60.0).intersects(rect) {
                continue;
            }
            let chosen = self.ui.compare.chosen == Some(at);
            let stroke = Stroke::new(if chosen { 3.0 } else { 1.6 }, colour);
            if mark.style == MarkStyle::OnlyThere {
                let points: [Pos2; 5] = [rect.left_top(), rect.right_top(), rect.right_bottom(), rect.left_bottom(), rect.left_top()];
                painter.extend(Shape::dashed_line(&points, stroke, 5.0, 4.0));
            } else {
                painter.rect_stroke(rect, CornerRadius::same(2), stroke, StrokeKind::Outside);
            }
        }
    }
}

/// The run of a `drawing.compare` answer.
fn run_of(answer: &Value, ask: &Ask, this_name: &str) -> Run {
    let text = |v: &Value| v.as_str().unwrap_or("").to_owned();
    let mut rows = Vec::new();
    for item in answer.get("items").and_then(Value::as_array).into_iter().flatten().take(MOST_ROWS) {
        let kind = text(&item["kind"]);
        let page = item.get("page").and_then(|p| Some((u32::try_from(p.get("id")?.as_u64()?).ok()?, text(&p["name"]))));
        let shape = item.get("shape").filter(|_| item.get("other").is_none()).and_then(|s| u32::try_from(s.get("id")?.as_u64()?).ok());
        let mark = item.get("mark").and_then(|m| {
            let corners: Vec<f64> = m.get("box")?.as_array()?.iter().filter_map(Value::as_f64).collect();
            let style = match m.get("style")?.as_str()? {
                "changed" => MarkStyle::Changed,
                "only_here" => MarkStyle::OnlyHere,
                "only_there" => MarkStyle::OnlyThere,
                _ => return None,
            };
            let bbox: [f64; 4] = corners.try_into().ok()?;
            Some(Mark { page: u32::try_from(m.get("page")?.as_u64()?).ok()?, bbox, style })
        });
        rows.push(Row { words: text(&item["words"]), group: CompareUi::group_id(&kind), kind, page, shape, mark });
    }
    let mut groups: Vec<(&'static str, u64)> = GROUPS.iter().map(|g| (g.id(), 0)).collect();
    for (kind, n) in answer.get("counts").and_then(Value::as_object).into_iter().flatten() {
        let id = CompareUi::group_id(kind);
        if let Some(slot) = groups.iter_mut().find(|(g, _)| *g == id) {
            slot.1 = slot.1.saturating_add(n.as_u64().unwrap_or(0));
        }
    }
    Run {
        org: ask.org,
        other: ask.other.clone(),
        newer: ask.newer,
        this_name: this_name.to_owned(),
        other_name: text(&answer["other"]["name"]),
        total: answer.get("total").and_then(Value::as_u64).unwrap_or(0),
        same: answer.get("same").and_then(Value::as_bool).unwrap_or(false),
        cut: answer.get("cut").and_then(Value::as_bool).unwrap_or(false),
        groups,
        notes: answer.get("notes").and_then(Value::as_array).into_iter().flatten().filter_map(|n| n.as_str().map(str::to_owned)).collect(),
        rows: Arc::new(rows),
    }
}

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../unit-tests/crates/ui-egui/src/features/compare/seams.rs"]
mod seams;
