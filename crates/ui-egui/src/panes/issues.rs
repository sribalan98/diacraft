//! The Issues pane: what Process, Diagram Validation, **Check Diagram** shows when
//! the check found something, and what **Issues Window** shows and hides. It lists the issues `process.issues` answers in a table with the columns **Rule** and **Category** and, while the ignored
//! issues are shown, **Ignored**; a row of an ignored issue is shaded and its words are dimmer. A status line says when the drawing was last checked and how many issues are listed and ignored.
//!
//! **What it does.** A click on a row goes to the issue's page and selects its shape (`window.showIssue`); the row selected shows its one fix button, **Delete Connector** or **Select Both**
//! Under the table. The right-click menu has the ignore choices, Show Ignored Issues and Arrange By (the rules' order, rule, category or page). **The pane never checks by itself**: it
//! reads the issues the drawing holds, again after each edit (once for each revision, never for each frame), and the next check is the person's (Check Diagram, or the button at the top of the pane).
//! An issue whose shape or page the drawing no longer has stays on the list, dimmed, with the words the engine gives (`shape not found`), until the next check.
//!
//! **What it does not do.** It changes no shape: a fix runs the engine's command the issue names, as one undo step. It lists at most [`MAX_ROWS`] rows (the command lists them all).

mod arrange;
mod fix_view;
mod table;

pub(crate) use arrange::Arrange;
pub(crate) use fix_view::FixView;

use std::sync::Arc;

use egui::{Align2, CornerRadius, RichText, Sense, Ui, pos2, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::edit::keyboard::keyboard_menu::{MenuAgain, opened_again};
use crate::features::comments::text_button;
use crate::panes::Pane;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::{self, label_colour, paint_button_bg};

use table::{IssueColumns, issue_empty, issue_more};

/// The most rows of the table the pane draws: a check holds up to 10,000 issues, and a frame draws a list.
const MAX_ROWS: usize = 300;

/// One issue as the pane keeps it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct IssueView {
    pub id: u32,
    pub rule: String,
    pub category: String,
    pub page: Option<u32>,
    pub shape: Option<u32>,
    pub ignored: bool,
    /// `issue` or `rule` where the issue is ignored, else empty.
    pub ignored_by: String,
    /// What the engine says is wrong with the issue's place (`shape not found`), else empty.
    pub note: String,
    pub fix: Option<FixView>,
}

/// What `process.issues` answered, for the revision of the drawing it was asked of.
#[derive(Clone, Debug, Default)]
pub(crate) struct Listed {
    generation: u64,
    revision: u64,
    pub issues: Vec<IssueView>,
    /// How many issues are ignored, listed or not.
    pub ignored: usize,
    pub show_ignored: bool,
    pub last_validated: Option<String>,
    /// The engine's words when it would not answer.
    pub error: Option<String>,
}

/// What the pane keeps between frames.
#[derive(Default)]
pub(crate) struct IssuesState {
    listed: Option<Arc<Listed>>,
    /// The issue selected, by its `ID`.
    selected: Option<u32>,
    arrange: Arrange,
    /// The pane was drawn in this frame (for the window state).
    shown: bool,
    /// How many times a check has been run from the window: the window state and the tests count them.
    checks: u64,
    /// The box that says "No issues were found." is on the screen.
    box_open: bool,
    /// An issue was just selected: the pane scrolls to its fix.
    reveal: bool,
    menu: Option<MenuAgain>,
}

/// A choice of the right-click menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MenuChoice {
    Ignore { rule: bool, on: bool },
    ShowIgnored,
    Arrange(Arrange),
}

impl IssuesState {
    /// A new frame: the pane has not been drawn in it yet.
    pub(crate) fn next_frame(&mut self) {
        self.shown = false;
    }

    /// Whether the box that says no issue was found is open.
    pub(crate) fn box_open(&self) -> bool {
        self.box_open
    }
}

