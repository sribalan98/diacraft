//! Refresh in the window: **Refresh All** and its menu, the question before a file is read,
//! the **Refresh Data** box, the refresh by the clock and the refresh in the browser.
//!
//! `docs/commands/data.md`, "Link Data and refresh in the window", gives the rules and the window commands. Every read and
//! every change is an engine command (`data.refresh`, `data.refresh_status`, `data.view`): the window asks, shows what they answer, and keeps
//! nothing of the data. The files are read beside the window's thread (`refresh/reading.rs`, and `refresh/due.rs` for the clock), except by the
//! command `window.refreshAll`, whose answer says what was read. A file the person did not pick in this session is read only with their yes, which the engine remembers by the
//! file's path; the refresh by the clock never asks, and a data set whose file is not yet trusted waits for a refresh the person makes. The
//! Configure Refresh box is `configure_refresh.rs`, and the pane that lists the conflicts of a refresh is `refresh_conflicts.rs`.

mod due;
mod order;
mod pick;
mod reading;
mod refresh_state;
mod run;

pub(crate) use refresh_state::RefreshState;

use due::Due;
use order::Order;
use pick::Pick;
use run::Run;
use std::collections::BTreeSet;
use std::sync::Arc;
use std::sync::mpsc::TryRecvError;
use std::time::Duration;

use diacraft_engine::file_access::ScopeHandle;
use diacraft_engine::{Result, shown};
use egui::{Align2, Context, Id, Key, Modifiers, Rect, RichText, Sense, Ui, vec2};
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::commands::{bad, flag as command_flag, optional_whole};
use crate::dialogs::ask::Card;
use crate::dialogs::shape_data::words;
use crate::features::data::file::{FileKind, Seen, Wanted};
use crate::features::data::reads::DataRead;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::{self, label_colour, paint_button_bg};

/// How often the window asks which data sets are due, by its own clock.
const CHECK_EVERY: Duration = Duration::from_secs(15);

/// The height of a row of the list, in points.
const ROW_H: f32 = 24.0;

/// The most characters of a name or a path the box repeats.
const NAME_CHARS: usize = 40;
const REASON_CHARS: usize = 300;
/// The most characters of a file's path the question shows whole. A longer path is cut in the middle, so that its beginning and the file's name both show.
const PATH_SHOWN: usize = 600;

/// The most boxes of unreadable data sets one refresh makes.
const MOST_FAILURES: usize = 64;

// What the Progress column says.
const READING: &str = "Reading";
const COMPLETED: &str = "Completed";
const UNABLE: &str = "Unable to connect";
const CANCELED: &str = "Canceled";
const SKIPPED: &str = "Skipped";
const NEEDS_FILE: &str = "Needs the file";

/// The most data sets the window lists.
const MOST_SETS: usize = 64;

/// What `data.refresh_status` says of one data set.
#[derive(Clone, Debug)]
struct Status {
    set: u32,
    name: String,
    path: Option<String>,
    listed: bool,
    refreshes: bool,
    needs_file: bool,
    trusted: bool,
    due: bool,
    time: Option<String>,
}

/// The Refresh Data box while it is open.
#[derive(Default)]
struct Dialog {
    selected: BTreeSet<u32>,
    order: Order,
    /// The rows of the list and the Show this dialog box on file open box as the last frame read them, for the window state.
    lines: Vec<Line>,
    on_open: bool,
}

/// One row of the list.
#[derive(Clone, Debug)]
struct Line {
    set: u32,
    name: String,
    last: String,
    progress: String,
}

/// A data set that could not be refreshed, for its box.
#[derive(Clone, Debug)]
struct Failure {
    name: String,
    reason: String,
}

/// The data sets a refresh in the browser still has to ask a file for, the chooser that is open, and the data set whose file is being read.
struct Web {
    queue: Vec<u32>,
    current: Option<Pick>,
    reading: Option<(u32, Asked)>,
}

/// A `data.refresh` whose files are being read: what it is given, and the read.
struct Asked {
    params: Value,
    read: DataRead,
}

