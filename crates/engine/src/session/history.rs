//! Undo and redo by whole-document snapshots.
//!
//! A step is the document as it was before an edit, and the edit's name. A document is a handful of shared lists (pages, masters, styles, themes) of
//! `Arc`s, so a step costs one pointer for each list the edit did not write to, and for the one it did, the chunk pointers of that list, the chunk
//! and the nodes on the way to what changed: not a copy of the document, and not of a page's shapes or connects.
//!
//! **The history is bounded by the bytes it holds as well as by steps** (`docs/commands/shapes.md`). Each step is **charged what it keeps that the
//! next version does not** (`odgfile::hold::unshared_bytes`, priced as the save gate prices what the history holds), and the oldest steps are let go
//! while the steps of a direction hold more than [`History::DEFAULT_BYTES`], whose doc gives the figure; the newest step is always kept. When steps
//! were let go for their bytes, **an undo past the ones that are left is refused in words** ([`History::undo_refusal`]): nothing is lost silently.

mod selected;

pub(crate) use selected::Selected;

use std::sync::Arc;

use diacraft_doc::Document;

use super::Session;

/// One step: the document before an edit, what the edit was called, what was selected for it if its Undo selects that again, and what the step keeps that the next version does not.
#[derive(Clone, Debug)]
struct Step {
    label: Arc<str>,
    doc: Arc<Document>,
    bytes: u64,
    selected: Option<Selected>,
    /// The title a Save As gave after this step's document was made: the document is called it when it is the drawing again.
    named: Option<Arc<str>>,
}

/// The undo and redo steps of a document.
///
/// Cloning is cheap enough to take before every command (a few thousand reference counts at the
/// limit), which is how a failed or panicking command is rolled back.
#[derive(Clone, Debug)]
pub struct History {
    undo: Vec<Step>,
    redo: Vec<Step>,
    limit: usize,
    byte_limit: u64,
    undo_bytes: u64,
    redo_bytes: u64,
    /// Whether steps were let go for the bytes they hold: the steps before the ones kept are gone for good.
    undo_cut: bool,
    redo_cut: bool,
    /// Whether undo steps were let go to keep **the drawing** within the memory a session may hold (the session's count, `session/held.rs`): the steps before the
    /// ones kept are gone for good. A drawing past what the session may hold keeps one step, or none.
    drawing_cut: bool,
    /// The documents of the steps that the history's **own** limits let go of (the steps and the bytes of a direction), kept until the session takes them ([`History::take_cut`]) so
    /// that it can take from its count of the memory it holds what they free, before they are dropped: a step that the history lets go of is not a recount of the drawing.
    cut: Vec<Arc<Document>>,
}

impl History {
    /// Most undo steps (and most redo steps) kept: the oldest go first.
    pub const DEFAULT_LIMIT: usize = 1_000;

    /// Most bytes the undo steps hold (and the redo steps, each alone): 192 MiB.
    ///
    /// A count of steps says nothing of memory: an edit that rewrites 5,000 members of a group (a member moved past the group's edge, the group
    /// refitted) leaves a step of about 20 MB of address space, which the price puts at about 41 MB (four such steps were priced
    /// 164,608,634 bytes), and a move of 4,096 shapes about 16 MB, so 1,000 such steps are 16 to 41 GB.
    ///
    /// **The figure comes from the 3 GB** of address space a drawing is held to (`docs/diacraft-format.md` 6.4; the child tests run under
    /// `ulimit -v 3000000`, 2.86 GiB). Beside the history the process holds the **model**, up to 960 MiB at the open of a `.diacraft` (1,344 MiB with
    /// no pictures; an edit grows it, to the figure of an edit); a **save**, which holds the model a second time and what a read holds beside it (the
    /// writer's gate counts them against 2.9 GB, with the history's measured bytes among them); the **snap reads** and indexes of a page (a few tens
    /// of MiB at the most a page holds); and the **render** (a frame of the window, 64 MiB at 4k, and the paths and glyphs it keeps, a few hundred
    /// MiB). The history is two directions, each bounded alone: 2 x 192 MiB = 384 MiB. 960 (model) + 384 (history) + 960 (a save's second model) +
    /// 300 (render and snap) is 2.54 GiB, under the 2.86 GiB of the child tests (a drawing of more is held by the figure of an edit and the save's
    /// own peak check, which refuse in words), with about 0.3 GiB to spare for the allocator, the stacks and a save's package. A step of the worst
    /// edit the commands allow (5,000 shapes of 4 KB: 20 MB) leaves room for 9 steps in a direction.
    pub const DEFAULT_BYTES: u64 = 192 * 1024 * 1024;

