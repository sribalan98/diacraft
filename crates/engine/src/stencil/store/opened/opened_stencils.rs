//! The stencils open in a session: the built-in ones that are (a drawing made from a template opens the ones that kind needs) and the stencil files, in the order they were opened.

use std::sync::Arc;

use crate::stencil::bundled_rows;

use super::{Awaited, ModelCost, OpenedStencil};

/// The most stencils open at once: each holds its file's whole model, or its file's bytes.
pub const MAX_OPEN_STENCILS: usize = 16;

/// What the opened stencils together may hold of what the reader limits for one file (`diacraft_vsdx::Limits`): its 512 MiB of XML parsed, 12
/// million items kept and 512 MiB of pictures (12 million items are some 2.4 GB of model and trees at their dearest). **A file's size says nothing of its model**: a file of a few hundred kilobytes may inflate to its
/// 512 MiB of XML, so sixteen of them would hold sixteen times the largest model `file.open` takes. Each stencil is charged what the reader
/// reports it took (`Stats::xml_bytes`, `items`, `media_bytes`), and the sum of all of them stays within one file's limits.
pub const MAX_OPEN_XML_BYTES: u64 = diacraft_vsdx::MAX_XML_BYTES;
/// See [`MAX_OPEN_XML_BYTES`]: the items the reader keeps.
pub const MAX_OPEN_ITEMS: u64 = diacraft_vsdx::MAX_ITEMS as u64;
/// See [`MAX_OPEN_XML_BYTES`]: the bytes of pictures the reader holds.
pub const MAX_OPEN_MEDIA_BYTES: u64 = diacraft_vsdx::MAX_MEDIA_BYTES;

/// The stencils open in a session: the built-in ones that are (a drawing made from a template opens the ones that kind needs) and the
/// stencil files, in the order they were opened. Cheap to clone: a command that fails puts the list back as it was.
#[derive(Clone, Debug)]
pub struct OpenedStencils {
    pub(super) items: Vec<Arc<OpenedStencil>>,
    /// The bundled stencils that were read for one of their shapes and are not open ([`OpenedStencils::keep_aside`]): at most one of each of the program's own.
    aside: Vec<Arc<OpenedStencil>>,
    /// The number the next stencil's id has. Ids are not given again in a session.
    pub(super) next: u32,
    /// The number the last new stencil's title has (Stencil1, Stencil2, ...). A title is not given again in a session.
    pub(super) titled: u32,
    /// The built-in stencils that are open, in the order the Shapes window lists them, **the bundled ones among them** (they are built in, and each of them has a
    /// stencil of its own in `items`). A new session has the built-in stencils open by default, in the order of the catalogue; a template names the ones it opens (`template/`),
    /// `stencil.open {id}` opens one more by hand and `stencil.close {id}` closes one.
    builtins: Vec<&'static str>,
    /// The bundled stencils the drawing names that could not be opened (no room in the memory, a damaged file): **a save keeps them in the drawing's list**, as the person did not close
    /// them. Empty once the built-in stencils are set anew; a stencil that is opened since is none of them.
    unopened: Vec<&'static str>,
    /// The bundled stencils whose files the page has not given yet, or could not get: listed by their titles until they are opened ([`Awaited`]). Empty once the built-in stencils are
    /// set anew, as `unopened` is.
    awaited: Vec<Awaited>,
    /// How many times a stencil that is open was made again in place ([`OpenedStencils::replace`]): what it lists is not what it listed.
    changes: u64,
}

/// Why a stencil could not be added to the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AddError {
    TooMany,
    TooMuch,
}

impl OpenedStencils {
    pub fn new() -> OpenedStencils {
        OpenedStencils::default()
    }

    /// The stencil `id` that is open, or the bundled stencil `id` that was read for one of its shapes: what a command that takes a master of a stencil looks in.
    pub fn get(&self, id: &str) -> Option<&Arc<OpenedStencil>> {
        self.items.iter().chain(&self.aside).find(|s| s.id == id)
    }

    /// The built-in stencils that are open, by id, in the order the Shapes window lists them; a bundled stencil that is open is among them.
    pub fn open_builtins(&self) -> &[&'static str] {
        &self.builtins
    }

    /// The bundled stencils the drawing names that could not be opened and have not been opened since.
    pub(crate) fn unopened(&self) -> &[&'static str] {
        &self.unopened
    }

