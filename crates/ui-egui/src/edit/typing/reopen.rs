//! The text editor a command closed, opened again when an Undo takes the command's step back (one Undo of a
//! Duplicate chosen while a shape's text was edited takes the copy away and opens the original's editor again).
//!
//! **It is the window's, not the drawing's.** For a step that closed an editor the window keeps the editor (the page, the shape and what was selected) with a mark of
//! the state the step left: how many steps Undo could take back, the step's name, and every page as it then was. Before an Undo the mark of the drawing as it is
//! is looked up. **The pages are compared by identity, not by what they hold**: a Save and a View setting are no step and leave them as they are, any step that
//! changes a page makes a new one, and an Undo or a Redo gives back the very pages a step left. At most [`MOST_KEPT`] are kept, the oldest going first. A command
//! joins by [`crate::commands::reopens_editor_on_undo`].

mod closed_editors;
mod mark;

pub(in crate::edit) use closed_editors::ClosedEditors;
use mark::Mark;

use diacraft_engine::doc::Owner;
use diacraft_engine::draw::text_edit_refusal;

use crate::app::DiacraftApp;

/// An editor that was open, as much as opening it again needs.
#[derive(Clone)]
pub(crate) struct Editor {
    page: u32,
    /// The shape whose text it edits: a member of the shape selected, when a group sends its text to one.
    shape: u32,
    selected: Vec<u32>,
}

/// What a command's step means for an editor: worked out before the command runs, and acted on after it.
pub(crate) enum EditorStep {
    /// The command closed this editor, and the step it makes keeps it. The revision before the command tells whether it made one.
    Keep { editor: Editor, revision: u64 },
    /// An Undo that takes back a step that closed this editor: it opens again.
    Reopen(Editor),
}

impl DiacraftApp {
    /// The editor command `id` is about to close, when an Undo of its step is to open it again. Asked while the editor is still open.
    pub(crate) fn editor_closed_by(&self, id: &str) -> Option<Editor> {
        if !crate::commands::reopens_editor_on_undo(id) {
            return None;
        }
        let open = self.open_text_selection()?;
        Some(Editor { page: open.page, shape: open.id, selected: self.ui.edit.selection().to_vec() })
    }

    /// Before command `id` runs, **after the open text was sent** (it makes a step of its own): the editor `closed` to keep with the command's step, or, for an
    /// Undo, the one that the step it takes back closed.
    pub(crate) fn editor_step(&self, id: &str, closed: Option<Editor>) -> Option<EditorStep> {
        if id == "edit.undo" {
            let now = Mark::of(&self.session)?;
            return self.ui.edit.closed_editors.closed_by(&now).cloned().map(EditorStep::Reopen);
        }
        closed.map(|editor| EditorStep::Keep { editor, revision: self.session.revision() })
    }

    /// After the command, with what [`DiacraftApp::editor_step`] said. A command that was refused (`done` is false), or that made no step, does nothing here.
    pub(crate) fn editor_stepped(&mut self, done: bool, step: Option<EditorStep>) {
        match step.filter(|_| done) {
            Some(EditorStep::Keep { editor, revision }) if self.session.revision() != revision => {
                if let Some(mark) = Mark::of(&self.session) {
                    self.ui.edit.closed_editors.keep(mark, editor);
                }
            }
            Some(EditorStep::Reopen(editor)) => self.open_editor_again(&editor),
            _ => {}
        }
    }

    /// Opens `editor` again: its page shown, what was selected selected, and the caret at the end of the text (the reference application's place for it is not
    /// known). Nothing happens when the shape is not there, its text cannot be edited, or the File view covers the drawing.
    fn open_editor_again(&mut self, editor: &Editor) {
        let editable = self.session.document().is_some_and(|doc| {
            doc.find_shape(Owner::Page(editor.page), editor.shape).is_some() && text_edit_refusal(doc, editor.page, editor.shape).is_none()
        });
        if !editable || self.ui.backstage.is_some() {
            return;
        }
        self.ui.page = Some(editor.page);
        self.ui.edit.gesture = None;
        // The outline of what the command made, which the Undo took away.
        self.ui.edit.after = None;
        self.select(&editor.selected);
        let end = self.text_chars(editor.page, editor.shape).unwrap_or(0);
        self.reopen_text(editor.page, editor.shape, Some((end, end)));
    }
}
