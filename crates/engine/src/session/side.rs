//! The documents of a session: the drawing, the stencils open for editing and the master windows, with one of them active.
//!
//! The active document's state and caches are the session's own fields, so every command works on it as it always did. The others are parked here,
//! each with the caches that belong to it (the calc index, the routing scenes and the page index), and a switch swaps the two. A session with no side
//! document holds no slot at all, so nothing here costs it anything.

mod caches;
mod carry;
mod editable;
mod id;
mod snapshot;
mod windows;

pub use editable::EditableStencil;
pub use windows::MasterWindow;

use caches::Caches;
use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_doc::Document;

use super::held::Held;
use super::{Session, State};

use crate::error::{Result, failed, shown};
use crate::file::OpenFile;
use crate::history::History;
use crate::stencil::MAX_OPEN_STENCILS;

pub(crate) use id::{DocId, DocKind};
pub(super) use snapshot::SideSnapshot;

/// The most master windows open at once.
pub(crate) const MAX_MASTER_WINDOWS: usize = 8;

/// The most undo steps a side document's history keeps.
pub(crate) const SIDE_HISTORY_STEPS: usize = 200;

/// The most bytes of undo steps a side document's history keeps, in each direction.
pub(crate) const SIDE_HISTORY_BYTES: u64 = 32 * 1024 * 1024;

/// Why a master window refuses `file.save` and `file.save_as`.
pub(crate) const SAVE_WORDS: &str = "A master window is saved with its drawing: close it with Update or not, then save the drawing.";

/// Why `file.new` and `file.open` are refused while a master window of the drawing is open.
pub(crate) const REPLACE_WORDS: &str = "A master window of this drawing is open: close it with Update or not, then open another drawing.";

/// Why `file.new` and `file.open` are refused while a master window is the active document.
pub(crate) const ACTIVE_WORDS: &str = "A master window is active: close it with Update or not, then open another drawing.";

/// Why a page command is refused in a master window.
pub(crate) const PAGES_WORDS: &str = "A master window has exactly one page: add, copy, move and delete pages in the drawing.";

/// What a side document is called and where it came from.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct SideInfo {
    /// The name the window shows.
    pub title: String,
    /// For a master window, the document the master belongs to: the drawing or an editable stencil.
    pub owner: Option<DocId>,
    /// For a master window, the master's `ID` in its owner.
    pub master: Option<u32>,
}

/// One document of the session. The active one's state and caches are the session's, so both are `None` here.
struct Slot {
    id: DocId,
    info: SideInfo,
    state: Option<State>,
    caches: Option<Caches>,
}

/// The documents a session holds besides its own fields. With no side document there is no slot, and the drawing is the active document.
#[derive(Default)]
pub(super) struct Side {
    /// The document whose state is the session's `state`.
    active: DocId,
    /// How many master windows the session has numbered: the next one is this plus one, and a number is never given twice.
    master_count: u32,
    /// The drawing first, then the side documents in the order they were added; empty with no side document.
    slots: Vec<Slot>,
}

/// What a side document is, to add to a session.
pub(crate) enum SideKind {
    /// A stencil open for editing, with its id in `stencil.list`.
    Stencil { id: String },
    /// A master window of the master `master` of `owner`.
    Master { owner: DocId, master: u32 },
}

/// A side document to add: what it is, its title and its state.
pub(crate) struct SideSpec {
    pub kind: SideKind,
    pub title: String,
    pub state: State,
}

/// What a closed side document leaves for the command that closed it.
pub(crate) struct Taken {
    pub doc: Arc<Document>,
    /// Whether the document was not the one its file holds.
    pub unsaved: bool,
    /// The document the file holds: what the document goes back to when its changes are dropped.
    pub clean: Arc<Document>,
}

/// A document as `document.list` says it.
pub(crate) struct DocEntry {
    pub id: DocId,
    pub title: Option<String>,
    pub active: bool,
    pub unsaved: bool,
    pub owner: Option<DocId>,
    pub master: Option<u32>,
}

impl Side {
    /// Whether there is no side document: the drawing is the only document and the active one.
    pub(super) fn is_idle(&self) -> bool {
        self.slots.is_empty()
    }

    fn slot(&self, id: &DocId) -> Option<&Slot> {
        self.slots.iter().find(|slot| &slot.id == id)
    }

    fn slot_mut(&mut self, id: &DocId) -> Option<&mut Slot> {
        self.slots.iter_mut().find(|slot| &slot.id == id)
    }