/// What a press in the Refresh Data box asks for.
enum Press {
    Refresh,
    RefreshAll,
    Stop,
    Configure,
    Close,
    ShowOnOpen(bool),
    Order,
}

impl DiacraftApp {
    // ---------------------------------------------------------------------------------------------------------- what the engine says

    /// The data sets `data.refresh_status` lists, in the order of their tabs, and whether the drawing shows Refresh Data when it opens.
    fn refresh_status(&mut self) -> (Vec<Status>, bool) {
        let Ok(answer) = self.session.execute("data.refresh_status", &json!({})) else { return (Vec::new(), false) };
        let sets =
            answer.get("sets").and_then(Value::as_array).map(|list| list.iter().filter_map(status_of).take(MOST_SETS).collect()).unwrap_or_default();
        (sets, flag(&answer, "refresh_on_open"))
    }

    /// The rows of the list, in the order the box has chosen, and whether the drawing shows the box when it opens.
    fn refresh_lines(&mut self, order: Order) -> (Vec<Line>, bool) {
        let (status, on_open) = self.refresh_status();
        let mut lines: Vec<Line> = status
            .into_iter()
            .filter(|s| s.listed)
            .map(|s| Line {
                set: s.set,
                last: when_shown(s.time.as_deref()),
                progress: self.ui.refresh.progress.get(&s.set).copied().unwrap_or_default().to_owned(),
                name: s.name,
            })
            .collect();
        match order {
            Order::Tabs => {}
            Order::Name => lines.sort_by_key(|l| l.name.to_lowercase()),
            Order::NameBackwards => {
                lines.sort_by_key(|l| l.name.to_lowercase());
                lines.reverse();
            }
        }
        (lines, on_open)
    }

    // ---------------------------------------------------------------------------------------------------------- the commands

    /// `window.refreshAll`: refreshes every data set the list holds, asking first about the files not yet trusted. The files are read before it answers.
    pub(crate) fn refresh_all_command(&mut self) -> Result<Value> {
        let sets = self.sets_of_refresh_all()?;
        self.begin_refresh(sets, true)
    }

    /// Refresh All of the ribbon, pressed: as the command, but the window goes on while the files are read.
    pub(crate) fn press_refresh_all(&mut self) {
        if let Err(e) = self.sets_of_refresh_all().and_then(|sets| self.begin_refresh(sets, false)) {
            self.set_notice(&words(&e));
        }
    }

    fn sets_of_refresh_all(&mut self) -> Result<Vec<u32>> {
        let sets: Vec<u32> = self.refresh_status().0.into_iter().filter(|s| s.listed).map(|s| s.set).collect();
        if sets.is_empty() { Err(bad("window.refreshAll", "no data set is listed in Refresh Data")) } else { Ok(sets) }
    }

    /// `window.refreshData {set?, close?}`: opens the Refresh Data box, with the data set `set` selected. An open box stays as it is.
    pub(crate) fn refresh_data_command(&mut self, p: &Map<String, Value>) -> Result<()> {
        const ID: &str = "window.refreshData";
        if command_flag(ID, p, "close")?.unwrap_or(false) {
            self.ui.refresh.dialog = None;
            return Ok(());
        }
        let set = optional_whole(ID, p, "set")?;
        if let Some(set) = set
            && !self.refresh_status().0.iter().any(|s| s.set == set && s.listed)
        {
            return Err(bad(ID, format!("no data set listed in Refresh Data has id {set}")));
        }
        match self.ui.refresh.dialog.as_mut() {
            Some(open) => open.selected.extend(set),
            None => {
                let (lines, on_open) = self.refresh_lines(Order::Tabs);
                self.ui.refresh.dialog = Some(Dialog { selected: set.into_iter().collect(), order: Order::Tabs, lines, on_open });
            }
        }
        Ok(())
    }

    /// `window.autolinkAfterRefresh {on?}`: sets Autolink After Refresh, or turns it the other way. The window keeps it for the drawing on view.
    pub(crate) fn autolink_after_refresh_command(&mut self, p: &Map<String, Value>) -> Result<()> {
        const ID: &str = "window.autolinkAfterRefresh";
        let on = command_flag(ID, p, "on")?.unwrap_or(!self.ui.refresh.autolink);
        self.ui.refresh.autolink = on;
        Ok(())
    }