    /// The fewest steps any history keeps, whatever limit it is given.
    pub const MIN_STEPS: usize = 8;

    /// A history that keeps `limit` steps and `bytes` bytes in each direction: the oldest steps go first, and the newest is kept whatever it holds.
    pub fn with_limits(limit: usize, bytes: u64) -> Self {
        History {
            undo: Vec::new(),
            redo: Vec::new(),
            limit: limit.max(History::MIN_STEPS),
            byte_limit: bytes,
            undo_bytes: 0,
            redo_bytes: 0,
            undo_cut: false,
            redo_cut: false,
            drawing_cut: false,
            cut: Vec::new(),
        }
    }

    /// Most steps kept in each direction.
    pub fn limit(&self) -> usize {
        self.limit
    }

    /// Most bytes the steps of a direction may hold.
    #[cfg_attr(not(test), expect(dead_code, reason = "read by the engine's tests"))]
    fn byte_limit(&self) -> u64 {
        self.byte_limit
    }

    /// How many steps undo can take back.
    pub fn undo_len(&self) -> usize {
        self.undo.len()
    }

    /// How many steps redo can put again.
    pub fn redo_len(&self) -> usize {
        self.redo.len()
    }

    /// The bytes the undo steps hold, as they were charged.
    pub fn undo_bytes(&self) -> u64 {
        self.undo_bytes
    }

    /// The bytes the redo steps hold, as they were charged.
    pub fn redo_bytes(&self) -> u64 {
        self.redo_bytes
    }

    /// Gives the history other limits (a frontend with less memory lowers them): the steps held are kept, and the oldest let go if they are past the new ones.
    pub fn set_limits(&mut self, steps: usize, bytes: u64) {
        self.limit = steps.max(History::MIN_STEPS);
        self.byte_limit = bytes;
        self.trim();
    }

    /// The name of the step undo would take back.
    pub fn next_undo_label(&self) -> Option<&str> {
        self.undo.last().map(|s| &*s.label)
    }

    /// The name of the step redo would put again.
    pub fn next_redo_label(&self) -> Option<&str> {
        self.redo.last().map(|s| &*s.label)
    }

    /// Why there is nothing to undo, in words: no step was ever made, or the older steps were let go to keep the history, or the drawing, within its memory.
    pub fn undo_refusal(&self) -> String {
        if self.drawing_cut {
            "the older steps were let go to keep the drawing within its memory, and nothing before them can be undone".to_owned()
        } else if self.undo_cut {
            format!("the older steps were let go to keep the history within {}, and nothing before them can be undone", size_words(self.byte_limit))
        } else {
            "nothing to undo".to_owned()
        }
    }

    /// Why there is nothing to redo, in words (see [`History::undo_refusal`]).
    pub(crate) fn redo_refusal(&self) -> String {
        if self.redo_cut {
            format!("the farther steps were let go to keep the history within {}, and nothing beyond them can be redone", size_words(self.byte_limit))
        } else {
            "nothing to redo".to_owned()
        }
    }

    /// What was selected for the step undo would take back, if its Undo selects it again.
    pub(crate) fn next_undo_selected(&self) -> Option<&Selected> {
        self.undo.last().and_then(|s| s.selected.as_ref())
    }

    /// The document undo would go back to.
    pub(crate) fn next_undo_document(&self) -> Option<&Arc<Document>> {
        self.undo.last().map(|s| &s.doc)
    }

    /// The document redo would go on to.
    pub(crate) fn next_redo_document(&self) -> Option<&Arc<Document>> {
        self.redo.last().map(|s| &s.doc)
    }

    /// Save As called the document `title`, and is no step: each document the steps hold is called that when it is the drawing again. A title set by a later edit is a step of its own, and
    /// its undo gives this one back.
    pub(crate) fn name_documents(&mut self, title: &Arc<str>) {
        for step in self.undo.iter_mut().chain(&mut self.redo) {
            step.named = Some(Arc::clone(title));
        }
    }

    /// Records an edit named `label` that started from `before`, and left a step that holds `bytes`. A new edit ends the redo steps.
    pub(crate) fn record(&mut self, label: Arc<str>, before: Arc<Document>, bytes: u64) {
        self.record_selected(label, before, bytes, None);
    }

