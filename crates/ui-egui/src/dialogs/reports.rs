//! The Reports dialog: Review > Reports > Shape Reports (`ShapeReports`).
//!
//! DiaCraft's own dialog over its ten report definitions (`report.list`): their names, the description and the columns of the one chosen, and Run and
//! Close. It opens on the first, Inventory, and shows the ten names without a scroll bar where the window is tall enough. Run opens the Run
//! Report step (`reports_run.rs`), which places the table on the page on view as one undo step or writes a CSV file. Close and Escape change nothing
//! (Escape leaves the step first); Enter is Run. The reference's New, Modify, Remove and Browse, the drawing's own reports, and reports written as a
//! workbook, a web page, an XML file or a shape that holds a workbook are not in DiaCraft (`docs/gaps.md` F202 and F203). `docs/commands/file.md`,
//! "Shape reports", gives the rules.

use egui::{Context, Id, Key, Modifiers, RichText, Ui, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::window::theme::{self, Tokens, size};

/// The height of the list of reports, in points: ten rows of 22, one for each of `report::REPORTS`.
const LIST_H: f32 = 10.0 * 22.0 + 4.0;

/// The Reports dialog while it is open.
pub(crate) struct ReportsDialog {
    /// The id of the report chosen.
    pub(crate) chosen: &'static str,
    /// What the last Run said, when it placed nothing.
    message: Option<String>,
    /// The Run Report step, while it is open (`reports_run.rs`).
    pub(crate) step: Option<crate::dialogs::reports_run::RunStep>,
}

/// What a frame of the Reports dialog asked: Run or Close.
#[derive(Default)]
struct Pressed {
    run: bool,
    close: bool,
}

impl DiacraftApp {
    /// The id of the report the Reports dialog has chosen (`None`: it is closed). For the window state, tests and agents.
    pub(crate) fn reports_dialog_choice(&self) -> Option<&'static str> {
        self.ui.reports_dialog.as_ref().map(|d| d.chosen)
    }

    /// The words the Reports dialog shows after a Run that placed nothing.
    pub(crate) fn reports_dialog_message(&self) -> Option<&str> {
        self.ui.reports_dialog.as_ref().and_then(|d| d.message.as_deref())
    }

    /// What the Run Report step holds, `{format, path, separator, pages, message}`, or `null` while it is not open.
    pub(crate) fn reports_dialog_run(&self) -> Value {
        self.ui.reports_dialog.as_ref().and_then(|d| d.step.as_ref()).map_or(Value::Null, crate::dialogs::reports_run::RunStep::state)
    }

    /// Opens the dialog on `report` (an id or a name of `report.list`), else on the first report; one that is open chooses `report` when one is named.
    pub(crate) fn open_reports_dialog(&mut self, report: Option<&str>) -> std::result::Result<(), String> {
        let named = match report {
            Some(key) => Some(diacraft_engine::report::find(key).ok_or_else(|| format!("there is no report `{}`", diacraft_engine::shown(key, 64)))?),
            None => None,
        };
        let first = diacraft_engine::report::REPORTS.first().map_or("inventory", |r| r.id);
        match self.ui.reports_dialog.as_mut() {
            Some(dialog) => {
                if let Some(r) = named {
                    dialog.chosen = r.id;
                    dialog.message = None;
                    dialog.step = None;
                }
            }
            None => self.ui.reports_dialog = Some(ReportsDialog { chosen: named.map_or(first, |r| r.id), message: None, step: None }),
        }
        Ok(())
    }

    pub(crate) fn close_reports_dialog(&mut self) {
        self.ui.reports_dialog = None;
    }

    /// Run: opens the Run Report step for the report chosen, with the choices kept from the last run.
    pub(crate) fn open_run_step(&mut self) {
        let Some(chosen) = self.ui.reports_dialog.as_ref().map(|d| d.chosen) else { return };
        let name = diacraft_engine::report::find(chosen).map_or("Report", |r| r.name);
        let step = crate::dialogs::reports_run::RunStep::new(&self.ui.report_run, self.default_report_path(name));
        if let Some(dialog) = self.ui.reports_dialog.as_mut() {
            dialog.message = None;
            dialog.step = Some(step);
        }
    }

    /// Says `words` where the dialog says what a run did: in the step when it is open, else under the list.
    fn say_in_dialog(&mut self, words: String) {
        if let Some(dialog) = self.ui.reports_dialog.as_mut() {
            match dialog.step.as_mut() {
                Some(step) => step.message = Some(words),
                None => dialog.message = Some(words),
            }
        }
    }

    /// OK with Table on the page: the chosen report on the page on view, its table placed at the page's centre. A report that matches nothing leaves the dialog open with its words.
    pub(crate) fn run_reports_table(&mut self) {
        let Some(chosen) = self.ui.reports_dialog.as_ref().map(|d| d.chosen) else { return };
        let Some(page) = self.current_page() else { return };
        match self.execute("report.run", &json!({"report": chosen, "page": page, "place": true})) {
            Ok(answer) => match placed(&answer) {
                Some(id) => {
                    self.close_reports_dialog();
                    self.ui.report_run.csv = false;
                    self.select(&[id]);
                    let name = answer["name"].as_str().unwrap_or("report");
                    let rows = answer["rows"].as_array().map_or(0, Vec::len);
                    let mut said = format!("Placed the {name}: {rows} {}.", if rows == 1 { "row" } else { "rows" });
                    if answer["cut"].as_bool() == Some(true) {
                        said.push_str(" The report stopped at a limit.");
                    }
                    // The command that placed the table took the notice away: this one is set after it.
                    self.set_notice(&said);
                }
                None => {
                    let words = answer["message"].as_str().unwrap_or("Nothing on the page matches the report.").to_owned();
                    self.say_in_dialog(words);
                }
            },
            Err(e) => self.say_in_dialog(e.to_string()),
        }
    }

    pub(crate) fn reports_dialog(&mut self, ctx: &Context, t: Tokens) {
        let screen = ctx.content_rect();
        let width = (screen.width() - 60.0).clamp(260.0, 460.0);
        let list_h = (screen.height() - 300.0).clamp(88.0, LIST_H);
        let can_browse = self.can_browse_report();
        // Enter is OK in the step, but not while a box has the keyboard: there Enter ends the typing (looked at before the box is drawn, as the Zoom dialog does).
        let typing = ctx.text_edit_focused();
        let Some(mut dialog) = self.ui.reports_dialog.take() else { return };
        // The answer of the Save dialog behind Browse, when it comes.
        take_report_pick(&mut dialog, ctx);
        let mut press = Pressed::default();
        let mut asked = crate::dialogs::reports_run::StepAsked::default();
        let mut seen: Vec<(String, egui::Rect, bool)> = Vec::new();
        let modal = egui::Modal::new(Id::unique("reports_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            if let Some(answer) = reports_step(ui, &t, &mut dialog, can_browse, &mut seen) {
                asked = answer;
                return;
            }
            press.run |= reports_list(ui, &t, &mut dialog, &mut seen, list_h);
            reports_description(ui, &t, &dialog, &mut seen);
            reports_message(ui, &t, &dialog, &mut seen);
            let buttons = reports_buttons(ui, &mut seen);
            press.run |= buttons.run;
            press.close |= buttons.close;
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        self.note_reports_seen(seen);
        // Escape leaves the step, and then the dialog.
        let in_step = dialog.step.is_some();
        reports_keys(ctx, typing, in_step, &mut asked, &mut press);
        self.finish_reports_dialog(ctx, dialog, asked, press);
    }

    /// Notes the rects the dialog drew, for the control channel.
    fn note_reports_seen(&mut self, seen: Vec<(String, egui::Rect, bool)>) {
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
    }

    /// Puts the dialog back, applies what was pressed and carries out the step's answer.
    fn finish_reports_dialog(&mut self, ctx: &Context, mut dialog: ReportsDialog, asked: crate::dialogs::reports_run::StepAsked, press: Pressed) {
        if asked.cancel {
            dialog.step = None;
        }
        self.ui.reports_dialog = Some(dialog);
        if press.close {
            self.close_reports_dialog();
        } else if press.run {
            self.open_run_step();
        } else if asked.browse {
            self.browse_report_file(ctx);
        } else if asked.ok && !asked.cancel {
            self.run_report_step(ctx);
        }
    }
}

/// The step while it is open, else `None`.
fn reports_step(
    ui: &mut Ui,
    t: &Tokens,
    dialog: &mut ReportsDialog,
    can_browse: bool,
    seen: &mut Vec<(String, egui::Rect, bool)>,
) -> Option<crate::dialogs::reports_run::StepAsked> {
    let step = dialog.step.as_mut()?;
    Some(crate::dialogs::reports_run::draw_step(ui, t, step, can_browse, seen))
}

/// The title, the list of reports and its scroll area; whether one was double-clicked.
fn reports_list(ui: &mut Ui, t: &Tokens, dialog: &mut ReportsDialog, seen: &mut Vec<(String, egui::Rect, bool)>, list_h: f32) -> bool {
    ui.label(RichText::new("Reports").font(theme::font(size::TAB + 1.0)).color(t.text));
    ui.add_space(6.0);
    ui.label(RichText::new("Report").font(theme::font(size::LABEL)).color(t.text_dim));
    ui.style_mut().spacing.scroll = egui::style::ScrollStyle::solid();
    let mut run = false;
    let list =
        egui::ScrollArea::vertical().id_salt("reports_dialog_list").min_scrolled_height(list_h).max_height(list_h).auto_shrink([false, false]).show(
            ui,
            |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 2.0;
                for report in diacraft_engine::report::REPORTS {
                    let r = ui.selectable_label(dialog.chosen == report.id, RichText::new(report.name).font(theme::font(size::LABEL)).color(t.text));
                    seen.push((format!("reports.item.{}", report.id), r.rect, true));
                    if r.clicked() {
                        dialog.chosen = report.id;
                        dialog.message = None;
                    }
                    if r.double_clicked() {
                        run = true;
                    }
                }
            },
        );
    seen.push(("reports.list".to_owned(), list.inner_rect, true));
    ui.add_space(6.0);
    run
}