    /// Whether Autolink After Refresh can be ticked: there is a drawing.
    pub(crate) fn autolink_after_refresh_enabled(&self) -> std::result::Result<(), String> {
        if self.session.document().is_some() { Ok(()) } else { Err("no drawing is open".to_owned()) }
    }

    /// Whether Refresh All and Refresh Data can run: the drawing holds a data set.
    pub(crate) fn refresh_enabled(&self) -> std::result::Result<(), String> {
        self.command_enabled("data.refresh")
    }

    // ---------------------------------------------------------------------------------------------------------- a refresh the person asked for

    /// Starts the refresh of `sets`, in this order: in the browser by asking for each file; else by asking about the files not yet trusted, and then reading them. Answers `{asked: true}`
    /// while a question, the browser's chooser or a read is waited for, else what `data.refresh` answered. `at_once`, for a command: files that need no question are read before it answers.
    pub(crate) fn begin_refresh(&mut self, sets: Vec<u32>, at_once: bool) -> Result<Value> {
        if at_once {
            // What this reads and answers takes the place of a refresh that is still reading.
            self.ui.refresh.run.take_if(|run| run.reading.is_some());
        }
        if self.ui.refresh.run.is_some() || self.ui.refresh.web.is_some() {
            return Ok(json!({"asked": true}));
        }
        // The person's refresh comes before the clock's, which finds what is still due the next time it looks.
        self.ui.refresh.due = None;
        let status = self.refresh_status().0;
        let wanted: Vec<&Status> = sets.iter().filter_map(|id| status.iter().find(|s| s.set == *id)).collect();
        if self.hosting.host.is_some() {
            let mut queue = Vec::new();
            for s in wanted {
                if s.refreshes {
                    queue.push(s.set);
                } else {
                    self.ui.refresh.progress.insert(s.set, SKIPPED);
                }
            }
            if queue.is_empty() {
                return Ok(json!({"changed": false, "results": []}));
            }
            self.ui.refresh.web = Some(Web { queue, current: None, reading: None });
            return Ok(json!({"asked": true}));
        }
        let asking: Vec<(u32, String)> =
            wanted.iter().filter(|s| s.refreshes && !s.needs_file && !s.trusted).filter_map(|s| s.path.clone().map(|path| (s.set, path))).collect();
        let sets: Vec<u32> = wanted.iter().map(|s| s.set).collect();
        let (scope, asks) = (ScopeHandle::capture(), !asking.is_empty());
        self.ui.refresh.run = Some(Run { sets, asking, yes: Vec::new(), declined: Vec::new(), scope, reading: None });
        if !asks && at_once {
            return self.finish_refresh();
        }
        if !asks {
            self.read_refresh();
        }
        Ok(json!({"asked": true}))
    }

    /// Autolink After Refresh: the refresh also links the rows it adds, on the page on view.
    fn add_autolink(&mut self, params: &mut Value) {
        if !self.ui.refresh.autolink {
            return;
        }
        if let Some(page) = self.current_page() {
            params["autolink"] = json!(true);
            params["page"] = json!(page);
        }
    }

