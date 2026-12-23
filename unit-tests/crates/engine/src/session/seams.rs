//! Constructors and setters of a session that the tests use: a session on a memory budget of its own or with a given drawing, the rule that follows an edit, and lower figures.

use diacraft_doc::Document;

use super::Session;
use crate::error::Result;
use crate::test_support::follow::FollowDouble;

impl Session {
    /// A session on a **budget of its own** (`crate::memory::Budget::private`), for the tests of a process that runs many of them (`cargo test` of the engine's `it` binary runs every test in one
    /// process: the process's budget is one, and a stencil that one test opens, or a file that another reads, would be charged to all). What the session holds, and the reads it makes, are counted in
    /// its own budget and in no other; a session made beside it to share its memory is [`Session::with_budget`] of `session.budget().clone()`. Test support (the `test-support` feature).
    pub fn isolated() -> Session {
        Session::with_budget(crate::memory::Budget::private())
    }

    /// Start an isolated test with a specified model, fresh history and the session's standard stencils, **on a memory budget of its own** (`Session::isolated`).
    /// Geometry and rendering fixtures can fix the paper and units independently of the regional New command.
    pub fn with_test_document(doc: Document) -> Result<Session> {
        Session::with_test_document_on(crate::memory::Budget::private(), doc)
    }

    /// [`Session::with_test_document`] **on `budget`**: the window's tests make theirs on the process's (`Budget::process`), as the program's session is, and the tests that share a
    /// process make a budget of their own.
    pub fn with_test_document_on(budget: crate::memory::Budget, doc: Document) -> Result<Session> {
        let mut session = Session::with_budget(budget);
        session.replace_document("test fixture", doc)?;
        Ok(session)
    }

    /// Makes the follow rules also do what `double` does, after the program's own rules: for the tests of what the session does with them.
    pub fn set_follow_double(&mut self, double: Option<FollowDouble>) {
        self.follow_hook.double = double;
    }

    /// Makes the rule of [`Session::set_follow_double`] say that it put the drawing back as it was.
    #[cfg(test)]
    pub(super) fn set_follow_put_back(&mut self, put_back: bool) {
        self.follow_hook.put_back = put_back;
    }

    /// Gives an Update of a master window caps of its own, lower than the design's, for the tests of what a refusal says.
    pub(crate) fn set_master_update_caps(&mut self, caps: crate::master_window::UpdateCaps) {
        self.master_update_caps = caps;
    }

    /// Gives the open document's history other limits: `steps` and `bytes` in each direction ([`crate::history::History::set_limits`]). A frontend that has less memory
    /// than the default is made for lowers them; a new or opened document starts with the defaults again.
    pub fn set_history_limits(&mut self, steps: usize, bytes: u64) {
        if let Some(state) = self.state.as_mut() {
            state.history.set_limits(steps, bytes);
            let cut = state.history.take_cut();
            Session::credit_history_cut(state, self.group.as_ref().map(|g| &g.start), &self.shadow, cut, false);
        }
        self.publish_held();
    }

    /// Publish the current work. A builder that can finish early may offer a Stop button
    /// for the duration of that phase. Headless commands have no window to update.
    #[cfg(test)]
    pub(crate) fn report_wizard_progress(&self, message: &str, can_stop: bool) {
        if let Some(progress) = &self.wizard_progress {
            progress.report(message, can_stop);
        }
    }

    /// What the session has told the process that it holds: [`Session::model_held`] as it was after the last edit, undo, redo, group, failed command, open or save, `0` with no
    /// document. The tests hold it to the count after every one of them; the process-wide handle reads the same figure.
    pub fn published_held(&self) -> u64 {
        self.published
    }
}
