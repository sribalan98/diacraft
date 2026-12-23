//! Faults a test asks for: what a worker does as it starts, the compression of an armed entry, and the writer sink's refusals.

use std::sync::Arc;

/// The name of the entry whose compression panics, armed by a test.
static PACK_PANIC: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

/// What a worker does as it starts, before it looks for a task: holds the worker back at `place` while the test asks, as a loaded system is slow to start a thread.
#[derive(Clone, Default)]
pub(crate) struct Hold(pub(crate) Option<Arc<dyn Fn(usize) + Send + Sync>>);

/// Which reservations of the writer's sink the unit tests refuse.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Refuse {
    #[default]
    Nothing,
    /// The reservation of the step, and not the one of the write's own size that follows it.
    TheStep,
    Everything,
}

/// Runs the hold of `hold` for a worker starting at `place`.
pub(crate) fn hold(hold: &Hold, place: usize) {
    if let Some(callback) = &hold.0 {
        callback(place);
    }
}

/// Arms a panic in the compression of the entry `name`, whichever thread compresses it; `None` takes the arming away.
pub(crate) fn arm_pack_panic(name: Option<&str>) {
    *PACK_PANIC.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = name.map(str::to_owned);
}

/// Panics if the compression of `name` is the one a test armed.
pub(crate) fn strike_pack(name: &str) {
    let armed = PACK_PANIC.lock().unwrap_or_else(std::sync::PoisonError::into_inner).as_deref() == Some(name);
    if armed {
        panic!("an entry of a test that panics");
    }
}

/// Whether `refuse` refuses the reservation; `step` says which of a write's two reservations it is.
pub(crate) fn refuses(refuse: Refuse, step: bool) -> bool {
    refuse == Refuse::Everything || (refuse == Refuse::TheStep && step)
}