    /// What a refresh did, as the box and the window say it: each data set's progress, a box for each that could not be read (when `manual`), the Refresh Conflicts pane when a refresh left
    /// conflicts, and the Automatic Link wizard when Autolink After Refresh found no rules.
    fn refreshed(&mut self, answer: &Value, manual: bool) {
        let results = answer.get("results").and_then(Value::as_array).cloned().unwrap_or_default();
        let (mut done, mut rules_for) = (0_usize, None);
        for result in &results {
            let Some(set) = id_of(result, "set") else { continue };
            let name = result.get("name").and_then(Value::as_str).unwrap_or_default();
            let reason = result.get("reason").and_then(Value::as_str).unwrap_or_default();
            let word = match result.get("status").and_then(Value::as_str) {
                Some("completed") => {
                    done += 1;
                    COMPLETED
                }
                Some("failed") => {
                    if manual && self.ui.refresh.failures.len() < MOST_FAILURES {
                        self.ui.refresh.failures.push(Failure { name: name.to_owned(), reason: reason.to_owned() });
                    }
                    UNABLE
                }
                Some("needs_file") => NEEDS_FILE,
                Some(_) => SKIPPED,
                None => continue,
            };
            self.ui.refresh.progress.insert(set, word);
            if flag(result, "needs_rules") && rules_for.is_none() {
                rules_for = Some(set);
            }
        }
        if done > 0 {
            let sets = if done == 1 { "data set" } else { "data sets" };
            self.set_drawing_notice(&format!("Refreshed {done} {sets}."));
        }
        self.show_conflicts_after_refresh();
        if let Some(set) = rules_for {
            // The wizard is for the person to finish the rules: a refusal (one is open already) leaves the refresh as it is, which is right.
            let _ = self.execute("window.linkData", &json!({"set": set}));
        }
    }

    // ---------------------------------------------------------------------------------------------------------- the boxes

    /// The boxes of refreshing over the window, below the Data Selector, which Change Data Source opens over Configure Refresh.
    pub(crate) fn refresh_dialogs(&mut self, ctx: &Context, t: Tokens) {
        if self.ui.refresh.dialog.is_some() {
            self.refresh_data_dialog(ctx, t);
        }
        self.configure_refresh_dialogs(ctx, t);
        self.matching_row_dialog(ctx, t);
        self.refresh_cards(ctx, t);
        self.web_refresh_step(ctx);
    }

    /// The question about a file, and the box of a data set that could not be read: Skip Refresh goes on, and Stop All and More Info are
    /// greyed.
    fn refresh_cards(&mut self, ctx: &Context, t: Tokens) {
        self.skip_known_yes();
        if let Some((set, path)) = self.ui.refresh.run.as_ref().and_then(|run| run.asking.first().cloned()) {
            let heading = format!("Refresh reads {}. Read it?", path_shown(&path));
            let card = Card {
                id: "card_refresh_trust",
                heading: &heading,
                detail: "",
                buttons: &[("Read", "refresh_trust.read", true), ("Cancel", "refresh_trust.cancel", true)],
                cancel: 1,
            };
            match self.show_card(ctx, t, &card) {
                Some(0) => self.answer_trust(set, &path, true),
                Some(_) => self.answer_trust(set, &path, false),
                None => {}
            }
            return;
        }
        if let Some(failure) = self.ui.refresh.failures.first().cloned() {
            let heading = format!("{} could not be refreshed.", shown(&failure.name, NAME_CHARS));
            let detail = shown(&failure.reason, REASON_CHARS);
            let card = Card {
                id: "card_refresh_error",
                heading: &heading,
                detail: &detail,
                buttons: &[
                    ("Skip Refresh", "refresh_error.skip", true),
                    ("Stop All", "refresh_error.stop", false),
                    ("More Info", "refresh_error.more", false),
                ],
                cancel: 0,
            };
            if self.show_card(ctx, t, &card).is_some() {
                self.ui.refresh.failures.remove(0);
            }
        }
    }

    /// Two data sets of one file are asked about once: the engine trusts a file by its path.
    fn skip_known_yes(&mut self) {
        let Some(run) = self.ui.refresh.run.as_mut().filter(|run| run.reading.is_none()) else { return };
        let known: Vec<String> = run.yes.iter().map(|(_, path)| path.clone()).collect();
        let (known_now, still): (Vec<_>, Vec<_>) = std::mem::take(&mut run.asking).into_iter().partition(|(_, path)| known.contains(path));
        run.yes.extend(known_now);
        run.asking = still;
        if run.asking.is_empty() {
            self.read_refresh();
        }
    }

    /// The person answered the question about the file of data set `set`.
    fn answer_trust(&mut self, set: u32, path: &str, yes: bool) {
        let Some(run) = self.ui.refresh.run.as_mut() else { return };
        run.asking.retain(|(asked, _)| *asked != set);
        if yes {
            run.yes.push((set, path.to_owned()));
        } else {
            run.declined.push(set);
        }
        // The data sets that read the file just said yes to are covered by it, and when nothing is left to ask the refresh runs.
        self.skip_known_yes();
    }

