//! What the window does after a command: the notice it says and the state it follows.

use diacraft_engine::{EngineError, Result};
use diacraft_i18n::tl;
use serde_json::Value;

use crate::app::DiacraftApp;
use crate::dialogs::page_setup::Watch;

/// The most characters of the words of one step of a batch that are shown with the count after them: the status bar's notice is one line cut at its length, and the count is
/// never the part that is cut.
const MAX_STEP_CHARS: usize = 340;

/// What the answer of a command says in the status bar, and where the words stay.
struct Note {
    words: String,
    place: Place,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    /// About the window, or about something done.
    Window,
    /// About the drawing open: another drawing takes it away.
    Drawing,
    /// Why a lock, or a rule of the engine, passed over a shape: kept until the outermost command has ended, whatever window command wrapped the engine's.
    Kept,
}

impl DiacraftApp {
    /// Runs after one command, whatever its answer: retires the recovery of a clean save, clears the notice something done takes away,
    /// then says the command's names and follows the window state the answer changes.
    pub(super) fn after_command(&mut self, id: &str, params: &Value, result: &Result<Value>, growth: Option<Watch>) {
        // Something done takes away the notice it follows (`notice.rs`), before what this command says itself is put in its place.
        if result.is_ok() {
            #[cfg(not(target_arch = "wasm32"))]
            if matches!(id, "file.save" | "file.save_as") && !self.session().is_dirty() {
                self.retire_recovery();
            }
            self.notice_after_command(id);
        }
        if let Ok(value) = result {
            self.notes_of(id, params, value);
        }
        self.follow_command(id, params, result, growth);
    }

    /// Puts in the status bar what the command's answer says of itself, and notes what a stencil command changed.
    fn notes_of(&mut self, id: &str, params: &Value, value: &Value) {
        if id == "command.batch" {
            self.notes_of_batch(params, value);
        } else {
            self.say_window_words(id);
            for note in said_by(id, value) {
                self.say(note);
            }
            self.note_stencils(id, params, value);
        }
        // What the follow rules of the garden and panel said of an edit, in the status bar (`follow_notice.rs`): a batch's rules speak on its own answer.
        self.note_follow(value);
    }

    /// What each step of a batch said of itself, and what a stencil step changed, as if the step had been sent alone. The status bar shows the words of the first step that had some,
    /// and how many more had.
    fn notes_of_batch(&mut self, params: &Value, value: &Value) {
        let mut said = Vec::new();
        self.steps_of_batch(params, value, &mut said);
        // What the engine says of the whole batch (the `SETF` calls it dropped past the caps) is on the batch's own answer.
        said.extend(main_note(said_by("command.batch", value)));
        let more = said.len().saturating_sub(1);
        let Some(mut first) = said.into_iter().next() else { return };
        if more > 0 {
            first.words = format!("{} {}", cut(first.words), and_more(more));
        }
        self.say(first);
    }

    /// The notes of the steps of a batch with the params `params` and the answer `value`, one for each step that has words, in order; a batch in a batch is read the same way.
    fn steps_of_batch(&mut self, params: &Value, value: &Value, said: &mut Vec<Note>) {
        let steps = params.get("commands").and_then(Value::as_array).into_iter().flatten();
        let answers = value.get("results").and_then(Value::as_array).into_iter().flatten();
        for (step, answer) in steps.zip(answers) {
            let Some(id) = step.get("command").and_then(Value::as_str) else { continue };
            let params = step.get("params").unwrap_or(&Value::Null);
            if id == "command.batch" {
                self.steps_of_batch(params, answer, said);
                continue;
            }
            said.extend(main_note(said_by(id, answer)));
            self.note_stencils(id, params, answer);
        }
    }

    /// What a window command that wraps an engine one left to be said.
    fn say_window_words(&mut self, id: &str) {
        // What a picture inserted by the window command, or a change of the Org Chart tab, says of itself goes in the place of the notice the command took away.
        if matches!(id, "window.insertPicture" | "window.orgChartDo" | "window.dropFiles") {
            self.say_picture_note();
        }
        // So does what Change Shape left as it was, what Align's move locks held, what a group's lock kept in it, and why Auto Align left a selection.
        if matches!(
            id,
            "arrange.changeShape"
                | "arrange.align"
                | "arrange.convert_to_group"
                | "arrange.remove_from_group"
                | "operations.updateAlignmentBox"
                | "window.autoAlign"
                | "window.autoAlignAndSpace"
        ) && let Some(note) = self.ui.change_note.take()
        {
            self.set_notice(&note);
        }
        // So does why Feedback opened nothing (`help/feedback.rs`).
        if id == "app.feedback"
            && let Some(note) = self.ui.help.said.take()
        {
            self.set_notice(&note);
        }
        // So does what a doubling or a halving of connection points did (`edit/connectors/conn_edges.rs`).
        if id == "window.connectionPointsDo"
            && let Some(note) = self.ui.points_note.take()
        {
            self.set_notice(&note);
        }
    }

    fn say(&mut self, note: Note) {
        match note.place {
            Place::Window => self.set_notice(&note.words),
            Place::Drawing => self.set_drawing_notice(&note.words),
            Place::Kept => {
                self.set_notice(&note.words);
                self.ui.lock_note = Some(note.words);
            }
        }
    }