impl DiacraftApp {
    /// The issues the drawing holds as they stand for the revision of the drawing now: read again when the revision is not the last one's.
    fn issues_listed(&mut self) -> Option<Arc<Listed>> {
        self.session.document()?;
        let (generation, revision) = (self.ui.generation, self.session.revision());
        if let Some(listed) = self.ui.panes.issues.listed.as_ref().filter(|l| (l.generation, l.revision) == (generation, revision)) {
            return Some(Arc::clone(listed));
        }
        let listed = match self.session.execute("process.issues", &json!({})) {
            Ok(answer) => listed_of(&answer, generation, revision),
            Err(e) => Listed { generation, revision, error: Some(crate::panes::alt_text::alt_words(&e)), ..Listed::default() },
        };
        let listed = Arc::new(listed);
        // The issue selected stays selected while the drawing still lists it.
        if let Some(id) = self.ui.panes.issues.selected
            && !listed.issues.iter().any(|i| i.id == id)
        {
            self.ui.panes.issues.selected = None;
        }
        self.ui.panes.issues.listed = Some(Arc::clone(&listed));
        Some(listed)
    }

    /// Forgets what the pane holds: another drawing replaced the open one.
    pub(super) fn forget_issues_pane(&mut self) {
        self.ui.panes.issues = IssuesState::default();
    }

    /// `window.checkDiagram`: runs `process.check_diagram`. A check that found something opens the Issues pane; one that found nothing opens the box that says so and leaves the pane as it is.
    pub(crate) fn check_diagram_command(&mut self) -> diacraft_engine::Result<()> {
        let answer = self.execute("process.check_diagram", &json!({}))?;
        self.ui.panes.issues.checks += 1;
        let found = answer.get("issues").and_then(Value::as_u64).unwrap_or(0);
        if found == 0 {
            self.ui.panes.issues.box_open = true;
        } else {
            self.ui.panes.open(Pane::Issues);
        }
        Ok(())
    }

    /// `window.showIssue`: goes to the issue's page and selects its shape (an issue of a page selects none), marks the issue in the pane and opens the pane. An issue the drawing does not list
    /// is refused in words.
    pub(crate) fn show_issue_command(&mut self, issue: u32) -> diacraft_engine::Result<()> {
        const ID: &str = "window.showIssue";
        let bad = |msg: String| diacraft_engine::EngineError::BadParams { cmd: ID.to_owned(), msg };
        let listed = self.issues_listed().ok_or_else(|| bad("no document open".to_owned()))?;
        let Some(found) = listed.issues.iter().find(|i| i.id == issue) else {
            return Err(bad(format!("no issue has id {issue}")));
        };
        if let Some(page) = found.page
            && found.note.is_empty()
            && self.current_page() != Some(page)
        {
            self.execute("page.select", &json!({"id": page}))?;
        }
        match (found.shape, found.note.is_empty()) {
            (Some(shape), true) => self.select(&[shape]),
            _ => self.select(&[]),
        }
        self.ui.panes.issues.selected = Some(issue);
        self.ui.panes.issues.reveal = true;
        self.ui.panes.open(Pane::Issues);
        Ok(())
    }

    /// What the drawing says of the issue selected in the pane: whether it is ignored on its own and whether its rule is. `None` when none is selected or the drawing no longer holds it.
    fn selected_state(&self) -> Option<(bool, bool)> {
        let id = self.ui.panes.issues.selected?;
        let v = &self.session.document()?.validation;
        let issue = v.issues.iter().find(|i| i.id == id)?;
        Some((issue.ignored, v.rule(issue.rule_set, issue.rule).is_some_and(|r| r.ignored)))
    }

    /// Whether `window.ignoreIssue` with the params `args` (a JSON object `{rule, on}`, as the ribbon holds them; none: any choice) has something to do: an issue is selected, and it is not
    /// already in the state the choice leads to. The words of the refusal when it has not.
    pub(crate) fn ignore_issue_verdict(&self, args: &str) -> std::result::Result<(), String> {
        let (ignored, rule_ignored) = self.selected_state().ok_or_else(|| "no issue is selected in the Issues pane".to_owned())?;
        let params: Value = serde_json::from_str(args).unwrap_or(Value::Null);
        let (rule, on) = (params.get("rule").and_then(Value::as_bool), params.get("on").and_then(Value::as_bool));
        match (rule, on) {
            (Some(false), Some(true)) if ignored => Err("the issue is ignored already".to_owned()),
            (Some(false), Some(false)) if !ignored => Err("the issue is not ignored on its own".to_owned()),
            (Some(true), Some(true)) if rule_ignored => Err("the rule is ignored already".to_owned()),
            (Some(true), Some(false)) if !rule_ignored => Err("the rule is not ignored".to_owned()),
            _ => Ok(()),
        }
    }