    /// [`History::record`] for a step that keeps what was selected for it, which the step is charged for beside `bytes`.
    pub(crate) fn record_selected(&mut self, label: Arc<str>, before: Arc<Document>, bytes: u64, selected: Option<Selected>) {
        let bytes = bytes.saturating_add(selected_bytes(selected.as_ref()));
        self.undo_bytes = self.undo_bytes.saturating_add(bytes);
        self.undo.push(Step { label, doc: before, bytes, selected, named: None });
        self.redo.clear();
        self.redo_bytes = 0;
        self.redo_cut = false;
        self.trim();
    }

    /// Takes back the newest undo step: `current` becomes a redo step that holds `redo_bytes`, and the name and the document
    /// to go back to are returned. `None`, with nothing changed, when there is no step.
    pub(crate) fn undo(&mut self, current: Arc<Document>, redo_bytes: u64) -> Option<(Arc<str>, Arc<Document>)> {
        let step = self.undo.pop()?;
        self.undo_bytes = self.undo_bytes.saturating_sub(step.bytes);
        // What was selected goes with the step to the other direction, so that an Undo after the Redo finds it again.
        let redo_bytes = redo_bytes.saturating_add(selected_bytes(step.selected.as_ref()));
        self.redo_bytes = self.redo_bytes.saturating_add(redo_bytes);
        self.redo.push(Step { label: Arc::clone(&step.label), doc: current, bytes: redo_bytes, selected: step.selected, named: None });
        self.trim();
        Some((step.label, titled(step.doc, step.named.as_ref())))
    }

    /// Puts again the newest redo step: the mirror of [`History::undo`].
    pub(crate) fn redo(&mut self, current: Arc<Document>, undo_bytes: u64) -> Option<(Arc<str>, Arc<Document>)> {
        let step = self.redo.pop()?;
        self.redo_bytes = self.redo_bytes.saturating_sub(step.bytes);
        let undo_bytes = undo_bytes.saturating_add(selected_bytes(step.selected.as_ref()));
        self.undo_bytes = self.undo_bytes.saturating_add(undo_bytes);
        self.undo.push(Step { label: Arc::clone(&step.label), doc: current, bytes: undo_bytes, selected: step.selected, named: None });
        self.trim();
        Some((step.label, titled(step.doc, step.named.as_ref())))
    }

    /// Lets go of the redo steps and gives their documents, for the session to take from its count what they free ([`Session::drop_redo_steps`]).
    pub(crate) fn drop_redo(&mut self) -> Vec<Arc<Document>> {
        self.redo_bytes = 0;
        self.redo_cut = false;
        self.redo.drain(..).map(|step| step.doc).collect()
    }

    /// Lets go of the oldest `n` undo steps (fewer if there are not so many), whatever they hold: what the session's count of the memory it holds decided before an edit was made
    /// (`session/held.rs`: the steps the limit of steps forces, and those that make room for the edit). Says nothing of it; [`History::mark_drawing_cut`] does when it was for memory.
    pub(crate) fn drop_oldest_undo(&mut self, n: usize) {
        let n = n.min(self.undo.len());
        let gone: u64 = self.undo.drain(..n).fold(0, |sum, step| sum.saturating_add(step.bytes));
        self.undo_bytes = self.undo_bytes.saturating_sub(gone);
    }

    /// Lets go of every step of both directions, to make room for the drawing: an undo then says so.
    pub(crate) fn let_go_of_all(&mut self) {
        self.drawing_cut |= !self.undo.is_empty();
        (self.undo, self.redo, self.cut) = (Vec::new(), Vec::new(), Vec::new());
        (self.undo_bytes, self.redo_bytes) = (0, 0);
    }

    /// Notes that undo steps were let go of to keep the drawing within its memory: an undo that finds none says so ([`History::undo_refusal`]).
    pub(crate) fn mark_drawing_cut(&mut self) {
        self.drawing_cut = true;
    }

    /// The documents of the steps the history's own limits let go of since the last call, oldest first: the session takes from its count what they free, and then drops them. (A
    /// history that nobody asks holds them; the session asks after every call that can cut.)
    pub(crate) fn take_cut(&mut self) -> Vec<Arc<Document>> {
        std::mem::take(&mut self.cut)
    }

