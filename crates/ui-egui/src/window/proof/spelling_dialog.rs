//! The Spelling window: F7 and Review, Spelling walk the drawing's misspelled and repeated words one by one.
//!
//! The window is thin: the walk is `spelling.next`, and every button is one command (`spelling.change`, `change_all`, `delete`, `delete_all`, `ignore_all` and
//! `dictionary.add_word`, and `spelling.ignore`), each of which is one undo step or none. Ignore passes on to the next word and changes nothing, and the check does not stop
//! at that place again while the drawing is open. While a word is
//! shown its page is on view and its shape's text is open for reading only, with the word selected (`edit/typing/text/review.rs`); the card stands on
//! the side away from the shape (`place.rs`).

mod act;
mod answer;
mod card;
mod place;

pub(crate) use act::Act;

use diacraft_engine::EngineError;
use egui::Vec2;
use serde_json::{Map, Value, json};

use answer::{Stop, move_end, stop_of, unchecked_of};
use place::{GAP, Side};

use crate::app::DiacraftApp;

/// How many suggestions the window asks for: the most the command gives.
const SUGGESTIONS: usize = 20;
/// The card's size before it has been drawn once, in points, for the place it takes first.
const FIRST_SIZE: Vec2 = Vec2::new(440.0, 340.0);

/// Where the walk is.
enum Stage {
    /// A call of the walk that found nothing and has more to read: the next frame goes on. `page` is the place of the page read, of `pages`.
    Searching {
        page: usize,
        pages: usize,
    },
    Found(Box<Stop>),
    Done {
        unchecked: Vec<(String, String)>,
        cut: bool,
    },
}

/// The window while it is open.
pub(crate) struct SpellingDialog {
    /// The drawing it walks (`ui.generation`): another drawing closes the window.
    drawing: u64,
    /// Where the next call of the walk starts, and where the walk ends (null until the first answer), both as `spelling.next` gives them.
    from: Value,
    until: Value,
    stage: Stage,
    /// The text of Change to.
    change_to: String,
    /// The custom dictionaries, the default first, when Add words to is shown.
    dictionaries: Vec<String>,
    add_to: usize,
    /// What a Change All or a Delete All said of the words it left, or why a word could not be saved.
    said: Option<String>,
    error: Option<String>,
    side: Side,
    size: Vec2,
    /// A stop just reached: its shape is brought into view and the card placed beside it, once the scene reads it.
    reveal: bool,
    /// Options, or the dictionaries, were open over the window: the word is checked again when they close.
    options_open: bool,
}

impl SpellingDialog {
    fn new(from: Value) -> SpellingDialog {
        SpellingDialog {
            drawing: 0,
            from,
            until: Value::Null,
            stage: Stage::Searching { page: 0, pages: 0 },
            change_to: String::new(),
            dictionaries: Vec::new(),
            add_to: 0,
            said: None,
            error: None,
            side: Side::default(),
            size: FIRST_SIZE,
            reveal: false,
            options_open: false,
        }
    }

    fn stop(&self) -> Option<&Stop> {
        match &self.stage {
            Stage::Found(stop) => Some(stop),
            _ => None,
        }
    }

    /// Whether `act` can be done now, and if not why.
    pub(crate) fn allows(&self, act: Act) -> Result<(), &'static str> {
        if act == Act::Cancel {
            return Ok(());
        }
        let Some(stop) = self.stop() else { return Err("the check is not at a word") };
        match act {
            Act::Ignore | Act::IgnoreAll | Act::Add | Act::Cancel => Ok(()),
            _ if stop.locked => Err("the text of this shape is locked"),
            Act::Change | Act::ChangeAll if stop.repeated => Err("a repeated word is deleted, not changed"),
            Act::Change | Act::ChangeAll if self.change_to.is_empty() => Err("there is nothing to change to"),
            Act::Delete | Act::DeleteAll if !stop.repeated => Err("only a repeated word is deleted"),
            _ => Ok(()),
        }
    }
}

impl DiacraftApp {
    /// `window.spelling`: opens the window where the check starts by itself.
    pub(crate) fn spelling_command(&mut self) -> diacraft_engine::Result<()> {
        self.open_spelling(None).map_err(|msg| EngineError::Failed { cmd: "window.spelling".to_owned(), msg })
    }