    /// Whether Show Ignored Issues has something to show: the drawing holds an issue (the Ignore menu is greyed while there is none).
    pub(crate) fn show_ignored_verdict(&self) -> std::result::Result<(), String> {
        let doc = self.session.document().ok_or_else(|| "no document open".to_owned())?;
        if doc.validation.issues.is_empty() { Err("the drawing has no issue".to_owned()) } else { Ok(()) }
    }

    /// `window.ignoreIssue {rule, on}`: ignores or stops ignoring the issue selected in the pane (`rule` false) or its rule (`rule` true).
    pub(crate) fn ignore_issue_command(&mut self, rule: bool, on: bool) -> diacraft_engine::Result<()> {
        const ID: &str = "window.ignoreIssue";
        let bad = |msg: String| diacraft_engine::EngineError::BadParams { cmd: ID.to_owned(), msg };
        self.ignore_issue_verdict(&json!({"rule": rule, "on": on}).to_string()).map_err(bad)?;
        let issue = self.ui.panes.issues.selected.ok_or_else(|| bad("no issue is selected in the Issues pane".to_owned()))?;
        let command = match (rule, on) {
            (false, true) => "process.ignore_issue",
            (false, false) => "process.stop_ignoring_issue",
            (true, true) => "process.ignore_rule",
            (true, false) => "process.stop_ignoring_rule",
        };
        self.execute(command, &json!({"issue": issue})).map(|_| ())
    }

    /// `window.showIgnoredIssues`: turns the listing of the ignored issues on or off (`on` absent: the other way than it is).
    pub(crate) fn show_ignored_command(&mut self, on: Option<bool>) -> diacraft_engine::Result<()> {
        let on = match on {
            Some(on) => on,
            None => !self.issues_listed().is_some_and(|l| l.show_ignored),
        };
        self.execute("process.show_ignored", &json!({"on": on})).map(|_| ())
    }

    /// The pane's reading for the window state: `null` unless the pane was drawn in the last frame.
    pub(crate) fn issues_state(&self) -> Value {
        let state = &self.ui.panes.issues;
        let Some(listed) = state.listed.as_ref().filter(|_| state.shown) else { return Value::Null };
        let rows: Vec<Value> = arranged(&listed.issues, state.arrange)
            .into_iter()
            .take(MAX_ROWS)
            .map(|i| {
                json!({
                    "id": i.id, "rule": i.rule, "category": i.category, "page": i.page, "shape": i.shape,
                    "ignored": i.ignored, "ignored_by": i.ignored_by, "note": i.note, "fix": i.fix.as_ref().map(|f| f.action.as_str()),
                })
            })
            .collect();
        json!({
            "issues": rows,
            "ignored": listed.ignored,
            "show_ignored": listed.show_ignored,
            "last_validated": listed.last_validated,
            "status": status_line(listed),
            "selected": state.selected,
            "arrange": state.arrange.word(),
            "checks": state.checks,
            "error": listed.error,
        })
    }

    /// The pane's body: the status line and the check button, the table of the issues, and the fix of the one selected.
    pub(super) fn issues_body(&mut self, ui: &mut Ui, t: &Tokens) {
        self.ui.panes.issues.shown = true;
        let words = |ui: &mut Ui, text: &str, colour: egui::Color32| {
            ui.add(egui::Label::new(RichText::new(text).font(theme::font(size::LABEL)).color(colour)).wrap());
        };
        let Some(listed) = self.issues_listed() else {
            words(ui, "No drawing open.", t.text_dim);
            return;
        };
        ui.horizontal(|ui| {
            let check = text_button(ui, t, "Check Diagram", true);
            self.note("issues.check", check.rect, true);
            if check.clicked()
                && let Err(e) = self.execute("window.checkDiagram", &json!({}))
            {
                self.set_notice(&crate::panes::alt_text::alt_words(&e));
            }
        });
        ui.add_space(4.0);
        if let Some(error) = &listed.error {
            words(ui, error, t.notice_text);
            return;
        }
        let status = ui.add(egui::Label::new(RichText::new(status_line(&listed)).font(theme::font(size::LABEL)).color(t.text)).wrap());
        self.note("issues.status", status.rect, true);
        ui.add_space(6.0);
        self.issue_table(ui, t, &listed);
    }