    /// The Refresh Data box: the data sets with their last refresh and its progress, Refresh for the ones selected (Ctrl and a press select
    /// several), Refresh All, Stop (greyed unless files are being read), Configure..., Show this dialog box on file open, Close and Help.
    fn refresh_data_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut d) = self.ui.refresh.dialog.take() else { return };
        let (lines, on_open) = self.refresh_lines(d.order);
        d.lines.clone_from(&lines);
        d.on_open = on_open;
        d.selected.retain(|set| lines.iter().any(|l| l.set == *set));
        let web = self.hosting.host.is_some();
        // A question, the box of a data set that could not be read, Configure Refresh and the wizards are drawn over this box and take the keys first.
        let (covered, reads) = (self.refresh_box_covered(), self.refreshing_now());
        let screen = ctx.content_rect();
        let width = (screen.width() - 60.0).clamp(340.0, 580.0);
        let mut press = None;
        let mut seen = Seen::new();
        let mut show_on_open = on_open;
        let modal = egui::Modal::new(Id::unique("refresh_data_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            ui.add(egui::Label::new(RichText::new("Refresh Data").font(theme::font(size::TAB + 1.0)).color(t.text)).wrap());
            ui.add_space(8.0);
            draw_list(ui, &t, &mut d, &lines, screen.height(), &mut press, &mut seen);
            ui.add_space(8.0);
            buttons(ui, &d, (!lines.is_empty(), reads, web), &mut show_on_open, &mut press, &mut seen);
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if !covered && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            press = Some(Press::Close);
        }
        let ordered: Vec<u32> = lines.iter().map(|l| l.set).collect();
        let picked: Vec<u32> = ordered.iter().copied().filter(|set| d.selected.contains(set)).collect();
        if show_on_open != on_open && !web {
            press = Some(Press::ShowOnOpen(show_on_open));
        }
        match press {
            Some(Press::Close) => {}
            Some(Press::Order) => {
                d.order = d.order.next();
                self.ui.refresh.dialog = Some(d);
            }
            other => {
                self.ui.refresh.dialog = Some(d);
                if let Some(press) = other {
                    self.after_refresh_press(press, ordered, picked);
                }
            }
        }
    }

    /// Does what a press in the Refresh Data box asks for; the box is open again already.
    fn after_refresh_press(&mut self, press: Press, all: Vec<u32>, picked: Vec<u32>) {
        let outcome = match press {
            Press::Refresh => self.begin_refresh(picked, false).map(|_| ()),
            Press::RefreshAll => self.begin_refresh(all, false).map(|_| ()),
            Press::Stop => {
                self.stop_refresh();
                Ok(())
            }
            Press::Configure => match picked.first() {
                Some(set) => self.execute("window.configureRefresh", &json!({"set": set})).map(|_| ()),
                None => Ok(()),
            },
            Press::ShowOnOpen(on) => self.execute("data.view", &json!({"refresh_on_open": on})).map(|_| ()),
            Press::Close | Press::Order => Ok(()),
        };
        if let Err(e) = outcome {
            self.set_notice(&words(&e));
        }
    }

    // ---------------------------------------------------------------------------------------------------------- by the clock

    /// The refreshing of a frame: takes what was read for the refresh the person asked for, and refreshes by the clock. Runs before a frame draws anything.
    pub(crate) fn advance_refresh(&mut self, ctx: &Context) {
        self.advance_data_reads(ctx);
        self.take_refresh();
        // The browser cannot read a path.
        if self.hosting.host.is_none() {
            // The clock is the window's own: what it does is the person's, also in a frame that was handed a program's input. A file only a program said yes to is still read under that
            // program's roots, which the engine keeps with the yes.
            ScopeHandle::default().run_replay(|| self.run_automatic_refresh(ctx));
        }
    }

    /// The refresh by the clock: every [`CHECK_EVERY`] it refreshes the data sets that are due and whose files are trusted, one after another and one undo step each. It
    /// begins nothing and changes nothing while a box or a question is up, a text is being edited or the person's own refresh runs.
    fn run_automatic_refresh(&mut self, ctx: &Context) {
        let counting = self.session.document().is_some_and(|doc| doc.data_sets.iter().any(|set| set.settings().interval > 0));
        if !counting {
            self.ui.refresh.due = None;
            return;
        }
        let now = self.clock.now();
        if let Some(at) = self.ui.refresh.asked_at.filter(|_| self.ui.refresh.due.is_none()) {
            let waited = now.saturating_sub(at);
            if waited < CHECK_EVERY {
                ctx.request_repaint_after(CHECK_EVERY.saturating_sub(waited));
                return;
            }
        }
        if self.is_modal_open() || self.ui.edit.editing_text() || self.ui.refresh.run.is_some() {
            // Asked again in the next frame that is free.
            ctx.request_repaint_after(Duration::from_secs(1));
            return;
        }
        ctx.request_repaint_after(CHECK_EVERY);
        if self.ui.refresh.due.is_none() {
            self.ui.refresh.asked_at = Some(now);
            let due = self.refresh_status().0.into_iter().filter(|s| s.due && s.trusted && !s.needs_file).map(|s| s.set).collect();
            self.ui.refresh.due = Some(Due { sets: due, reading: None });
        }
        self.refresh_due_sets();
    }

    // ---------------------------------------------------------------------------------------------------------- when a drawing opens

    /// Show this dialog box on file open: a drawing that opens with the box ticked shows Refresh Data; nothing is read until the person presses Refresh.
    pub(crate) fn show_refresh_on_open(&mut self) {
        if self.hosting.host.is_some() {
            return;
        }
        let (lines, on_open) = self.refresh_lines(Order::Tabs);
        if on_open && !lines.is_empty() {
            self.ui.refresh.dialog = Some(Dialog { lines, on_open, ..Dialog::default() });
        }
    }

    // ---------------------------------------------------------------------------------------------------------- in the browser

    /// Asks the browser for the file of each data set in turn, and refreshes it with the file chosen.
    fn web_refresh_step(&mut self, ctx: &Context) {
        let Some(mut web) = self.ui.refresh.web.take() else { return };
        let Some(host) = self.hosting.host.clone() else { return };
        if let Some(pick) = web.current.take() {
            match pick.rx.try_recv() {
                Err(TryRecvError::Empty) => {
                    web.current = Some(pick);
                    ctx.request_repaint_after(Duration::from_millis(200));
                    self.ui.refresh.web = Some(web);
                    return;
                }
                Err(TryRecvError::Disconnected) | Ok(None) => {
                    self.ui.refresh.progress.insert(pick.set, CANCELED);
                }
                Ok(Some(path)) => web.reading = self.read_chosen(pick.set, &path, &host).map(|asked| (pick.set, asked)),
            }
        }
        // The next file is asked for once the one before has been read.
        if !self.take_chosen(&mut web) {
            self.ui.refresh.web = Some(web);
            return;
        }
        if !web.queue.is_empty() {
            let set = web.queue.remove(0);
            let kind = self
                .refresh_status()
                .0
                .into_iter()
                .find(|s| s.set == set)
                .and_then(|s| s.path)
                .map_or(FileKind::Text, |path| FileKind::of_path(&path));
            let wanted = if kind == FileKind::Workbook { Wanted::Workbook } else { Wanted::Text };
            web.current = Some(Pick { set, rx: host.choose(ctx, wanted.want()), host: Arc::clone(&host) });
        }
        if web.current.is_some() || !web.queue.is_empty() {
            self.ui.refresh.web = Some(web);
        }
    }

    // ---------------------------------------------------------------------------------------------------------- the window state

    /// What the window says of refreshing for the tests and the control channel: `null` for a box that is closed.
    pub(crate) fn refresh_state(&self) -> Value {
        let dialog = self.ui.refresh.dialog.as_ref().map_or(Value::Null, |d| {
            json!({
                "sets": d.lines.iter().map(|l| json!({"set": l.set, "name": l.name, "lastRefreshed": l.last, "progress": l.progress})).collect::<Vec<_>>(),
                "selected": d.selected.iter().copied().collect::<Vec<u32>>(),
                "order": d.order.word(),
                "showOnOpen": d.on_open,
            })
        });
        let asking = self
            .ui
            .refresh
            .run
            .as_ref()
            .and_then(|run| run.asking.first())
            .map(|(set, path)| json!({"set": set, "path": path, "words": format!("Refresh reads {}. Read it?", path_shown(path))}));
        let failures: Vec<Value> = self.ui.refresh.failures.iter().map(|f| json!({"name": f.name, "reason": f.reason})).collect();
        json!({
            "dialog": dialog,
            "asking": asking,
            "failures": failures,
            "autolink": self.ui.refresh.autolink,
            "reading": self.ui.refresh.sets_read(),
            "web": self.ui.refresh.web.as_ref().map(|w| json!({"queue": w.queue, "choosing": w.current.as_ref().map(|c| c.set)})),
            "configure": self.configure_refresh_state(),
            "conflicts": self.refresh_conflicts_state(),
        })
    }
}