    /// `window.spellingAct {action, to?}`.
    pub(crate) fn spelling_act_command(&mut self, p: &Map<String, Value>) -> diacraft_engine::Result<()> {
        const ID: &str = "window.spellingAct";
        let bad = |msg: String| EngineError::BadParams { cmd: ID.to_owned(), msg };
        let words: Vec<&str> = Act::NAMES.iter().map(|(word, _)| *word).collect();
        let act = p
            .get("action")
            .and_then(Value::as_str)
            .and_then(Act::from_name)
            .ok_or_else(|| bad(format!("`action` is one of: {}", words.join(", "))))?;
        let to = match p.get("to") {
            None | Some(Value::Null) => None,
            Some(Value::String(to)) => Some(to.clone()),
            Some(_) => return Err(bad("`to` must be text".to_owned())),
        };
        self.spelling_act(act, to).map_err(|msg| EngineError::Failed { cmd: ID.to_owned(), msg })
    }

    /// Whether the Spelling window is open. For tests and agents.
    pub fn spelling_dialog_open(&self) -> bool {
        self.ui.proof.spelling.is_some()
    }

    /// Opens the window, after what is typed in an open text is sent. The check starts at `from`: a place `{page, id, at}`, else the first shape selected on the
    /// page on view, else its first shape. A window that is open stays.
    pub(crate) fn open_spelling(&mut self, from: Option<Value>) -> Result<(), String> {
        if self.ui.proof.spelling.is_some() {
            return Ok(());
        }
        if self.session().document().is_none() {
            return Err("no document open".to_owned());
        }
        self.commit_pending_text();
        let from = match from {
            Some(from) => from,
            None => self.walk_start().ok_or("the drawing has no page")?,
        };
        self.ui.backstage = None;
        let mut dialog = SpellingDialog::new(from);
        dialog.drawing = self.ui.generation;
        dialog.dictionaries = self.custom_dictionary_names();
        self.ui.proof.spelling = Some(dialog);
        Ok(())
    }

    /// Where the check starts when it is not told.
    fn walk_start(&mut self) -> Option<Value> {
        let page = self.current_page()?;
        let selected = self.ui.edit.selection_page() == Some(page);
        let id = if selected { self.ui.edit.selection().first().copied() } else { None };
        // A shape the page does not have starts the walk at the page's first shape.
        Some(json!({"page": page, "id": id.unwrap_or(0), "at": 0}))
    }

    /// Closes the window and the reading view of the shape, keeping every change made.
    pub(crate) fn close_spelling(&mut self) {
        if self.ui.proof.spelling.take().is_some() {
            self.close_review();
        }
    }

