//! The scenes a session keeps: one for each page it has routed on, entered for the time of an edit (as `calc_index` keeps the readers of the page's
//! cells).
//!
//! The session enters its scenes around a command ([`InUse`], taken by `Session::edit_if`), and [`with_scene`] gives routing the editing session's
//! scene of the page, or makes one for the call. A scene the edit makes is first read from the drawing the edit began with ([`InUse::based`]), so
//! that what the edit moved is reported at its end ([`Scene::take_pending`]). An undo, a redo and an edit that came to nothing put the
//! scenes right ([`KeptScenes::sync`]), so that a shape moved back is not reported. [`KeptScenes::held_bytes`] is in the session's hold on the
//! process's ledger: past [`MAX_KEPT_BYTES`](kept_scenes::MAX_KEPT_BYTES) the scenes used longest ago are let go (never the one in use), all of them
//! when the drawing is replaced, and one a panic unwound through while it was put right.

mod in_use;
mod kept_scenes;

pub(crate) use in_use::InUse;
pub(crate) use kept_scenes::KeptScenes;

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, TryLockError};

use diacraft_doc::Document;
use diacraft_route::Work;

use super::{Caps, Scene};

/// The steps of work a put right is given when the session puts the scenes right (an undo, a failed command): enough for every cap at once.
const SYNC_STEPS: u64 = 20_000_000;

thread_local! {
    /// The scenes of the session that is editing on this thread, while it is, and the drawing the edit began with.
    static CURRENT: RefCell<Option<Current>> = const { RefCell::new(None) };
}

#[derive(Debug)]
struct Entry {
    scene: Scene,
    /// When it was last used, by the tick of the scenes.
    used: u64,
}

#[derive(Debug)]
struct Kept {
    scenes: BTreeMap<u32, Entry>,
    tick: u64,
    cap: u64,
}

/// The scenes of a session that is editing, and the drawing its edit began with.
type Current = (Arc<Mutex<Kept>>, Option<Arc<Document>>);

impl Kept {
    fn held(&self) -> u64 {
        self.scenes.values().fold(0u64, |sum, e| sum.saturating_add(e.scene.held_bytes()))
    }

    /// Lets go of the scene used longest ago, other than `keep`, while the scenes hold more than the cap.
    fn trim(&mut self, keep: u32) {
        while self.scenes.len() > 1 && self.held() > self.cap {
            let Some(oldest) = self.scenes.iter().filter(|(page, _)| **page != keep).min_by_key(|(_, e)| e.used).map(|(page, _)| *page) else {
                break;
            };
            self.scenes.remove(&oldest);
        }
    }
}

/// The scenes behind the lock; **a lock a panic poisoned lets go of every scene**: a put right that unwound may have left a scene half made, which is no scene to trust.
fn lock(kept: &Mutex<Kept>) -> MutexGuard<'_, Kept> {
    match kept.lock() {
        Ok(guard) => guard,
        Err(poisoned) => {
            let mut guard = poisoned.into_inner();
            guard.scenes.clear();
            kept.clear_poison();
            guard
        }
    }
}

/// The scenes of the session that is editing on this thread, if one is, and the drawing its edit began with.
fn current() -> Option<Current> {
    CURRENT.with(|current| current.borrow().clone())
}

/// Runs `f` on the scene of `page`: the session's, kept for the next edit, or, with no session editing, one made for the call. It holds the page's obstacles and the legs of its
/// connectors: the wires tell which connectors a shape lands on or leaves (item 2).
///
/// `f` holds the session's scenes for as long as it runs: a call to `with_scene` inside it (on the same thread) finds them held and is given a scene of its own, which it makes whole and
/// nobody keeps, rather than waiting for itself.
pub(crate) fn with_scene<R>(page: u32, f: impl FnOnce(&mut Scene) -> R) -> R {
    with_caps(page, Caps::default(), f)
}

/// [`with_scene`] with the caps `caps`.
fn with_caps<R>(page: u32, caps: Caps, f: impl FnOnce(&mut Scene) -> R) -> R {
    let Some((kept, base)) = current() else {
        let mut scene = Scene::with_caps(page, caps);
        return f(&mut scene);
    };
    let mut guard = match kept.try_lock() {
        Ok(guard) => guard,
        Err(TryLockError::Poisoned(poisoned)) => {
            drop(poisoned);
            lock(&kept)
        }
        Err(TryLockError::WouldBlock) => {
            let mut scene = Scene::with_caps(page, caps);
            return f(&mut scene);
        }
    };
    guard.tick = guard.tick.saturating_add(1);
    let tick = guard.tick;
    let (out, populated) = {
        let entry = guard.scenes.entry(page).or_insert_with(|| Entry { scene: Scene::with_caps(page, caps), used: tick });
        if entry.scene.caps != caps {
            entry.scene = Scene::with_caps(page, caps);
        }
        if let Some(base) = base.filter(|_| entry.scene.inputs.is_none()) {
            // What the edit moves is told from the drawing it began with.
            let read = entry.scene.put_right(&base, page, &mut Work::new(SYNC_STEPS));
            entry.scene.take_pending();
            entry.scene.pending_cut = read.incomplete;
        }
        entry.used = tick;
        let out = f(&mut entry.scene);
        (out, entry.scene.inputs.is_some())
    };
    if populated {
        guard.trim(page);
    } else {
        // A route round can ask for a scene but need no obstacles. In that case
        // there is nothing to keep or to rebuild on a subsequent undo or rollback.
        guard.scenes.remove(&page);
    }
    out
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/route/route_scene/kept/tests.rs"]
mod tests;