/// A file's path as the question before it is read shows it: all of it up to [`PATH_SHOWN`] characters, and past them its beginning and its end with a cut between, so that the file's name
/// is always there to be read. A control character or a mark that reorders text shows as an escape (`shown`), so the text on the screen is the path that is read.
fn path_shown(path: &str) -> String {
    // An escape is up to ten characters long.
    let room = PATH_SHOWN.saturating_mul(10);
    let count = path.chars().count();
    if count <= PATH_SHOWN {
        return shown(path, room);
    }
    let half = PATH_SHOWN / 2;
    let head: String = path.chars().take(half).collect();
    let tail: String = path.chars().skip(count.saturating_sub(half)).collect();
    format!("{} ... {}", shown(&head, room), shown(&tail, room))
}

fn flag(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

pub(crate) fn id_of(v: &Value, key: &str) -> Option<u32> {
    v.get(key).and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok())
}

fn status_of(entry: &Value) -> Option<Status> {
    Some(Status {
        set: id_of(entry, "set")?,
        name: entry.get("name").and_then(Value::as_str).unwrap_or_default().to_owned(),
        path: entry.get("path").and_then(Value::as_str).map(str::to_owned),
        listed: flag(entry, "listed"),
        refreshes: flag(entry, "refreshes"),
        needs_file: flag(entry, "needs_file"),
        trusted: flag(entry, "trusted"),
        due: flag(entry, "due"),
        time: entry.get("time_refreshed").and_then(Value::as_str).map(str::to_owned),
    })
}