    /// The names of the person's custom dictionaries, the default first.
    fn custom_dictionary_names(&mut self) -> Vec<String> {
        let Ok(list) = self.session.execute("dictionary.list", &json!({})) else { return Vec::new() };
        let mut dictionaries: Vec<(bool, String)> = list
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|d| Some((d.get("default").and_then(Value::as_bool) != Some(true), d.get("name")?.as_str()?.to_owned())))
            .collect();
        dictionaries.sort_by_key(|(not_default, _)| *not_default);
        dictionaries.into_iter().map(|(_, name)| name).collect()
    }

    /// Does `act` as a press of its button does.
    pub(crate) fn spelling_act(&mut self, act: Act, to: Option<String>) -> Result<(), String> {
        let Some(mut dialog) = self.ui.proof.spelling.take() else { return Err("the Spelling window is not open".to_owned()) };
        if let Some(to) = to {
            dialog.change_to = to;
        }
        if let Err(why) = dialog.allows(act) {
            self.ui.proof.spelling = Some(dialog);
            return Err(why.to_owned());
        }
        if act == Act::Cancel {
            self.close_review();
            return Ok(());
        }
        dialog.error = None;
        let done = self.perform(&mut dialog, act);
        if let Err(why) = &done {
            dialog.error = Some(why.clone());
        }
        self.ui.proof.spelling = Some(dialog);
        done
    }

    /// Runs the command of `act` at the word the window is at, and goes on.
    fn perform(&mut self, dialog: &mut SpellingDialog, act: Act) -> Result<(), String> {
        let Some(stop) = dialog.stop().cloned() else { return Ok(()) };
        // The reading view holds the text as it was: it closes before the text changes under it.
        self.close_review();
        let shown = json!({"page": stop.page, "id": stop.id, "start": stop.start, "end": stop.end, "word": stop.word});
        match act {
            Act::Ignore => {
                let mut params = shown;
                params["nth"] = json!(stop.nth);
                self.run_for_spelling("spelling.ignore", &params)?;
                self.pass_over(dialog);
            }
            Act::Cancel => self.pass_over(dialog),
            Act::IgnoreAll => {
                self.run_for_spelling("spelling.ignore_all", &json!({"word": stop.word}))?;
                self.pass_over(dialog);
            }
            Act::Add => {
                let mut params = Map::from_iter([("word".to_owned(), json!(stop.word))]);
                if let Some(name) = dialog.dictionaries.get(dialog.add_to).filter(|_| dialog.dictionaries.len() > 1) {
                    params.insert("dictionary".to_owned(), json!(name));
                }
                let answer = self.run_for_spelling("dictionary.add_word", &Value::Object(params))?;
                if let Some(why) = answer["save_error"].as_str() {
                    dialog.said = Some(format!("the word was added for now and could not be saved: {why}"));
                }
                self.pass_over(dialog);
            }
            Act::Change => {
                let mut params = shown;
                params["to"] = json!(dialog.change_to);
                let answer = self.run_for_spelling("spelling.change", &params)?;
                self.go_on_at(dialog, &stop, answer["end"].as_u64());
            }
            Act::Delete => {
                let answer = self.run_for_spelling("spelling.delete", &shown)?;
                self.go_on_at(dialog, &stop, answer["end"].as_u64());
            }
            Act::ChangeAll => {
                let params = json!({"word": stop.word, "to": dialog.change_to, "resume": dialog.from, "until": dialog.until});
                self.replace_every("spelling.change_all", &params, dialog)?;
            }
            Act::DeleteAll => {
                let params = json!({"word": stop.word, "resume": dialog.from, "until": dialog.until});
                self.replace_every("spelling.delete_all", &params, dialog)?;
            }
        }
        Ok(())
    }

    fn run_for_spelling(&mut self, id: &str, params: &Value) -> Result<Value, String> {
        self.execute(id, params).map_err(|e| e.to_string())
    }

    /// Change All or Delete All: the walk goes on where the answer says the text now has it, and what it left on locked layers is said.
    fn replace_every(&mut self, id: &str, params: &Value, dialog: &mut SpellingDialog) -> Result<(), String> {
        let answer = self.run_for_spelling(id, params)?;
        for (slot, key) in [(&mut dialog.from, "resume"), (&mut dialog.until, "until")] {
            if let Some(moved) = answer.get(key) {
                *slot = moved.clone();
            }
        }
        dialog.said = answer["says"].as_str().map(str::to_owned);
        self.pass_over(dialog);
        Ok(())
    }

    /// The walk goes on from `end`, the character after the change in the shape of `stop`.
    fn go_on_at(&mut self, dialog: &mut SpellingDialog, stop: &Stop, end: Option<u64>) {
        if let Some(end) = end.and_then(|end| usize::try_from(end).ok()) {
            let resume = dialog.from.clone();
            move_end(&mut dialog.until, &resume, stop.end, end);
            if let Some(from) = dialog.from.as_object_mut() {
                from.insert("at".to_owned(), end.into());
            }
        }
        self.pass_over(dialog);
    }

    /// Passes on from the word the window is at, to look for the next: the one place where the walk leaves an occurrence behind.
    fn pass_over(&mut self, dialog: &mut SpellingDialog) {
        dialog.stage = Stage::Searching { page: 0, pages: 0 };
        dialog.change_to.clear();
    }

    /// One call of the walk, and what it found: the word to show, the pages read so far or the end.
    fn search_spelling(&mut self, ctx: &egui::Context, dialog: &mut SpellingDialog) {
        let mut params = Map::from_iter([("from".to_owned(), dialog.from.clone()), ("suggestions".to_owned(), json!(SUGGESTIONS))]);
        if !dialog.until.is_null() {
            params.insert("until".to_owned(), dialog.until.clone());
        }
        let answer = match self.session.execute("spelling.next", &Value::Object(params)) {
            Ok(answer) => answer,
            Err(e) => {
                dialog.error = Some(e.to_string());
                dialog.stage = Stage::Done { unchecked: Vec::new(), cut: false };
                return;
            }
        };
        if let Some(stop) = stop_of(&answer["found"]) {
            dialog.from = answer["resume"].clone();
            dialog.until = answer["until"].clone();
            dialog.change_to = if stop.repeated { String::new() } else { stop.suggestions.first().unwrap_or(&stop.word).clone() };
            self.open_review(stop.page, stop.id, stop.start, stop.end);
            dialog.stage = Stage::Found(Box::new(stop));
            dialog.reveal = true;
        } else if answer["more"] == json!(true) {
            dialog.from = answer["resume"].clone();
            dialog.until = answer["until"].clone();
            let pages = self.session.document().map_or(0, |doc| doc.pages.len());
            let page = dialog.from["page_index"].as_u64().and_then(|n| usize::try_from(n).ok()).unwrap_or(0);
            dialog.stage = Stage::Searching { page, pages };
        } else {
            self.close_review();
            dialog.stage = Stage::Done { unchecked: unchecked_of(&answer), cut: answer["cut"] == json!(true) };
        }
        ctx.request_repaint();
    }

    /// Checks the word again after Options or the dictionaries changed what is wrong.
    fn check_again(&mut self, dialog: &mut SpellingDialog) {
        dialog.dictionaries = self.custom_dictionary_names();
        dialog.add_to = 0;
        if let Some((start, from)) = dialog.stop().map(|s| s.start).zip(dialog.from.as_object_mut()) {
            from.insert("at".to_owned(), start.into());
            self.close_review();
            self.pass_over(dialog);
        }
    }

    /// Brings the shape of a stop just reached into view and picks the side the card takes, once the scene reads the page.
    fn reveal_stop(&mut self, ctx: &egui::Context, dialog: &mut SpellingDialog) {
        let Some((page, id)) = dialog.stop().map(|s| (s.page, s.id)) else {
            dialog.reveal = false;
            return;
        };
        self.ensure_scene(page);
        let Some(corners) = self.scene_corners(id) else {
            // A shape the scene does not read (a member of a group set to group only) stays where it is.
            dialog.reveal = false;
            return;
        };
        let screen = ctx.content_rect();
        let mut middle = None;
        self.with_view(|view, area| {
            let points = corners.map(|p| view.to_screen(area, p));
            middle = Some(egui::Rect::from_points(&points).center());
        });
        let Some(middle) = middle else { return };
        dialog.side = place::side_for(screen, dialog.size, middle);
        self.reveal_selection_clear_of(Some(dialog.side.rect(screen, dialog.size).expand(8.0)));
        dialog.reveal = false;
    }

    /// One frame of the window: the walk when it has more to read, the view of the word it is at, and the card with what a press on it chose.
    pub(crate) fn spelling_dialog(&mut self, ctx: &egui::Context, t: crate::window::theme::Tokens) {
        let Some(mut dialog) = self.ui.proof.spelling.take() else { return };
        // Its places are of the drawing it opened on.
        if dialog.drawing != self.ui.generation {
            self.close_review();
            return;
        }
        // Options and the dictionaries stand over the card; what they change is read when they close.
        let covered = self.ui.options_dialog.is_some() || self.ui.proof.dictionaries.is_some();
        if covered {
            dialog.options_open = true;
        } else if std::mem::take(&mut dialog.options_open) {
            self.check_again(&mut dialog);
        }
        if !covered && matches!(dialog.stage, Stage::Searching { .. }) {
            self.search_spelling(ctx, &mut dialog);
        }
        if dialog.reveal {
            self.reveal_stop(ctx, &mut dialog);
        }
        let pressed = card::show(self, ctx, t, &mut dialog, covered);
        self.ui.proof.spelling = Some(dialog);
        match pressed {
            Some(card::Pressed::Act(act)) => {
                // A refusal is said in the card.
                let _ = self.spelling_act(act, None);
            }
            Some(card::Pressed::Options) => {
                if let Err(e) = self.execute("window.proofingOptions", &json!({})) {
                    self.set_notice(&e.to_string());
                }
            }
            Some(card::Pressed::Close) => self.close_spelling(),
            None => {}
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/window/proof/spelling_dialog/tests.rs"]
mod tests;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../../unit-tests/crates/ui-egui/src/window/proof/spelling_dialog/seams.rs"]
mod seams;