    /// Follows what a stencil command changed: the open stencils and their Quick Shapes.
    fn note_stencils(&mut self, id: &str, params: &Value, value: &Value) {
        match id {
            "stencil.open" => self.noted_stencil_open(params, value),
            "stencil.close" => self.noted_stencil_close(params),
            // The Quick Shapes of a stencil changed (by the window, a program or a batch): the list that holds them is read again.
            "stencil.add_quick" | "stencil.remove_quick" | "stencil.reset" => self.ui.stencils.forget_list(),
            _ => {}
        }
    }

    /// Follows in the window the state the command changed: a growth the view follows, a new or opened drawing, the selection after an undo,
    /// the page a duplicate shows, and the drawing's window settings.
    fn follow_command(&mut self, id: &str, params: &Value, result: &Result<Value>, growth: Option<Watch>) {
        if let (Ok(_), Some(growth)) = (result, growth) {
            self.settle_growth(growth);
        }
        if let Err(EngineError::Internal { cmd, msg }) = result {
            self.set_notice(&format!("internal error in `{cmd}`: {msg} (the document was left as it was; please report this bug)"));
        }
        if let (Ok(value), true) = (result, id == "file.new") {
            self.began_new_drawing(value);
        }
        // An Undo of a Delete or a Cut selects again what was selected for it, whatever route it came by.
        if let (Ok(value), "edit.undo") = (result, id) {
            self.select_after_undo(value);
        }
        // A copy of a page is the page on view (Duplicate This Page; the page tab's Duplicate): the way a page chosen by its tab is.
        if let (Ok(value), "page.duplicate") = (result, id)
            && let Some(copy) = value.get("id").and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok())
        {
            self.ui.page = Some(copy);
        }
        if let (Ok(value), true) = (result, id == "file.open") {
            let from = params.get("path").and_then(Value::as_str).map(std::path::Path::new);
            self.began_opened_drawing(value, from);
        }
        // The View settings are the drawing's: a command that changed its windows part (a box turned, an undo of one, a batch, a program's
        // `window.settings.set`) has the window show what the drawing shows now.
        self.followed_window_settings();
    }
}

/// What `value`, the answer of the command `id`, says, in the order the status bar takes it (the last stays).
fn said_by(id: &str, value: &Value) -> Vec<Note> {
    let mut said = Vec::new();
    let mut note = |words: &str, place: Place| said.push(Note { words: words.to_owned(), place });
    // The `SETF` calls an edit dropped past the caps ("dropped with a note") are said in the status bar, in the words the engine puts in the answer's notes: a person
    // who typed a call that sets itself off sees that it stopped, and why.
    if let Some(dropped) = value.get("setf_dropped").and_then(Value::as_u64) {
        note(&diacraft_engine::setf_dropped_words(dropped), Place::Window);
    }
    // What a command warns of on a drawing saved as an `.odg` (a shape or a connector the `.odg` save does not write yet) is in the status bar, where the
    // save's own refusal would show it too late.
    if matches!(id, "shape.drop" | "connector.add" | "connector.style")
        && let Some(warning) = value.get("warnings").and_then(Value::as_array).and_then(|w| w.first()).and_then(Value::as_str)
    {
        note(warning, Place::Drawing);
    }
    // A move that left a member or a callout a GUARD holds where it was says which, in the status bar: a person who dragged a container sees why
    // a shape stayed behind.
    if matches!(id, "shape.move" | "shape.move_by")
        && value.get("left").is_some()
        && let Some(guard) =
            value.get("notes").and_then(Value::as_array).and_then(|notes| notes.iter().filter_map(Value::as_str).find(|n| n.contains("GUARD")))
    {
        note(guard, Place::Window);
    }
    // A command a lock made pass over a shape (a move a shape's move locks held: a drag, an arrow key, Size & Position, Align; and every route of the other
    // Protection locks: a resize, a flip, a turn, a delete, a cut, a format, an ungroup) says why in the status bar, in the engine's words, once the
    // outermost command has ended: the window holds no rule of its own. A command a lock refused whole is no `Ok` answer but an error: its words
    // are shown by the caller, as for any refusal, with the selection kept and no dialog. Reverse Ends says as much of an end it left as it was.
    let left_alone = value.get("locked").is_some_and(Value::is_array)
        || (id == "connector.reverse_ends" && ["skipped", "geometry_kept"].iter().any(|key| value.get(*key).is_some()));
    if left_alone && let Some(says) = value.get("says").and_then(Value::as_str) {
        note(says, Place::Kept);
    }
    // The shapes that keep their own sketch setting when the drawing is switched, in the engine's words (`hand-drawn.md`).
    if id == "document.sketch"
        && let Some(says) = value.get("says").and_then(Value::as_str)
    {
        note(says, Place::Drawing);
    }
    said
}

/// The one note of an answer that the status bar is left showing: a kept one, else the last.
fn main_note(mut said: Vec<Note>) -> Option<Note> {
    let kept = said.iter().position(|note| note.place == Place::Kept);
    match kept {
        Some(at) => Some(said.swap_remove(at)),
        None => said.pop(),
    }
}

/// `words` cut to [`MAX_STEP_CHARS`], so that the count after them stays on the notice.
fn cut(words: String) -> String {
    if words.chars().count() <= MAX_STEP_CHARS {
        return words;
    }
    words.chars().take(MAX_STEP_CHARS).chain(std::iter::once('\u{2026}')).collect()
}

/// How many more steps of a batch had words.
fn and_more(more: usize) -> String {
    // i18n: After the words of the first command of a batch that had some: how many more commands of the batch had.
    tl!("(and {n} more)").replace("{n}", &more.to_string())
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/app/execute/tests.rs"]
mod tests;