/// A time as a data set keeps it, `YYYY-MM-DDThh:mm:ss` in UTC, as the box shows it: the minute, in words that say the zone. A data set never read says Never.
fn when_shown(time: Option<&str>) -> String {
    match time {
        Some(text) if !text.is_empty() => match text.get(..16) {
            Some(minute) => format!("{} UTC", minute.replace('T', " ")),
            None => shown(text, NAME_CHARS),
        },
        _ => "Never".to_owned(),
    }
}

/// The heading and the rows of the list.
fn draw_list(ui: &mut Ui, t: &Tokens, d: &mut Dialog, lines: &[Line], screen_height: f32, press: &mut Option<Press>, seen: &mut Seen) {
    let width = ui.available_width();
    let (source_w, last_w) = (width * 0.40, width * 0.35);
    let columns = |rect: Rect| {
        let source = Rect::from_min_size(rect.min, vec2(source_w, rect.height()));
        let last = Rect::from_min_size(source.right_top(), vec2(last_w, rect.height()));
        let progress = Rect::from_min_max(last.right_top(), rect.right_bottom());
        [source, last, progress]
    };
    let (head, _) = ui.allocate_exact_size(vec2(width, ROW_H), Sense::hover());
    for ((cell, label), name) in columns(head).into_iter().zip(["Data Source", "Last Refreshed", "Progress"]).zip(["source", "last", "progress"]) {
        let response = ui.interact(cell, ui.scope_id().with(("refresh_heading", name)), Sense::click());
        widgets::name_button(&response, true, label);
        paint_button_bg(ui, cell, &response, true, false, t, 3);
        let clip = ui.painter().with_clip_rect(cell.shrink2(vec2(4.0, 0.0)).intersect(ui.clip_rect()));
        clip.text(egui::pos2(cell.left() + 6.0, cell.center().y), Align2::LEFT_CENTER, label, theme::font_strong(size::LABEL), t.text);
        seen.push((format!("refreshdata.heading.{name}"), cell, true));
        if response.clicked() && name == "source" {
            *press = Some(Press::Order);
        }
    }
    let height = (lines.len() as f32 * ROW_H).min((screen_height - 330.0).max(2.0 * ROW_H)).max(ROW_H);
    egui::ScrollArea::vertical().id_salt("refresh_data_rows").max_height(height).min_scrolled_height(height).show(ui, |ui| {
        for line in lines {
            let (rect, _) = ui.allocate_exact_size(vec2(width, ROW_H), Sense::hover());
            let response = ui.interact(rect, ui.scope_id().with(("refresh_row", line.set)), Sense::click());
            let on = d.selected.contains(&line.set);
            widgets::name_toggle(&response, true, on, &line.name);
            paint_button_bg(ui, rect, &response, true, on, t, 3);
            for (cell, text) in columns(rect).into_iter().zip([line.name.as_str(), line.last.as_str(), line.progress.as_str()]) {
                let clip = ui.painter().with_clip_rect(cell.shrink2(vec2(4.0, 0.0)).intersect(ui.clip_rect()));
                clip.text(egui::pos2(cell.left() + 6.0, cell.center().y), Align2::LEFT_CENTER, text, theme::font(size::LABEL), label_colour(t, true));
            }
            seen.push((format!("refreshdata.row.{}", line.set), rect, true));
            if response.clicked() {
                if ui.input(|i| i.modifiers.command) {
                    if !d.selected.remove(&line.set) {
                        d.selected.insert(line.set);
                    }
                } else {
                    d.selected.clear();
                    d.selected.insert(line.set);
                }
            }
        }
    });
}