    /// Notes the stencils a drawing names that could not be opened: see `unopened`. One that is open is none of them.
    pub(crate) fn note_unopened(&mut self, ids: &[&'static str]) {
        self.unopened = ids.iter().copied().filter(|id| !self.builtins.contains(id)).collect();
    }

    /// The bundled stencils that wait for their files, in the order they were noted.
    pub fn awaited(&self) -> &[Awaited] {
        &self.awaited
    }

    /// Waits for the file of the bundled stencil `row`, which is opened after the last of `before` that is open. A stencil that is open, or awaited already, is left as it is.
    pub(crate) fn await_file(&mut self, row: &'static str, before: Vec<&'static str>, note: Option<String>) {
        if self.bundled_open(row).is_some() || self.awaited.iter().any(|a| a.row == row) {
            return;
        }
        self.awaited.push(Awaited { row, before, note });
    }

    /// Waits no more for `id`: it is opened, or could not be. → what was awaited.
    pub(crate) fn forget_awaited(&mut self, id: &str) -> Option<Awaited> {
        let at = self.awaited.iter().position(|a| a.row == id)?;
        Some(self.awaited.remove(at))
    }

    /// The person closed the awaited stencil `id`: the wait ends, and a save no longer names it (**a save takes from the list only what the person closed**). → whether it was awaited.
    pub(crate) fn close_awaited(&mut self, id: &str) -> bool {
        let was = self.forget_awaited(id).is_some();
        if was {
            self.unopened.retain(|kept| *kept != id);
        }
        was
    }

    /// Takes the awaited stencils of `other` (a drawing made in a session of its own, a wizard's, brings them with it).
    pub(crate) fn adopt_awaited(&mut self, other: &OpenedStencils) {
        self.awaited.clone_from(&other.awaited);
    }

    /// Moves the open built-in stencil `id` to just after the last stencil of `before` that is open, or to the front when none is: the place a list that was read before its file came
    /// gave it.
    pub(crate) fn place_builtin(&mut self, id: &str, before: &[&'static str]) {
        let Some(from) = self.builtins.iter().position(|open| *open == id) else { return };
        let id = self.builtins.remove(from);
        let after = before.iter().rev().find_map(|earlier| self.builtins.iter().position(|open| open == earlier));
        let at = after.map_or(0, |found| found.saturating_add(1)).min(self.builtins.len());
        self.builtins.insert(at, id);
    }

    /// Opens the built-in stencil `id` (at the end of the list) → `Some(true)`; `Some(false)` if it is open already; `None` if no built-in stencil has
    /// that id (in any case).
    pub(crate) fn open_builtin(&mut self, id: &str) -> Option<bool> {
        let id = crate::stencil::find_stencil(id)?.id;
        if self.builtins.contains(&id) {
            return Some(false);
        }
        self.builtins.push(id);
        Some(true)
    }

    /// The built-in stencils that are open become exactly `ids`, in that order: an id twice or that no built-in stencil has is left out, and so is the id of a bundled stencil that
    /// has not been read ([`OpenedStencils::try_add`]). A bundled stencil that is not among `ids` is closed.
    pub(crate) fn set_builtins(&mut self, ids: &[&str]) {
        let mut next: Vec<&'static str> = Vec::with_capacity(ids.len().min(crate::stencil::stencils().len() + bundled_rows::rows().len()));
        for id in ids {
            let found = crate::stencil::find_stencil(id)
                .map(|s| s.id)
                .or_else(|| bundled_rows::find(id).map(|row| row.id).filter(|row| self.bundled_open(row).is_some()));
            if let Some(found) = found
                && !next.contains(&found)
            {
                next.push(found);
            }
        }
        self.items.retain(|s| s.bundled.is_none_or(|row| next.contains(&row.id)));
        self.builtins = next;
        self.unopened.clear();
        self.awaited.clear();
    }

    /// The built-in stencils that are open by default are open, in the order of the catalogue: what a new drawing, a drawing read from a file and a new session have. A bundled
    /// stencil is none of them and is closed.
    pub(crate) fn reset_builtins(&mut self) {
        self.items.retain(|s| s.bundled.is_none());
        self.aside.clear();
        self.builtins = all_builtin_ids();
        self.unopened.clear();
        self.awaited.clear();
    }

    /// The bundled stencil `id` as it is open, if it is.
    pub fn bundled_open(&self, id: &str) -> Option<&Arc<OpenedStencil>> {
        self.items.iter().find(|s| s.bundled.is_some_and(|row| row.id == id))
    }

    /// Notes that the bundled stencil `id` is open: it stands at the end of the built-in stencils, and is neither one that could not be opened nor one that is awaited, nor one that
    /// is kept aside.
    fn list_bundled(&mut self, id: &'static str) {
        if !self.builtins.contains(&id) {
            self.builtins.push(id);
        }
        self.unopened.retain(|kept| *kept != id);
        self.awaited.retain(|a| a.row != id);
        self.aside.retain(|s| s.id != id);
    }

    /// Keeps the bundled stencil `stencil`, read for one of its shapes, **without opening it**: a command and the Shapes window find it by its id ([`OpenedStencils::get`]), and no
    /// list, no drawing's list and no limit of open stencils counts it. One that is open or kept already stays as it was.
    pub(crate) fn keep_aside(&mut self, stencil: OpenedStencil) -> Arc<OpenedStencil> {
        if let Some(held) = self.get(&stencil.id) {
            return Arc::clone(held);
        }
        let stencil = Arc::new(stencil);
        self.aside.push(Arc::clone(&stencil));
        stencil
    }

    /// Whether the bundled stencil `id` is kept aside.
    pub(crate) fn is_aside(&self, id: &str) -> bool {
        self.aside.iter().any(|s| s.id == id)
    }

    /// Opens the bundled stencil `id` that is kept aside: **the same model, not read again**. → it, or `None` when it is not kept; refused when it does not fit beside the open
    /// stencils.
    pub(crate) fn open_aside(&mut self, id: &str) -> Option<Result<Arc<OpenedStencil>, AddError>> {
        let held = self.aside.iter().find(|s| s.id == id).cloned()?;
        let row = held.bundled?;
        if let Err(no_room) = self.fits(&held.cost) {
            return Some(Err(no_room));
        }
        self.list_bundled(row.id);
        self.items.push(Arc::clone(&held));
        Some(Ok(held))
    }

    /// Takes the bundled stencils of `other` that are not open here, so that [`OpenedStencils::set_builtins`] may name them (a drawing made in a session of its own, a wizard's,
    /// brings the stencils it opened).
    pub(crate) fn adopt_bundled(&mut self, other: &OpenedStencils) {
        for stencil in other.items.iter().filter(|s| s.bundled.is_some()) {
            if self.bundled_open(&stencil.id).is_none() {
                self.items.push(Arc::clone(stencil));
            }
        }
    }

    /// Takes the bundled stencil `id` (its row's own id) as `other` has it, open or kept aside, **the same model, shared and not read again**, and opens it at the end of
    /// the built-in stencils. A stencil of that id that is open here already is left as it is. → whether what is open here is what `other` has: `false` where `other` does not have it,
    /// this session holds another read of it, or no more stencils fit.
    pub(crate) fn share_bundled(&mut self, other: &OpenedStencils, id: &str) -> bool {
        let Some(theirs) = other.get(id).filter(|s| s.bundled.is_some()) else { return false };
        if let Some(mine) = self.bundled_open(id) {
            return Arc::ptr_eq(mine, theirs);
        }
        let Some(row) = theirs.bundled else { return false };
        if self.room_for_one().is_err() || self.fits(&theirs.cost).is_err() {
            return false;
        }
        self.list_bundled(row.id);
        self.items.push(Arc::clone(theirs));
        true
    }

    pub fn iter(&self) -> impl Iterator<Item = &Arc<OpenedStencil>> {
        self.items.iter()
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// The stencil open from the file at `path` (links resolved), if there is one.
    pub fn of_file(&self, path: &std::path::Path) -> Option<&Arc<OpenedStencil>> {
        self.items.iter().find(|s| s.is_file(path))
    }

    /// Whether another stencil may be opened at all: fewer than [`MAX_OPEN_STENCILS`] are.
    pub fn room_for_one(&self) -> Result<(), AddError> {
        if self.items.len() >= MAX_OPEN_STENCILS { Err(AddError::TooMany) } else { Ok(()) }
    }

    /// Whether a stencil whose model took `cost` fits beside the open ones: the sums of all of them stay within what the reader limits for one file.
    pub fn fits(&self, cost: &ModelCost) -> Result<(), AddError> {
        let held = |f: fn(&ModelCost) -> u64| self.items.iter().map(|s| f(&s.cost)).fold(0_u64, u64::saturating_add);
        let within = held(|c| c.xml_bytes).saturating_add(cost.xml_bytes) <= MAX_OPEN_XML_BYTES
            && held(|c| c.items).saturating_add(cost.items) <= MAX_OPEN_ITEMS
            && held(|c| c.media_bytes).saturating_add(cost.media_bytes) <= MAX_OPEN_MEDIA_BYTES;
        if within { Ok(()) } else { Err(AddError::TooMuch) }
    }

    /// The memory the open stencils take, summed ([`OpenedStencil::memory_bytes`]).
    pub fn memory_bytes(&self) -> u64 {
        self.items.iter().map(|s| s.memory_bytes()).fold(0_u64, u64::saturating_add)
    }

    /// How many times an open stencil was made again in place (a command that changed a stencil open for editing, or saved it): a window that keeps a listing of the open stencils reads it
    /// again when this has moved, since the ids it listed them under have not.
    pub fn changes(&self) -> u64 {
        self.changes
    }

    /// The id the next stencil is given, and the list moves on: `file-1`, `file-2`, ...
    pub fn next_id(&mut self) -> String {
        self.next = self.next.saturating_add(1);
        format!("file-{}", self.next)
    }

    /// The title the next new stencil has: `Stencil1`, `Stencil2`, ... and the list moves on.
    pub(crate) fn next_title(&mut self) -> String {
        self.titled = self.titled.saturating_add(1);
        format!("Stencil{}", self.titled)
    }

    /// Puts `stencil` in the place of the open stencil file that has its id. → whether there was one.
    pub(crate) fn replace(&mut self, stencil: OpenedStencil) -> bool {
        match self.items.iter_mut().find(|held| held.id == stencil.id) {
            Some(slot) => {
                *slot = Arc::new(stencil);
                self.changes = self.changes.saturating_add(1);
                true
            }
            None => false,
        }
    }

    /// Adds `stencil` (its id came from [`OpenedStencils::next_id`]) where there is room: [`OpenedStencils::room_for_one`], then, where `cost` is given, [`OpenedStencils::fits`].
    /// A stencil of the program's own table (`OpenedStencil::into_bundled`) stands at the end of the built-in stencils; one of them that is open is answered as it is, and nothing is
    /// checked. A refusal changes nothing.
    ///
    /// # Errors
    /// [`AddError::TooMany`] where as many stencils are open as may be, [`AddError::TooMuch`] where `cost` does not fit beside the open ones.
    pub fn try_add(&mut self, stencil: OpenedStencil, cost: Option<&ModelCost>) -> Result<Arc<OpenedStencil>, AddError> {
        if let Some(open) = stencil.bundled.and_then(|row| self.bundled_open(row.id)) {
            return Ok(Arc::clone(open));
        }
        self.room_for_one()?;
        if let Some(cost) = cost {
            self.fits(cost)?;
        }
        Ok(self.add(stencil))
    }

    /// Puts `stencil` at the end of the list, unchecked ([`OpenedStencils::try_add`] checks).
    fn add(&mut self, stencil: OpenedStencil) -> Arc<OpenedStencil> {
        if let Some(row) = stencil.bundled {
            self.list_bundled(row.id);
        }
        let stencil = Arc::new(stencil);
        self.items.push(Arc::clone(&stencil));
        stencil
    }

    /// Closes the stencil file with this id, or the bundled stencil; whether there was one.
    pub(crate) fn close(&mut self, id: &str) -> bool {
        let before = self.items.len();
        if let Some(row) = self.items.iter().find(|s| s.id == id).and_then(|s| s.bundled) {
            self.builtins.retain(|open| *open != row.id);
        }
        self.items.retain(|s| s.id != id);
        self.items.len() != before
    }

    /// Closes the built-in stencil `id` (it is open again after [`OpenedStencils::open_builtin`], at the end of the list); whether it was open.
    pub(crate) fn close_builtin(&mut self, id: &str) -> bool {
        let before = self.builtins.len();
        self.builtins.retain(|open| *open != id);
        self.builtins.len() != before
    }
}

impl Default for OpenedStencils {
    fn default() -> Self {
        OpenedStencils {
            items: Vec::new(),
            aside: Vec::new(),
            next: 0,
            titled: 0,
            builtins: all_builtin_ids(),
            unopened: Vec::new(),
            awaited: Vec::new(),
            changes: 0,
        }
    }
}

/// The ids of the built-in stencils a new session has open, in the order of the catalogue: the shipped ones that are open by default.
fn all_builtin_ids() -> Vec<&'static str> {
    crate::stencil::default_open_ids()
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/store/opened/opened_stencils/tests.rs"]
mod tests;