    /// The column heads and the rows.
    fn issue_table(&mut self, ui: &mut Ui, t: &Tokens, listed: &Listed) {
        let rows = arranged(&listed.issues, self.ui.panes.issues.arrange);
        let width = ui.available_width();
        let ignored_column = listed.show_ignored;
        let label_font = theme::font(size::LABEL);
        let heading_font = theme::font_strong(size::LABEL);
        let category_text = rows
            .iter()
            .take(MAX_ROWS)
            .map(|issue| widgets::text_width(ui, &issue.category, &label_font))
            .fold(widgets::text_width(ui, "Category", &heading_font), f32::max);
        let ignored_heading = widgets::text_width(ui, "Ignored", &heading_font);
        let (rule_w, category_w, ignored_w) = column_widths(width, category_text, ignored_column.then_some(ignored_heading));
        let (head, _) = ui.allocate_exact_size(vec2(width, 22.0), Sense::hover());
        let painter = ui.painter();
        painter.rect_filled(head, CornerRadius::same(2), t.panel_header_fill);
        painter.text(pos2(head.left() + 6.0, head.center().y), Align2::LEFT_CENTER, "Rule", heading_font.clone(), t.text);
        painter.text(pos2(head.left() + rule_w + 6.0, head.center().y), Align2::LEFT_CENTER, "Category", heading_font.clone(), t.text);
        if ignored_column {
            painter.text(pos2(head.left() + rule_w + category_w + 6.0, head.center().y), Align2::LEFT_CENTER, "Ignored", heading_font, t.text);
        }
        if rows.is_empty() {
            issue_empty(ui, t, listed);
            return;
        }
        let columns = IssueColumns { width, rule_w, category_w, ignored_w, ignored_column };
        let mut chosen: Option<u32> = None;
        let mut menu_for: Option<u32> = None;
        for issue in rows.iter().take(MAX_ROWS) {
            let (picked, menu) = self.issue_row(ui, t, issue, &columns);
            chosen = picked.or(chosen);
            menu_for = menu.or(menu_for);
        }
        issue_more(ui, t, rows.len().saturating_sub(MAX_ROWS));
        self.issue_marked(chosen.or(menu_for));
    }

    /// The right-click menu of a row: the ignore choices, Show Ignored Issues, and how the rows are arranged.
    fn issue_menu(&mut self, resp: &egui::Response, id: u32) {
        let t = Tokens::get(&resp.ctx);
        let mut picked: Option<MenuChoice> = None;
        let issue = self.ui.panes.issues.listed.as_ref().and_then(|l| l.issues.iter().find(|i| i.id == id).cloned());
        let show_ignored = self.ui.panes.issues.listed.as_ref().is_some_and(|l| l.show_ignored);
        let arrange = self.ui.panes.issues.arrange;
        let popup = egui::Popup::context_menu(resp);
        let popup = opened_again(popup, resp, &mut self.ui.panes.issues.menu);
        popup.show(|ui| {
            ui.set_width(200.0);
            let Some(issue) = &issue else { return };
            let rows = [
                ("Ignore This Issue", !issue.ignored, MenuChoice::Ignore { rule: false, on: true }),
                ("Ignore Rule", issue.ignored_by != "rule", MenuChoice::Ignore { rule: true, on: true }),
                ("Stop Ignoring This Issue", issue.ignored_by == "issue", MenuChoice::Ignore { rule: false, on: false }),
                ("Stop Ignoring Rule", issue.ignored_by == "rule", MenuChoice::Ignore { rule: true, on: false }),
                (if show_ignored { "Hide Ignored Issues" } else { "Show Ignored Issues" }, true, MenuChoice::ShowIgnored),
            ];
            for (label, enabled, choice) in rows {
                if menu_row(self, ui, &t, label, enabled, &format!("issues.menu.{}", label.replace(' ', ""))) {
                    picked = Some(choice);
                    ui.close();
                }
            }
            ui.separator();
            for how in [Arrange::Rules, Arrange::Rule, Arrange::Category, Arrange::Page] {
                let label = how.words();
                if menu_row(self, ui, &t, label, how != arrange, &format!("issues.menu.arrange.{}", how.word())) {
                    picked = Some(MenuChoice::Arrange(how));
                    ui.close();
                }
            }
        });
        let Some(choice) = picked else { return };
        let result = match choice {
            MenuChoice::Ignore { rule, on } => self.ignore_issue_command(rule, on),
            MenuChoice::ShowIgnored => self.show_ignored_command(None),
            MenuChoice::Arrange(how) => {
                self.ui.panes.issues.arrange = how;
                Ok(())
            }
        };
        if let Err(e) = result {
            self.set_notice(&crate::panes::alt_text::alt_words(&e));
        }
    }