/// The description and columns of the chosen report.
fn reports_description(ui: &mut Ui, t: &Tokens, dialog: &ReportsDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    if let Some(report) = diacraft_engine::report::find(dialog.chosen) {
        ui.label(RichText::new("Description").font(theme::font(size::LABEL)).color(t.text_dim));
        let said = ui.add(egui::Label::new(RichText::new(report.description).font(theme::font(size::LABEL)).color(t.text)).wrap());
        seen.push(("reports.description".to_owned(), said.rect, true));
        let columns: Vec<&str> = report.columns.iter().map(|c| c.label).collect();
        let listed = ui
            .add(egui::Label::new(RichText::new(format!("Columns: {}", columns.join(", "))).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
        seen.push(("reports.columns".to_owned(), listed.rect, true));
    }
    ui.add_space(4.0);
}

/// The words the last Run showed, when it placed nothing.
fn reports_message(ui: &mut Ui, t: &Tokens, dialog: &ReportsDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    if let Some(message) = &dialog.message {
        let said = ui.add(egui::Label::new(RichText::new(message).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
        seen.push(("reports.message".to_owned(), said.rect, true));
        ui.add_space(4.0);
    }
}

/// Help, Run and Close.
fn reports_buttons(ui: &mut Ui, seen: &mut Vec<(String, egui::Rect, bool)>) -> Pressed {
    let mut press = Pressed::default();
    ui.horizontal(|ui| {
        crate::window::widgets::dialog_help(ui, "reports", None);
        for (label, key, primary) in [("Run", "reports.run", true), ("Close", "reports.close", false)] {
            let b = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
            seen.push((key.to_owned(), b.rect, true));
            if b.clicked() {
                if primary { press.run = true } else { press.close = true }
            }
        }
    });
    press
}

/// Escape leaves the step, and then the dialog.
fn reports_keys(ctx: &Context, typing: bool, in_step: bool, asked: &mut crate::dialogs::reports_run::StepAsked, press: &mut Pressed) {
    if !egui::Popup::is_any_open(ctx) {
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            if in_step { asked.cancel = true } else { press.close = true }
        }
        if !typing && crate::window::widgets::take_default_enter(ctx) {
            if in_step { asked.ok = true } else { press.run = true }
        }
    }
}

/// The answer of the Save dialog behind Browse, when it comes.
fn take_report_pick(dialog: &mut ReportsDialog, ctx: &Context) {
    if let Some(step) = dialog.step.as_mut() {
        step.take_pick(ctx);
    }
}

/// The table a run placed, from its answer.
fn placed(answer: &Value) -> Option<u32> {
    answer.get("id").and_then(Value::as_u64).and_then(|id| u32::try_from(id).ok())
}