    /// The state of the parked document `id`.
    fn parked(&self, id: &DocId) -> Option<&State> {
        self.slot(id).and_then(|slot| slot.state.as_ref())
    }

    /// What the parked documents' counts add up to.
    pub(super) fn parked_models(&self) -> u64 {
        self.slots.iter().filter_map(|slot| slot.state.as_ref()).fold(0u64, |sum, state| sum.saturating_add(state.held.bytes))
    }

    /// What the parked documents add to the session's hold: each one's count as it is published, and its caches.
    pub(super) fn parked_hold(&self) -> u64 {
        let caches = self.slots.iter().filter_map(|slot| slot.caches.as_ref()).fold(0u64, |sum, caches| sum.saturating_add(caches.held_bytes()));
        self.slots.iter().filter_map(|slot| slot.state.as_ref()).fold(caches, |sum, state| sum.saturating_add(state.published()))
    }

    /// What the parked documents hold on the process's ledger beside the session's hold: their files, and their page indexes.
    pub(super) fn parked_own(&self) -> u64 {
        let files = self.slots.iter().filter_map(|slot| slot.state.as_ref()).filter_map(|state| state.source.as_ref());
        let files = files.fold(0u64, |sum, file| sum.saturating_add(file.held_bytes()));
        self.slots.iter().filter_map(|slot| slot.caches.as_ref()).fold(files, |sum, caches| sum.saturating_add(caches.page_index.held_bytes()))
    }

    fn count(&self, kind: DocKind) -> usize {
        self.slots.iter().filter(|slot| slot.id.kind() == kind).count()
    }

    /// Whether a master window of the drawing is open.
    pub(super) fn has_drawing_windows(&self) -> bool {
        self.slots.iter().any(|slot| slot.id.kind() == DocKind::Master && slot.info.owner == Some(DocId::Drawing))
    }

    /// Whether a master window of the document `id` is open.
    fn has_windows_of(&self, id: &DocId) -> bool {
        self.slots.iter().any(|slot| slot.id.kind() == DocKind::Master && slot.info.owner.as_ref() == Some(id))
    }

    /// Puts a side document in, with the drawing's slot first when it is the first.
    fn insert(&mut self, id: DocId, info: SideInfo, state: State, caches: Caches) {
        if self.slots.is_empty() {
            self.slots.push(Slot { id: DocId::Drawing, info: SideInfo::default(), state: None, caches: None });
        }
        self.slots.push(Slot { id, info, state: Some(state), caches: Some(caches) });
    }

    /// Takes the parked document `id` out of its slot, to make it the active one.
    fn take_parked(&mut self, id: &DocId) -> Option<(State, Caches)> {
        let slot = self.slot_mut(id)?;
        Some((slot.state.take()?, slot.caches.take()?))
    }

    /// Parks the document `id`, which was the active one.
    fn park(&mut self, id: &DocId, state: State, caches: Caches) {
        if let Some(slot) = self.slot_mut(id) {
            slot.state = Some(state);
            slot.caches = Some(caches);
        }
    }

    /// The next master window's number, which is given from now on to no other.
    fn next_master(&mut self, cmd: &str) -> Result<u32> {
        let next = self.master_count.checked_add(1).ok_or_else(|| failed(cmd, "this session has opened as many master windows as it can number"))?;
        self.master_count = next;
        Ok(next)
    }

    /// Lets go of every slot: only the drawing is left, and it is active.
    fn clear(&mut self) {
        self.slots.clear();
        self.active = DocId::Drawing;
    }
}

impl State {
    /// The state of a document that no file holds: no history, and the document counted whole.
    pub(crate) fn fresh(doc: Arc<Document>) -> State {
        let held = Held::of([&*doc]);
        State {
            doc: Arc::clone(&doc),
            history: History::default(),
            source: None,
            clean: doc,
            baseline: None,
            given_ids: BTreeMap::new(),
            clipboard: None,
            incoming: None,
            linked: None,
            held,
            opened: 0,
            baseline_extra: 0,
            read_counted: false,
            untitled_stencil: false,
        }
    }

    /// This state with the shapes of `page` counted as given up to `highest`: no shape the document gets later has an `ID` of `highest` or below (the `ID`s a master window gives start
    /// above the master's highest).
    pub(crate) fn with_ids_above(mut self, page: u32, highest: u32) -> State {
        self.given_ids.insert(page, highest);
        self
    }

