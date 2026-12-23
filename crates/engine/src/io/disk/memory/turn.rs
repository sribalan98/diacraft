//! A read's turn at the budget, which lasts until the drawing the read made has been handed over or is gone.

use super::Ledger;
use super::handle::Handle;
use std::cell::RefCell;
use std::marker::PhantomData;
use std::mem::ManuallyDrop;

thread_local! {
    /// How far the turn of this thread is.
    static STAGE: RefCell<Stage> = const { RefCell::new(Stage::Idle) };
}

/// **A read's turn at the budget**, begun in the thread that reads a file for another one (the window's), before it reads. **Keep it until the drawing has been handed over, or dropped**: until
/// then the read is running for every other thread, though it has given its reservation back.
///
/// A read gives its reservation back as soon as its drawing is made and holds its own memory. The thread still has the drawing then, and lets go of it when nobody takes it any more (its opening
/// was cancelled). Without a turn, the read that waits for the room would be given what that drawing leaves, and be refused for want of memory that is free a moment later.
///
/// * A read that waits for the room ([`reserve_read_waiting`](crate::io::disk::memory::reserve_read_waiting)) waits until the turn is over.
/// * What the thread holds is the read's ([`reserved`](crate::io::disk::memory::reserved)), and no part of what the drawings of the process hold ([`held`](crate::io::disk::memory::held)): an edit
///   or a save made meanwhile has the room it has while the file is parsed.
/// * The thread itself sees what it holds as held, so the stencils its drawing names are read beside it as if there was no turn.
/// * The turn counts from the moment a read of its thread takes the budget: one whose disk does not answer keeps nobody waiting.
/// * It stays in the thread that began it. A turn begun inside another is part of that one.
#[derive(Debug)]
#[must_use = "the turn lasts only while the guard lives"]
pub struct Turn {
    /// Whether this guard began the turn of its thread, and ends it.
    began: bool,
    /// Not `Send`: the turn is the thread's.
    thread: PhantomData<*const ()>,
}

/// How far the turn of a thread is.
#[derive(Debug)]
enum Stage {
    /// No turn is open.
    Idle,
    /// A turn is open, and no read of it has taken the budget.
    Begun,
    /// A read of the turn took the budget on `ledger`, and the thread has come to hold `holds` bytes on it since. The [`Turn`] drops the handle, so the
    /// stage of a thread has no destructor: Kani does not compile a proof that can reach a thread-local with one.
    Reading { ledger: ManuallyDrop<Handle>, holds: u64 },
}

impl Turn {
    /// Begins the turn of the reads this thread makes from now on.
    pub fn begin() -> Turn {
        let began = with_stage(false, |stage| {
            let idle = matches!(stage, Stage::Idle);
            if idle {
                *stage = Stage::Begun;
            }
            idle
        });
        Turn { began, thread: PhantomData }
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        if !self.began {
            return;
        }
        if let Stage::Reading { ledger, holds } = with_stage(Stage::Idle, |stage| std::mem::replace(stage, Stage::Idle)) {
            ManuallyDrop::into_inner(ledger).turn_ends(holds);
        }
    }
}

/// Runs `look` on the stage of this thread, or gives `gone` should the thread have none left: its reads then have no turn. (`look` calls nothing that looks at the stage again.)
fn with_stage<R>(gone: R, look: impl FnOnce(&mut Stage) -> R) -> R {
    STAGE.try_with(|stage| look(&mut stage.borrow_mut())).unwrap_or(gone)
}

/// The bytes the turn of this thread has come to hold on `ledger`, if it is open and a read of it took the budget there.
fn holds_on<'a>(stage: &'a mut Stage, on: &Ledger) -> Option<&'a mut u64> {
    match stage {
        Stage::Reading { ledger, holds } if std::ptr::eq::<Ledger>(&***ledger, on) => Some(holds),
        _ => None,
    }
}

/// Has `ledger` count the turn that is open in this thread, if one is: a read of the thread has just taken the budget, and still holds it.
pub(super) fn took_the_budget(ledger: &Handle) {
    let first = with_stage(false, |stage| {
        let begun = matches!(stage, Stage::Begun);
        if begun {
            *stage = Stage::Reading { ledger: ManuallyDrop::new(ledger.clone()), holds: 0 };
        }
        begun
    });
    if first {
        ledger.turn_begins();
    }
}

/// What the turn of this thread holds on `ledger`. `None` when `ledger` counts no turn of this thread.
pub(super) fn own(ledger: &Ledger) -> Option<u64> {
    with_stage(None, |stage| holds_on(stage, ledger).copied())
}

/// The thread has come to hold `n` bytes more on `ledger` → whether they are its turn's.
pub(super) fn holds_more(ledger: &Ledger, n: u64) -> bool {
    with_stage(false, |stage| holds_on(stage, ledger).map(|holds| *holds = holds.saturating_add(n)).is_some())
}

/// The thread has let go of `n` bytes on `ledger` → how many of them were its turn's.
pub(super) fn holds_less(ledger: &Ledger, n: u64) -> u64 {
    with_stage(0, |stage| {
        holds_on(stage, ledger).map_or(0, |holds| {
            let of_the_turn = n.min(*holds);
            *holds -= of_the_turn;
            of_the_turn
        })
    })
}

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/engine/src/io/disk/memory/turn/kani_proofs.rs"]
mod kani_proofs;

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/disk/memory/turn/tests.rs"]
mod tests;
