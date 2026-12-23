//! What a session lets go of to make room for a save of its drawing: the undo and redo steps, and then every other document but the drawing itself.

use std::sync::Arc;

use diacraft_doc::Document;

use super::{Session, held};

/// What a save may let go of, the least first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LetGo {
    /// The undo and redo steps.
    Steps,
    /// Those, the drawing as it was last saved, the one its file reads as and the one a pending content stamp keeps. A save then has no model to compare the drawing with, and writes the file whole.
    AllButTheDrawing,
}

impl Session {
    /// What the session would hold of the model with `what` let go of, counted whole. Nothing is changed.
    pub(crate) fn held_without(&self, what: LetGo) -> u64 {
        let Some(state) = self.state.as_ref() else { return 0 };
        let read = self.kept_read().filter(|_| what == LetGo::Steps);
        let mut docs: Vec<&Document> = vec![&*state.doc];
        if what == LetGo::Steps {
            docs.push(&*state.clean);
            docs.extend(state.baseline.as_deref());
            docs.extend(read.as_deref());
        }
        held::held_bytes_with_stand_ins(docs)
    }

    /// Lets go of `what`, **in the session and in what the running command put aside** ([`Session::let_go_in_shadow`]): what the snapshot still held would not be freed. It is then gone if the
    /// command fails, and the drawing is not: a drawing with changes that are not saved is still one.
    pub(crate) fn let_go(&mut self, what: LetGo) {
        // A stamp that waits to be made keeps the document it is made from: it is made now, unless that is the drawing.
        let kept = self.kept_read().zip(self.state.as_ref()).is_some_and(|(read, state)| !Arc::ptr_eq(&read, &state.doc));
        if what == LetGo::AllButTheDrawing && kept {
            self.content_stamp();
        }
        let aside = self.shadow.iter_mut().filter_map(|shadow| shadow.state.as_mut());
        for state in self.state.iter_mut().chain(aside) {
            state.let_go(what);
        }
        self.recount();
    }
}