    /// The documents the undo steps hold, oldest first: each is the document as it was before the edit that came next, and the newest is the one before the
    /// edit that made the document now. What an `.odg` save counts of the memory the history holds beside the drawing (`odgfile/hold.rs`).
    pub(crate) fn undo_documents(&self) -> impl Iterator<Item = &Arc<Document>> {
        self.undo.iter().map(|step| &step.doc)
    }

    /// The documents the redo steps hold, in the order they are kept: the last is the one an undo went back from, nearest to the document now, and the
    /// first the farthest from it.
    pub(crate) fn redo_documents(&self) -> impl Iterator<Item = &Arc<Document>> {
        self.redo.iter().map(|step| &step.doc)
    }

    /// The bytes the steps of both directions hold, as they were charged: what a count of the memory the session holds adds for its history.
    pub fn total_bytes(&self) -> u64 {
        self.undo_bytes.saturating_add(self.redo_bytes)
    }

    /// Lets the oldest steps go while there are more than the limit, and while the steps of a direction hold more than the bytes allowed (the newest stays). The documents of the
    /// steps that go are kept in `cut` until [`History::take_cut`].
    fn trim(&mut self) {
        let (limit, byte_limit) = (self.limit, self.byte_limit);
        for (steps, held, cut) in
            [(&mut self.undo, &mut self.undo_bytes, &mut self.undo_cut), (&mut self.redo, &mut self.redo_bytes, &mut self.redo_cut)]
        {
            let over = steps.len().saturating_sub(limit);
            if over > 0 {
                let mut gone = 0u64;
                for step in steps.drain(..over) {
                    gone = gone.saturating_add(step.bytes);
                    self.cut.push(step.doc);
                }
                *held = held.saturating_sub(gone);
            }
            shed(steps, held, cut, byte_limit, &mut self.cut);
        }
    }
}

impl Session {
    /// Lets go of the redo steps of the open document. It is for a frontend that takes back a step it made itself because the whole of it netted nothing (a slider dragged back to
    /// where its drag began): `edit.undo`, a person's way, keeps the step to redo, and this is not a command, so it is not journaled. Nothing else changes.
    pub fn drop_redo_steps(&mut self) {
        let Some(state) = self.state.as_mut() else { return };
        let cut = state.history.drop_redo();
        Session::credit_history_cut(state, None, &self.shadow, cut, false);
        // A cache of the session may still hold parts of what went (the reader index remembers a page), which the release above leaves in the count: it says that it may
        // be over what is held, and is made again whole when it passes the figure.
        state.held.drifted = true;
        self.publish_held();
    }
}

impl Default for History {
    fn default() -> Self {
        History::with_limits(History::DEFAULT_LIMIT, History::DEFAULT_BYTES)
    }
}

/// `doc` called `title`, and `doc` itself when it is called that already or no title is given.
fn titled(doc: Arc<Document>, title: Option<&Arc<str>>) -> Arc<Document> {
    match title {
        Some(title) if doc.title != *title => {
            let mut copy = Document::clone(&doc);
            copy.title = Arc::clone(title);
            Arc::new(copy)
        }
        _ => doc,
    }
}

/// A size in words: whole MiB, or bytes below one.
fn size_words(bytes: u64) -> String {
    let mib = bytes / (1024 * 1024);
    if mib > 0 { format!("{mib} MiB") } else { format!("{bytes} bytes") }
}

/// What the list `selected` costs a step: nothing for a step that keeps none.
fn selected_bytes(selected: Option<&Selected>) -> u64 {
    selected.map_or(0, Selected::bytes)
}

/// Lets the oldest of `steps` go while what they hold (`held`) is past `allowed`; the newest stays. Says in `cut` that steps went for their bytes, and gives their documents to `out`.
fn shed(steps: &mut Vec<Step>, held: &mut u64, cut: &mut bool, allowed: u64, out: &mut Vec<Arc<Document>>) {
    let mut dropped = 0;
    let mut left = *held;
    while left > allowed && dropped + 1 < steps.len() {
        left = left.saturating_sub(steps.get(dropped).map_or(0, |s| s.bytes));
        dropped += 1;
    }
    if dropped > 0 {
        out.extend(steps.drain(..dropped).map(|step| step.doc));
        *held = left;
        *cut = true;
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/session/history/tests.rs"]
mod tests;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../unit-tests/crates/engine/src/session/history/probes.rs"]
mod probes;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../unit-tests/crates/engine/src/session/history/fixtures.rs"]
mod fixtures;
