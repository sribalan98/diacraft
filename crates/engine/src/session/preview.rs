//! A command or a theme shown on a copy of the drawing before it is pressed.
//!
//! The same command, with the same parameters, runs on a session made from the drawing, so the preview is what the press makes. Nothing of the
//! session moves: no undo step, no revision, no unsaved mark, no journal entry, and the redo list stays. The copy is bounded as the theme preview
//! is: [`MAX_PREVIEW_SHAPES`] shapes on the page and [`PREVIEW_STEPS`] steps of recalculation.
//!
//! **Two steps, so that a window need not wait.** [`Session::prepare_preview`] is the cheap one: it counts the page's shapes up to the cap and takes
//! what the work will read of the session (the drawing is shared, not copied), and it gives a [`PreviewWork`]. [`PreviewWork::run`] is the one that
//! costs, the command or the theme applied on the copy: it holds nothing of the session, so it runs on any thread, and a window runs it on a thread of
//! its own and draws the result when it comes. [`Session::preview_command`] and [`Session::preview_theme`] are the two steps one after the other.

mod preview_work;
mod theme_work;

pub use preview_work::PreviewWork;

use std::sync::Arc;
use theme_work::ThemeWork;

use diacraft_doc::Document;
use serde_json::Value;

use super::{Session, State};
use crate::calc_index::SharedSteps;
use crate::error::{EngineError, Result, bad, failed, shown};
use crate::history::History;
use crate::theme::{self, Base, MAX_PREVIEW_SHAPES, PREVIEW_STEPS, PreviewRequest, shapes_up_to};

/// The id a refusal of a preview is said for.
const ID: &str = "preview.command";

/// The id a refusal of the preview of a theme is said for.
const THEME_ID: &str = "theme.preview";

/// The commands a menu or gallery previews. None opens a file or a dialog, so none is added without a reason.
pub const PREVIEWABLE_COMMANDS: [&str; 10] = [
    "shape.align",
    "shape.distribute",
    "shape.autospace",
    "shape.autoalign",
    "shape.autoalign_space",
    "shape.quick_style",
    "container.add",
    "container.style",
    "callout.insert",
    "page.relayout",
];

/// What a preview of a command is.
#[derive(Debug)]
pub enum CommandPreview {
    /// The drawing as a press of the command would leave it.
    Shown(Box<Document>),
    /// The page is past the preview's shapes or steps: words for the person. A press of the command still works.
    TooLarge(String),
}

/// What a preview is asked of.
#[derive(Clone, Copy, Debug)]
pub enum PreviewAsk<'a> {
    /// A theme, a variant or a colour set of the Design tab.
    Theme(&'a PreviewRequest),
    /// The command of a row or tile, one of [`PREVIEWABLE_COMMANDS`], with the params a press of it sends.
    Command { id: &'a str, params: &'a Value },
}

/// The preview of a command, made ready: a session that holds a copy of the drawing, and the command to run on it.
struct CommandWork {
    /// Boxed: a session is a couple of kilobytes, and the work travels to a thread.
    copy: Box<Session>,
    id: String,
    params: Value,
}

enum Work {
    Theme(ThemeWork),
    Command(CommandWork),
}

/// What preparing the preview of a command found.
enum Prepared {
    Work(CommandWork),
    /// The page is past the preview's shapes: words for the person.
    TooLarge(String),
}

impl CommandWork {
    /// The command run on the copy, within the preview's steps: the work that costs.
    fn run(mut self) -> Result<CommandPreview> {
        let _steps = SharedSteps::enter(PREVIEW_STEPS);
        match self.copy.execute(&self.id, &self.params) {
            Ok(_) => {
                self.copy.document().map(|doc| CommandPreview::Shown(Box::new(doc.clone()))).ok_or_else(|| failed(ID, "the copy lost its drawing"))
            }
            Err(problem) if past_the_steps(&problem) => {
                Ok(CommandPreview::TooLarge("the page is too large to preview in the time a preview may take: press it to see it".to_owned()))
            }
            Err(problem) => Err(problem),
        }
    }
}