    /// The state of a document read from `source`.
    pub(crate) fn read_from(doc: Arc<Document>, source: OpenFile) -> State {
        let mut state = State::fresh(doc);
        state.attach(source);
        state
    }

    /// Makes `source` the file the document was read from: the model a save compares with is the document as it is, and what the count was now is what the file holds already.
    pub(super) fn attach(&mut self, source: OpenFile) {
        self.baseline = Some(Arc::clone(&self.doc));
        // A stamp that is pending keeps the document the drawing is read as: the same allocation, which the session counts already (it is the drawing, and the baseline, and the clean one).
        // It is a document the session holds from here on, until the stamp is made.
        if source.content_stamp_cell().is_pending() {
            source.content_stamp_cell().keep(Arc::clone(&self.doc));
            self.read_counted = true;
        }
        self.source = Some(source);
        self.opened = self.held.bytes;
    }

    /// What this document adds to the session's hold on the process's ledger, as the session publishes it: its count less what the open file holds and the model a save keeps.
    fn published(&self) -> u64 {
        self.held.bytes.saturating_sub(self.opened).saturating_sub(self.baseline_extra)
    }
}

impl Session {
    /// The document the session's own state is.
    pub(crate) fn active_document(&self) -> &DocId {
        &self.side.active
    }

    /// The kind of the active document: the drawing, or a master window (a stencil is never active between commands).
    pub(crate) fn active_kind(&self) -> DocKind {
        self.side.active.kind()
    }

    /// Whether the document `id` is open.
    pub(crate) fn side_is_open(&self, id: &DocId) -> bool {
        id == &self.side.active || self.side.slot(id).is_some()
    }

    /// The master window of master `master` of `owner`, if one is open.
    pub(crate) fn master_window_of(&self, owner: &DocId, master: u32) -> Option<DocId> {
        let slot = self
            .side
            .slots
            .iter()
            .find(|slot| slot.id.kind() == DocKind::Master && slot.info.owner.as_ref() == Some(owner) && slot.info.master == Some(master));
        slot.map(|slot| slot.id.clone())
    }

    /// What the side document `id` is called and where it came from: for a master window, its owner and master.
    pub(crate) fn side_info(&self, id: &DocId) -> Option<SideInfo> {
        self.side.slot(id).map(|slot| slot.info.clone())
    }

    /// The state of the document `id`, parked or active.
    fn state_of(&self, id: &DocId) -> Option<&State> {
        if id == &self.side.active { self.state.as_ref() } else { self.side.parked(id) }
    }

    /// The state of the drawing, whichever document is active: the session's own when the drawing is active, the parked one when a master window or a stencil is.
    pub(super) fn drawing_state(&self) -> Option<&State> {
        self.state_of(&DocId::Drawing)
    }

    /// The document `id` holds now.
    pub(crate) fn document_of(&self, id: &DocId) -> Option<Arc<Document>> {
        self.state_of(id).map(|state| Arc::clone(&state.doc))
    }

