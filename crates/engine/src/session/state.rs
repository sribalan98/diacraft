//! The open document and its undo history, and the file it was read from when it was opened from one.

use super::clipboard;
use super::held::Held;
use crate::draw::Clipboard;
use crate::file::OpenFile;
use crate::history::History;
use diacraft_doc::Document;
use std::collections::BTreeMap;
use std::sync::Arc;

/// The open document and its undo history, and the file it was read from when it was opened from one. A session holds one for each of its documents ([`side`](super::side)).
#[derive(Clone)]
pub(crate) struct State {
    pub(super) doc: Arc<Document>,
    pub(super) history: History,
    /// The file's path and bytes, shared by every snapshot of this state: `None` for a document made by `file.new`, and until
    /// it is first saved. A save replaces it with the file it wrote.
    pub(super) source: Option<OpenFile>,
    /// The document that the file (or, for a document never saved, the blank document `file.new` made) holds: the drawing is **unsaved** when
    /// the document is not this very allocation. Compared by pointer, so an edit and its undo are clean again, and no pass over the document
    /// is made to know (gaps F2).
    pub(super) clean: Arc<Document>,
    /// The document as reading `source`'s bytes gives it: the model a save compares the document with, to write what changed and keep the
    /// rest. `None` with no `source`.
    pub(super) baseline: Option<Arc<Document>>,
    /// The **high-water mark** of shape `ID`s, by page: the highest `ID` the session has given to a shape on the page (a drop, a connector). An
    /// `ID` that has been a shape's is not given again, though the shape was deleted or its drop undone: a formula that named it does
    /// not come to name another shape, and the writer does not meet a new shape where the file had a picture. Taken with the `ID`s in the
    /// page now and in the baseline by [`Session::id_floor`](super::Session::id_floor); it goes with the document, so a command that fails puts it back.
    pub(super) given_ids: BTreeMap<u32, u32>,
    /// What `edit.copy` and `edit.cut` put aside: the shapes of this document, with the masters they use, or the shapes of another drawing read from the system clipboard.
    /// It goes with the document, so a new or opened drawing starts with none, and a command that fails puts it back as it was.
    pub(super) clipboard: Option<Clipboard>,
    /// What a window read from another program, for `edit.paste_external`. It goes with the document, as the clipboard does.
    pub(super) incoming: Option<clipboard::Incoming>,
    /// What Paste as Hyperlink last made a link to, and how often in a row (`edit.paste_hyperlink`): the next link to the same goes a step further. It goes with
    /// the document, as the clipboard does.
    pub(super) linked: Option<clipboard::Linked>,
    /// **What the session holds of the model** ([`held`](super::held)): the document, its undo and redo steps and the documents a save keeps, by the allocations they hold between them, each
    /// once, and the characters of the strings. It is kept by what each edit adds and what each step let go of frees, so that no edit counts the drawing whole; it moves with the
    /// document and the history (a failed command puts it back with them), and an undo or a redo leaves it as it is (the documents are the same).
    pub(super) held: Held,
    /// What the count was when the file was opened: the drawing as the reader made it, which the file's own hold ([`OpenFile::held_bytes`]) holds already, by the reader's price. The
    /// session's hold is what the count has grown by since (edits, steps, the model a save keeps), so that the process counts the model once. `0` for a drawing that no file made.
    pub(super) opened: u64,
    /// What the model a save keeps (the baseline) holds that the drawing and its steps do not: a second model that shares nothing with them, made by the save and held until the next one.
    /// It is in the count and in the process's ledger (a read of another file must leave room for it), and the figure of an edit is **that much more**: the figure is what the drawing
    /// and its steps may hold, and a drawing is not refused a shape because it was saved. `0` before a save (the baseline is then the document that was opened).
    pub(super) baseline_extra: u64,
    /// Whether the count above includes the document a pending content stamp keeps (the drawing as it was read from a foreign file, [`crate::file::ContentStamp`]): it is a document the
    /// session holds beside the others, and the stamp lets go of it when it is made, which the count has not been told ([`State::note_read`]).
    pub(super) read_counted: bool,
    /// The document is a stencil that has no file yet ([`Session::be_an_untitled_stencil`](super::Session::be_an_untitled_stencil)). Once it is saved, its file says what it is.
    pub(super) untitled_stencil: bool,
}

impl State {
    /// Whether the file holds less than the drawing: the document is not the one it was written from, or the file, a scene of one page, holds no other page of it ([`OpenFile::lacks_pages`]).
    pub(super) fn is_unsaved(&self) -> bool {
        !Arc::ptr_eq(&self.doc, &self.clean) || self.source.as_ref().is_some_and(OpenFile::lacks_pages)
    }

    /// Notes whether the document the stamp keeps is still kept (`kept`): when it was counted and the stamp has been made since, it was let go of and the count has not taken from it what that
    /// freed, so it may be more than what is held, and is made again, whole, when it passes the figure.
    pub(super) fn note_read(&mut self, kept: bool) {
        if self.read_counted && !kept {
            self.read_counted = false;
            self.held.drifted = true;
        }
    }
}