    /// The fix of the row selected: its button, and what the button runs.
    fn issue_fix(&mut self, ui: &mut Ui, t: &Tokens, issue: &IssueView, fix: &FixView) {
        // An issue whose shape the drawing no longer has has nothing to fix.
        let enabled = issue.note.is_empty();
        let button = ui
            .horizontal(|ui| {
                ui.add_space(6.0);
                text_button(ui, t, fix.words(), enabled)
            })
            .inner;
        self.note("issues.fix", button.rect, enabled);
        if std::mem::take(&mut self.ui.panes.issues.reveal) {
            button.scroll_to_me(None);
        }
        if button.clicked() && enabled {
            self.run_issue_fix(issue, fix);
        }
    }

    /// Runs the fix of an issue. **Delete Connector** deletes the connector as Delete does; **Select Both** selects the shape and every shape it overlaps now. No fix runs by itself, and none
    /// changes the list: the next check does.
    fn run_issue_fix(&mut self, issue: &IssueView, fix: &FixView) {
        let result: diacraft_engine::Result<()> = match fix.action.as_str() {
            "delete_connector" => self.execute(&fix.command, &fix.params).map(|_| ()),
            "select_both" => self.execute("process.issue_shapes", &json!({"issue": issue.id})).map(|answer| {
                let shapes: Vec<u32> =
                    answer.get("shapes").and_then(Value::as_array).map(|l| l.iter().filter_map(whole).collect()).unwrap_or_default();
                if let Some(page) = answer.get("page").and_then(whole)
                    && self.current_page() != Some(page)
                {
                    let _ = self.execute("page.select", &json!({"id": page}));
                }
                self.select(&shapes);
            }),
            _ => return,
        };
        if let Err(e) = result {
            self.set_notice(&crate::panes::alt_text::alt_words(&e));
        }
    }

    /// The box that says the check found no issue: "No issues were found." with OK.
    pub(crate) fn no_issues_box(&mut self, ctx: &egui::Context, t: Tokens) {
        let card = crate::dialogs::ask::Card {
            id: "issues.none",
            heading: "No issues were found.",
            detail: "The drawing breaks none of the rules that are checked.",
            buttons: &[("OK", "issues.none.ok", true)],
            cancel: 0,
        };
        if self.show_card(ctx, t, &card).is_some() {
            self.ui.panes.issues.box_open = false;
        }
    }
}

fn whole(v: &Value) -> Option<u32> {
    v.as_u64().and_then(|n| u32::try_from(n).ok())
}

fn text(v: &Value, key: &str) -> String {
    v.get(key).and_then(Value::as_str).unwrap_or("").to_owned()
}