/// One button of the box, noted as `name`. → whether it was pressed.
fn button(ui: &mut Ui, seen: &mut Seen, label: &str, name: &str, enabled: bool) -> bool {
    let b = ui.add_enabled(enabled, egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(96.0, 26.0)));
    seen.push((name.to_owned(), b.rect, enabled));
    b.clicked()
}

/// The buttons, the box that shows the dialog when a file opens, and Help and Close.
///
/// `any`: the list has a data set; `reads`: files are being read; `web`: the window is in a browser.
fn buttons(ui: &mut Ui, d: &Dialog, (any, reads, web): (bool, bool, bool), show_on_open: &mut bool, press: &mut Option<Press>, seen: &mut Seen) {
    ui.horizontal_wrapped(|ui| {
        if button(ui, seen, "Refresh", "refreshdata.refresh", !d.selected.is_empty() && !reads) {
            *press = Some(Press::Refresh);
        }
        if button(ui, seen, "Refresh All", "refreshdata.refresh_all", any && !reads) {
            *press = Some(Press::RefreshAll);
        }
        if button(ui, seen, "Stop", "refreshdata.stop", reads) {
            *press = Some(Press::Stop);
        }
        if button(ui, seen, "Configure...", "refreshdata.configure", !d.selected.is_empty()) {
            *press = Some(Press::Configure);
        }
    });
    ui.add_space(6.0);
    let tick =
        ui.add_enabled(!web, egui::Checkbox::new(show_on_open, RichText::new("Show this dialog box on file open").font(theme::font(size::LABEL))));
    seen.push(("refreshdata.show_on_open".to_owned(), tick.rect, !web));
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        widgets::dialog_help(ui, "refresh_data", None);
        if button(ui, seen, "Close", "refreshdata.close", true) {
            *press = Some(Press::Close);
        }
    });
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/features/data/refresh/tests.rs"]
mod tests;