    /// The undo history of the document `id`.
    #[cfg_attr(
        not(any(test, feature = "test-support")),
        expect(dead_code, reason = "only the tests and the test support read it, until a command does")
    )]
    pub(crate) fn history_of(&self, id: &DocId) -> Option<&History> {
        self.state_of(id).map(|state| &state.history)
    }

    /// The count of what the document `id` holds of the model.
    #[cfg_attr(
        not(any(test, feature = "test-support")),
        expect(dead_code, reason = "only the tests and the test support read it, until a command does")
    )]
    pub(crate) fn held_of(&self, id: &DocId) -> Option<u64> {
        self.state_of(id).map(|state| state.held.bytes)
    }

    /// Adds a side document, parked: the drawing stays active. Refused in words past the limits, for an id that is open already, and with no drawing open.
    pub(crate) fn add_side(&mut self, cmd: &str, spec: SideSpec) -> Result<DocId> {
        let SideSpec { kind, title, mut state } = spec;
        if self.state.is_none() {
            return Err(failed(cmd, "no document open"));
        }
        let (id, owner, master) = self.side_identity(cmd, kind)?;
        state.history.set_limits(SIDE_HISTORY_STEPS, SIDE_HISTORY_BYTES);
        // The page index of the new document holds on this session's budget.
        let _budget = self.budget.enter();
        self.side.insert(id.clone(), SideInfo { title, owner, master }, state, Caches::fresh());
        self.publish_held();
        Ok(id)
    }

    /// The id, owner and master of a side document of `kind` that may be added now.
    fn side_identity(&mut self, cmd: &str, kind: SideKind) -> Result<(DocId, Option<DocId>, Option<u32>)> {
        match kind {
            SideKind::Stencil { id } => {
                if !DocId::is_stencil_id(&id) {
                    return Err(failed(cmd, format!("`{}` is no id a stencil's document may have.", shown(&id))));
                }
                let doc = DocId::Stencil(id);
                if self.side.slot(&doc).is_some() {
                    return Err(failed(cmd, format!("{doc} is open for editing already.")));
                }
                if self.side.count(DocKind::Stencil) >= MAX_OPEN_STENCILS {
                    return Err(failed(
                        cmd,
                        format!("{MAX_OPEN_STENCILS} stencils are open, and that is the most: close one with stencil.close first"),
                    ));
                }
                Ok((doc, None, None))
            }
            SideKind::Master { owner, master } => {
                if owner.kind() == DocKind::Master || (owner.kind() == DocKind::Stencil && self.side.slot(&owner).is_none()) {
                    return Err(failed(cmd, format!("A master window belongs to the drawing or to an open stencil, and {owner} is neither.")));
                }
                if self.side.count(DocKind::Master) >= MAX_MASTER_WINDOWS {
                    return Err(failed(cmd, format!("At most {MAX_MASTER_WINDOWS} master windows are open at once: close one first.")));
                }
                let number = self.side.next_master(cmd)?;
                Ok((DocId::Master(number), Some(owner), Some(master)))
            }
        }
    }

    /// Takes the side document `id` out of the session, closing it (the active one first gives way to the drawing). A document with master windows open is refused in words. The caller
    /// decides what becomes of what the document held.
    pub(crate) fn side_take(&mut self, cmd: &str, id: &DocId) -> Result<Taken> {
        if id.kind() == DocKind::Drawing {
            return Err(failed(cmd, "The drawing is not a side document: it is closed by opening another."));
        }
        if self.side.slot(id).is_none() {
            return Err(no_such(cmd, id));
        }
        if self.side.has_windows_of(id) {
            return Err(failed(cmd, format!("{id} has master windows open: close them first.")));
        }
        if &self.side.active == id {
            self.switch_to(cmd, &DocId::Drawing)?;
            self.revision = self.revision.saturating_add(1);
        }
        let at = self.side.slots.iter().position(|slot| &slot.id == id).ok_or_else(|| no_such(cmd, id))?;
        let slot = self.side.slots.remove(at);
        if self.side.slots.len() == 1 {
            self.side.clear();
        }
        self.publish_held();
        let state = slot.state.ok_or_else(|| no_such(cmd, id))?;
        let unsaved = state.is_unsaved();
        Ok(Taken { doc: state.doc, unsaved, clean: state.clean })
    }

    /// Makes `id` the active document, as `document.activate` does: the revision moves, so the window draws it. → whether the active document changed. A stencil is refused: it has no page to show.
    pub(crate) fn activate(&mut self, cmd: &str, id: &DocId) -> Result<bool> {
        if id.kind() == DocKind::Stencil {
            return Err(failed(cmd, "A stencil has no page to show: edit it with the commands that name it, or through document.run."));
        }
        if &self.side.active == id {
            return if self.side_is_open(id) { Ok(false) } else { Err(no_such(cmd, id)) };
        }
        self.switch_to(cmd, id)?;
        self.revision = self.revision.saturating_add(1);
        Ok(true)
    }

    /// Runs `f` with the document `id` active, a stencil included, and makes the earlier document active again whatever `f` answers. The revision is left to what `f` does.
    ///
    /// A stencil's listing is made again from its document once `f` has run and answered (`Session::relist_stencil`), so a command that changes a stencil leaves it to this.
    pub(crate) fn in_document<T>(&mut self, cmd: &str, id: &DocId, f: impl FnOnce(&mut Session) -> Result<T>) -> Result<T> {
        let answer = self.run_in_document(cmd, id, f);
        if let (Ok(_), DocId::Stencil(stencil)) = (&answer, id) {
            self.relist_stencil(stencil);
        }
        answer
    }

    fn run_in_document<T>(&mut self, cmd: &str, id: &DocId, f: impl FnOnce(&mut Session) -> Result<T>) -> Result<T> {
        let earlier = self.side.active.clone();
        if &earlier == id {
            return if self.side_is_open(id) { f(self) } else { Err(no_such(cmd, id)) };
        }
        self.switch_to(cmd, id)?;
        let answer = f(self);
        let back = self.switch_to(cmd, &earlier);
        match (answer, back) {
            (Ok(value), Ok(())) => Ok(value),
            (Err(refused), _) => Err(refused),
            (Ok(_), Err(refused)) => Err(refused),
        }
    }

    /// Parks the active document with its caches and puts `target` in their place. The clipboard goes with the switch. Refused inside an undo group, and for a document that is not open.
    pub(super) fn switch_to(&mut self, cmd: &str, target: &DocId) -> Result<()> {
        if self.group.is_some() {
            return Err(failed(cmd, format!("`{cmd}` cannot switch documents inside a batch or other undo group")));
        }
        let from = self.side.active.clone();
        if &from == target {
            return Ok(());
        }
        if self.state.is_none() {
            return Err(failed(cmd, "no document open"));
        }
        let (mut state, caches) = self.side.take_parked(target).ok_or_else(|| no_such(cmd, target))?;
        let parked_caches = self.swap_caches(caches);
        if let Some(mut leaving) = self.state.take() {
            state.clipboard = leaving.clipboard.take();
            state.incoming = leaving.incoming.take();
            state.linked = leaving.linked.take();
            self.side.park(&from, leaving, parked_caches);
        }
        self.state = Some(state);
        self.side.active = target.clone();
        // A read of the snap is kept for a revision of the document that was active, and nothing else asks for it.
        self.reads.clear();
        if let Some(shadow) = self.shadow.as_mut() {
            shadow.refocus(target);
        }
        self.publish_held();
        Ok(())
    }

    /// Puts `caches` in the session's own fields and gives back the ones that were there.
    fn swap_caches(&mut self, caches: Caches) -> Caches {
        Caches {
            calc_index: std::mem::replace(&mut self.calc_index, caches.calc_index),
            route_scenes: std::mem::replace(&mut self.route_scenes, caches.route_scenes),
            page_index: std::mem::replace(&mut self.page_index, caches.page_index),
        }
    }

    /// The documents as `document.list` says them: the drawing first, then the side documents in the order they were added. None with no drawing open.
    pub(crate) fn document_entries(&self) -> Vec<DocEntry> {
        if self.state.is_none() {
            return Vec::new();
        }
        if self.side.is_idle() {
            return vec![self.entry_of(&DocId::Drawing, &SideInfo::default())];
        }
        self.side.slots.iter().map(|slot| self.entry_of(&slot.id, &slot.info)).collect()
    }

    fn entry_of(&self, id: &DocId, info: &SideInfo) -> DocEntry {
        let state = self.state_of(id);
        let title = match id {
            DocId::Drawing => state
                .and_then(|s| s.source.as_ref())
                .filter(|file| file.is_named())
                .and_then(|file| file.path().file_name())
                .map(|name| name.to_string_lossy().into_owned()),
            _ => Some(info.title.clone()),
        };
        DocEntry {
            id: id.clone(),
            title,
            active: id == &self.side.active,
            unsaved: state.is_some_and(State::is_unsaved),
            owner: info.owner.clone(),
            master: info.master,
        }
    }

    /// Says that the call that is running is no journal entry, though its command is one that journals: `document.run` of a query. Only a top-level call is journaled.
    pub(crate) fn leave_unjournaled(&mut self) {
        if self.depth == 1 {
            self.skip_journal = true;
        }
    }

    /// Why the drawing may not be replaced now (`file.new`, `file.open`), if it may not: a master window of it is open, or a master window is the active document, which a replacement would take the place of.
    pub(crate) fn replace_refusal(&self) -> Option<&'static str> {
        if self.side.has_drawing_windows() {
            Some(REPLACE_WORDS)
        } else if self.side.active != DocId::Drawing {
            Some(ACTIVE_WORDS)
        } else {
            None
        }
    }

    /// Refuses, in words, what would replace the drawing while it may not be ([`Session::replace_refusal`]).
    pub(super) fn refuse_replacing_drawing(&self, cmd: &str) -> Result<()> {
        self.replace_refusal().map_or(Ok(()), |words| Err(failed(cmd, words)))
    }
}

/// The words for a document that is not open.
fn no_such(cmd: &str, id: &DocId) -> crate::EngineError {
    failed(cmd, format!("No document {id} is open: see document.list."))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/session/side/tests.rs"]
mod tests;