/// What `process.issues` answered, as the pane keeps it. A row with no `id` is left out.
pub(crate) fn listed_of(answer: &Value, generation: u64, revision: u64) -> Listed {
    let issues = answer
        .get("issues")
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .filter_map(|i| {
                    let id = i.get("id").and_then(whole)?;
                    let fix = i.get("fix").filter(|f| f.is_object()).map(|f| FixView {
                        action: text(f, "action"),
                        command: text(f, "command"),
                        params: f.get("params").cloned().unwrap_or(Value::Null),
                    });
                    Some(IssueView {
                        id,
                        rule: text(i, "description"),
                        category: text(i, "category"),
                        page: i.get("page").and_then(whole),
                        shape: i.get("shape").and_then(whole),
                        ignored: i.get("ignored").and_then(Value::as_bool).unwrap_or(false),
                        ignored_by: text(i, "ignored_by"),
                        note: text(i, "note"),
                        fix,
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    Listed {
        generation,
        revision,
        issues,
        ignored: answer.get("ignored").and_then(Value::as_u64).and_then(|n| usize::try_from(n).ok()).unwrap_or(0),
        show_ignored: answer.get("show_ignored").and_then(Value::as_bool).unwrap_or(false),
        last_validated: answer.get("last_validated").and_then(Value::as_str).map(str::to_owned),
        error: None,
    }
}

/// "1 issue", "5 issues".
fn counted(n: usize) -> String {
    if n == 1 { "1 issue".to_owned() } else { format!("{n} issues") }
}

/// When the drawing was last checked, as the person's local date and time in the system's regional words: the text as it is when it is no time.
fn checked_when(stored: &str) -> String {
    let at = stored
        .parse::<jiff::Timestamp>()
        .map_or_else(|_| stored.parse::<jiff::civil::DateTime>().ok(), |timestamp| Some(jiff::tz::TimeZone::system().to_datetime(timestamp)));
    match at.and_then(diacraft_engine::print::system_short_date_and_time) {
        Some((date, time)) => format!("{date} {time}"),
        None => diacraft_engine::shown(stored, 40),
    }
}

/// The status line: when the drawing was last checked, and how many issues are listed and ignored.
pub(crate) fn status_line(listed: &Listed) -> String {
    let shown = listed.issues.iter().filter(|i| !i.ignored).count();
    let tail = if listed.ignored == 0 { counted(shown) } else { format!("{}, {} ignored", counted(shown), listed.ignored) };
    match &listed.last_validated {
        Some(when) => format!("Last checked {}: {tail}", checked_when(when)),
        None => format!("Not checked yet: {tail}"),
    }
}

/// The rows in the order `how` says.
fn arranged(issues: &[IssueView], how: Arrange) -> Vec<&IssueView> {
    let mut rows: Vec<&IssueView> = issues.iter().collect();
    match how {
        Arrange::Rules => {}
        Arrange::Rule => rows.sort_by(|a, b| a.rule.cmp(&b.rule)),
        Arrange::Category => rows.sort_by(|a, b| a.category.cmp(&b.category)),
        Arrange::Page => rows.sort_by_key(|i| i.page.unwrap_or(u32::MAX)),
    }
    rows
}

/// The widths of the Rule, Category and Ignored columns, in points. The Category column takes the width of its widest text (the heading included) plus
/// 12 points, at most 38% of the pane; the Ignored column the width of its heading plus 12; the Rule column takes what is left. `category` is the width of
/// the widest Category text, `ignored` the width of the Ignored heading, `None` while that column is hidden.
fn column_widths(width: f32, category: f32, ignored: Option<f32>) -> (f32, f32, f32) {
    let category_w = (category + 12.0).min(width * 0.38);
    let ignored_w = ignored.map_or(0.0, |heading| heading + 12.0);
    let rule_w = (width - category_w - ignored_w).max(0.0);
    (rule_w, category_w, ignored_w)
}

/// One row of the right-click menu: drawn as the other panes' menus are, and answering whether it was clicked.
fn menu_row(app: &mut DiacraftApp, ui: &mut Ui, t: &Tokens, label: &str, enabled: bool, name: &str) -> bool {
    let (rect, row) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), if enabled { Sense::click() } else { Sense::hover() });
    widgets::name_button(&row, enabled, label);
    paint_button_bg(ui, rect, &row, enabled, false, t, 3);
    ui.painter().text(pos2(rect.left() + 12.0, rect.center().y), Align2::LEFT_CENTER, label, theme::font(size::LABEL), label_colour(t, enabled));
    app.note(name.to_owned(), rect, enabled);
    enabled && row.clicked()
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/panes/issues/tests.rs"]
mod tests;