impl Session {
    /// The cheap step of a preview of `ask` on `page`: what is refused at once is refused here (`Err`: words for the person, **empty where a press would refuse too**), and what is
    /// not is made ready to run on any thread ([`PreviewWork::run`]).
    pub fn prepare_preview(&self, page: u32, ask: PreviewAsk<'_>) -> std::result::Result<PreviewWork, String> {
        match ask {
            PreviewAsk::Theme(request) => {
                self.prepare_theme_preview(page, request).map(|work| PreviewWork(Work::Theme(work))).map_err(|problem| problem.to_string())
            }
            PreviewAsk::Command { id, params } => match self.prepare_command_preview(page, id, params) {
                Ok(Prepared::Work(work)) => Ok(PreviewWork(Work::Command(work))),
                Ok(Prepared::TooLarge(words)) => Err(words),
                Err(_) => Err(String::new()),
            },
        }
    }

    /// A copy of the drawing with `request` applied to `page`, as `theme.apply` or `theme.variant` would apply it, and **nothing changed**: no command is run, so there is no undo step, no
    /// revision and no unsaved mark, and the redo stack stays. A page past the preview's budget is refused in words.
    pub fn preview_theme(&self, page: u32, request: &PreviewRequest) -> Result<theme::Preview> {
        self.prepare_theme_preview(page, request)?.run()
    }

    fn prepare_theme_preview(&self, page: u32, request: &PreviewRequest) -> Result<ThemeWork> {
        let state = self.state.as_ref().ok_or_else(|| failed(THEME_ID, "no document open"))?;
        let choice = request.choice(&state.doc).map_err(|e| e.into_engine(THEME_ID))?;
        let base = if crate::odgfile::is_odg(self.source()) { Base::FilesDefault } else { Base::Root };
        theme::within_shapes(&state.doc, &[page]).map_err(|e| e.into_engine(THEME_ID))?;
        Ok(ThemeWork { doc: Arc::clone(&state.doc), page, choice, base })
    }

    /// The drawing that `id` with `params` would make of `page`, worked out on a copy, or why there is none: an error where a press would refuse,
    /// and [`CommandPreview::TooLarge`] past the preview's limits.
    pub fn preview_command(&self, page: u32, id: &str, params: &Value) -> Result<CommandPreview> {
        match self.prepare_command_preview(page, id, params)? {
            Prepared::Work(work) => work.run(),
            Prepared::TooLarge(words) => Ok(CommandPreview::TooLarge(words)),
        }
    }

    fn prepare_command_preview(&self, page: u32, id: &str, params: &Value) -> Result<Prepared> {
        if !PREVIEWABLE_COMMANDS.contains(&id) {
            return Err(bad(ID, format!("`{}` has no preview", shown(id))));
        }
        let state = self.state.as_ref().ok_or_else(|| failed(ID, "no document open"))?;
        let held = shapes_up_to(&state.doc, page, MAX_PREVIEW_SHAPES).ok_or_else(|| bad(ID, format!("there is no page {page}")))?;
        if held > MAX_PREVIEW_SHAPES {
            return Ok(Prepared::TooLarge(format!(
                "the page holds more than {MAX_PREVIEW_SHAPES} shapes, so no preview is made: press it to see it"
            )));
        }
        Ok(Prepared::Work(CommandWork { copy: Box::new(self.preview_copy(state)), id: id.to_owned(), params: params.clone() }))
    }

    /// A working copy of the drawing and of what a command reads of the session, with no history and no clipboard. The drawing is shared with this
    /// session, which holds it already, so only what the command adds is counted for the copy.
    fn preview_copy(&self, state: &State) -> Session {
        let mut copy = Session::working_copy_on(self.budget.clone());
        let mut copied = state.clone();
        copied.history = History::default();
        copied.clipboard = None;
        copied.incoming = None;
        copied.linked = None;
        copied.opened = copied.held.bytes;
        copied.read_counted = false;
        // The count of the edit guard holds the drawing again though it is shared: the copy's figure is that much more.
        copy.model_most = self.model_most.saturating_add(copied.held.bytes);
        copy.state = Some(copied);
        copy.apply_theme_to_new_shapes = self.apply_theme_to_new_shapes;
        copy.comment_author = self.comment_author.clone();
        copy.editing = self.editing.clone();
        copy.stencils = self.stencils.clone();
        copy.pin_clock(self.now());
        copy
    }
}

/// Whether a command was refused because its recalculation passed the steps.
fn past_the_steps(problem: &EngineError) -> bool {
    matches!(problem, EngineError::PastSteps { .. })
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/session/preview/tests.rs"]
mod tests;
