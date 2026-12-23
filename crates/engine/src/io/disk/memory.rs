//! The memory the process holds that a read of a file must leave room for, the reads in flight included (`docs/commands/file.md`).
//! **The budget of a read is the process's, not a session's** (`diacraft_vsdx::Limits::max_memory`): the open drawings, the open stencils and a read
//! beside them are in one process, so what is held is counted in one place, and every read is given what is left.
//!
//! * **A holder makes a [`Hold`]** for the bytes it keeps (the open drawing's file and model, each open stencil, a session's document and history),
//!   and [`held`] is the total: the price the reader charged for each model and the file's bytes.
//! * **A read takes a [`Reservation`] before it parses** ([`reserve_read`]): all that is left, in one step. Whoever keeps the model makes its own
//!   [`Hold`] first and drops the reservation after; a read that fails, panics or is cancelled drops it where it stands. A read that finds the budget
//!   held waits ([`reserve_read_waiting`]), or takes a slice beside it when it must not wait ([`reserve_read_brief`]).
//! * **A thread that reads a file for another one keeps a [`Turn`]** until the drawing has been handed over or dropped: its read is running until then, so that a drawing nobody takes any more (its
//!   opening was cancelled) is out of memory before the next one is read.
//! * A command runs on its session's [`Budget`] ([`Budget::enter`]): the process's, or a test's own (`Session::isolated`).

mod budget;
mod entered;
mod handle;
mod hold;
mod reservation;
mod turn;

pub use reservation::{Reservation, SLICE_BYTES};

pub use hold::Hold;

pub use budget::{Budget, read_limits, reserve_read, reserve_read_brief, reserve_read_waiting, waiting_reads};
pub use entered::Entered;
pub use turn::Turn;

pub(crate) use budget::limits_beside;
use std::cell::RefCell;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use web_time::Instant;

/// How long a read that finds the budget held by a read that is running waits for it, unless the caller sets another (`set_read_wait`): the longest a parse is let to run
/// (`diacraft_vsdx::timing`'s cases end in seconds), and more than the window's own progress card is willing to show.
pub const READ_WAIT: Duration = Duration::from_secs(30);

/// [`read_wait`], in milliseconds.
static READ_WAIT_MS: AtomicU64 = AtomicU64::new(30_000);

/// How often a reader that waits looks again at the ledger if nothing woke it: a wake that came before the wait began is not lost for longer than this.
const POLL: Duration = Duration::from_millis(20);

thread_local! {
    /// The budget the free functions of this module are on in this thread, while one is entered ([`Budget::enter`]); the process's when none is.
    static CURRENT: RefCell<Option<Budget>> = const { RefCell::new(None) };
}

/// A total of held bytes: the process has one (`PROCESS`), and a test makes its own so that what it counts is its own (`Budget::private`, or a
/// `static` of the unit tests below).
#[derive(Debug)]
struct Ledger {
    /// Every byte that is held: what the holders of drawings and stencils hold, and what the reads that are running have reserved.
    total: AtomicU64,
    /// The part of `total` that the reads that are running have reserved, the slice of a read that does not wait included, and what the threads of a [`Turn`] hold.
    reserved: AtomicU64,
    /// The part of `reserved` that is a slice ([`SLICE_BYTES`]): room beside the budget, which no read waits for.
    slice: AtomicU64,
    /// How many threads have a [`Turn`] in which a read took the budget: each has a drawing to hand over, or is making it or letting go of it.
    turns: AtomicU64,
    /// How many readers are waiting for the room a read that is running holds.
    waiting: AtomicU64,
    /// What a waiting reader sleeps on, and what a reservation that is given back wakes ([`Ledger::reserve`]).
    gate: Mutex<()>,
    freed: Condvar,
    /// Where a waiting reader reads the time for the end of its wait: the machine's clock, or a test's ([`Ledger::timed`]).
    now: fn() -> Instant,
}

/// What a hold is in the ledger besides the total.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// The memory a drawing, a stencil or a caller's model holds.
    Held,
    /// The memory a read that is running has reserved for itself.
    Reserved,
    /// The room a read that does not wait was given beside the budget.
    Slice,
}

/// What a reservation took.
struct Taken {
    /// What the process held and had reserved when it was looked at, before this: the figure a refusal is beside.
    beside: u64,
    /// The part of that which reads that held the budget had reserved.
    reads: u64,
    /// What was taken.
    bytes: u64,
    kind: Kind,
}

impl Ledger {
    const fn new() -> Ledger {
        Ledger::timed(Instant::now)
    }

    /// A ledger whose waits read the time from `now`: [`Ledger::new`] gives the machine's clock, and a test gives one that it moves by hand.
    const fn timed(now: fn() -> Instant) -> Ledger {
        Ledger {
            total: AtomicU64::new(0),
            reserved: AtomicU64::new(0),
            slice: AtomicU64::new(0),
            turns: AtomicU64::new(0),
            waiting: AtomicU64::new(0),
            gate: Mutex::new(()),
            freed: Condvar::new(),
            now,
        }
    }

    fn total(&self) -> u64 {
        self.total.load(Ordering::Acquire)
    }

    /// What the reads that are running have reserved, and what the threads of other turns than this thread's own hold ([`Turn`]).
    fn reserved(&self) -> u64 {
        self.reserved.load(Ordering::Acquire).saturating_sub(turn::own(self).unwrap_or(0))
    }

    fn waiting(&self) -> u64 {
        self.waiting.load(Ordering::Acquire)
    }

    /// What the holders of drawings, stencils and models hold: the total less what the reads that are running have reserved.
    fn held(&self) -> u64 {
        self.total().saturating_sub(self.reserved())
    }

    /// What the reads that are running hold **of the budget**: what is reserved, less the slices (which are beside it).
    fn holding(&self) -> u64 {
        self.reserved().saturating_sub(self.slice.load(Ordering::Acquire))
    }

    /// Whether a read is running that the next one waits for: one that holds the budget, or one of another thread whose turn is not over ([`Turn`]).
    fn busy(&self) -> bool {
        self.holding() > 0 || self.turns.load(Ordering::Acquire) > u64::from(turn::own(self).is_some())
    }

    /// Counts the turn of a thread whose read has just taken the budget.
    fn turn_begins(&self) {
        let _gate = self.locked();
        update(&self.turns, |turns| turns.saturating_add(1));
    }

    /// The turn of a thread is over, and what it still holds, `holds` bytes, is a drawing's that was handed over: the readers that wait look again.
    fn turn_ends(&self, holds: u64) {
        {
            let _gate = self.locked();
            update(&self.reserved, |reserved| reserved.saturating_sub(holds));
            update(&self.turns, |turns| turns.saturating_sub(1));
        }
        self.freed.notify_all();
    }

    /// The gate, locked. **Every change of the reserved part is made under it, with the total's**, so that a reader that looks at the two under it sees them as one moment: a total
    /// that has the room of a read that is running and a reserved part that has not yet is not seen, and a reader is not told that no read is running when one is. (Nothing that runs with the
    /// gate held can panic, and a gate that was poisoned all the same still guards the same figures.)
    fn locked(&self) -> MutexGuard<'_, ()> {
        self.gate.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Adds `n` to the total for a hold of a drawing, a stencil or a model, and never wraps. In a thread's turn it is the read's until the turn is over.
    fn add(&self, n: u64) {
        if n == 0 {
            return;
        }
        if turn::holds_more(self, n) {
            let _gate = self.locked();
            update(&self.total, |total| total.saturating_add(n));
            update(&self.reserved, |reserved| reserved.saturating_add(n));
        } else {
            update(&self.total, |total| total.saturating_add(n));
        }
    }

    /// Takes `n` from the total (and from the reserved part, for a reservation), and never goes under nothing. A reservation of the budget that is given back wakes the readers that wait for it.
    fn take(&self, kind: Kind, n: u64) {
        if n == 0 {
            return;
        }
        match kind {
            Kind::Held => {
                let of_the_turn = turn::holds_less(self, n);
                let _gate = (of_the_turn > 0).then(|| self.locked());
                update(&self.total, |total| total.saturating_sub(n));
                update(&self.reserved, |reserved| reserved.saturating_sub(of_the_turn));
            }
            Kind::Reserved | Kind::Slice => {
                {
                    let _gate = self.locked();
                    update(&self.total, |total| total.saturating_sub(n));
                    update(&self.reserved, |reserved| reserved.saturating_sub(n));
                    if kind == Kind::Slice {
                        update(&self.slice, |slice| slice.saturating_sub(n));
                    }
                }
                if kind == Kind::Reserved {
                    self.freed.notify_all();
                }
                seams::room_given_back();
            }
        }
    }

    /// Takes all that is left of `budget` for a read, **in one step**: what was held (the figure the reservation is beside), what the reads that held the budget had reserved, and what is taken.
    /// What is held when this is asked and what is taken are one figure, so that two threads never take the same room. The gate is held (the guard is the proof): the drawings' holds change the
    /// total without it, and the compare-and-swap is what is exact against them.
    fn take_the_rest(&self, _gate: &MutexGuard<'_, ()>, budget: u64) -> Taken {
        let reads = self.holding();
        let mut seen = self.total.load(Ordering::Acquire);
        loop {
            let left = budget.saturating_sub(seen);
            match self.total.compare_exchange_weak(seen, seen.saturating_add(left), Ordering::AcqRel, Ordering::Acquire) {
                Ok(_) => {
                    update(&self.reserved, |reserved| reserved.saturating_add(left));
                    return Taken { beside: seen, reads, bytes: left, kind: Kind::Reserved };
                }
                Err(now) => seen = now,
            }
        }
    }

    /// Takes a slice of `slice` bytes beside the budget, if no slice is out: the gate is held.
    fn take_a_slice(&self, _gate: &MutexGuard<'_, ()>, slice: u64) -> Option<Taken> {
        if slice == 0 || self.slice.load(Ordering::Acquire) > 0 {
            return None;
        }
        let reads = self.holding();
        let beside = self.total();
        update(&self.total, |total| total.saturating_add(slice));
        update(&self.reserved, |reserved| reserved.saturating_add(slice));
        update(&self.slice, |out| out.saturating_add(slice));
        Some(Taken { beside, reads, bytes: slice, kind: Kind::Slice })
    }

    /// Reserves the room for a read of a file out of `budget`.
    ///
    /// **A read that finds the budget held by a read that is running waits for it, up to `wait`**: the read that ends gives its reservation back and wakes the readers that wait, and the
    /// first to look takes all that is left, once the turn of the thread that read is over ([`Turn`]). **While a read holds the budget it takes no part of what is free** (a drawing that is
    /// closed gives some back, and a reader that took it would be refused for want of room that is not the room it was to have). Room that drawings and stencils hold is not waited for
    /// (nothing a read does gives it back). When the wait is over, or was none, it takes what there is, which may be nothing: **and a read that is given a `slice` and finds the budget held
    /// takes the slice instead, when what is free is less**.
    /// The room and the reads that hold it are looked at under the gate, and the sleep gives the gate up in the same step, so that a read that ends is never missed.
    fn reserve(&self, budget: u64, wait: Duration, slice: u64) -> Taken {
        // A wait too long to add to the clock is no wait.
        let deadline = (self.now)().checked_add(wait);
        let mut gate = self.locked();
        let mut counted = false;
        while self.busy() {
            let Some(remaining) = deadline.and_then(|d| d.checked_duration_since((self.now)())).filter(|d| !d.is_zero()) else { break };
            if !counted {
                self.waiting.fetch_add(1, Ordering::AcqRel);
                counted = true;
            }
            // Woken, spuriously or at the end of the wait, the room is looked at again at the top.
            gate = match self.freed.wait_timeout(gate, remaining.min(POLL)) {
                Ok((gate, _)) => gate,
                Err(poisoned) => poisoned.into_inner().0,
            };
        }
        let held_by_reads = self.busy();
        let free = budget.saturating_sub(self.total());
        let taken = match self.take_a_slice(&gate, if held_by_reads && free < slice { slice } else { 0 }) {
            Some(taken) => taken,
            None => self.take_the_rest(&gate, budget),
        };
        drop(gate);
        if counted {
            self.waiting.fetch_sub(1, Ordering::AcqRel);
        }
        taken
    }
}

/// How long a read waits for the read that holds the budget: [`READ_WAIT`] unless it was set (`seams::set_read_wait`).
#[must_use]
pub fn read_wait() -> Duration {
    Duration::from_millis(READ_WAIT_MS.load(Ordering::Relaxed))
}

/// Changes `counter` by `change`, with a compare-and-swap loop: the other threads of the process add and take at the same time.
fn update(counter: &AtomicU64, change: impl Fn(u64) -> u64) {
    let mut seen = counter.load(Ordering::Acquire);
    while let Err(now) = counter.compare_exchange_weak(seen, change(seen), Ordering::AcqRel, Ordering::Acquire) {
        seen = now;
    }
}

/// The budget the free functions of this module are on: the one entered in this thread ([`Budget::enter`]), else the process's. A session enters its
/// own while a command runs, so the helpers deep in a command (a paste that reads a fragment, the check of a save) charge the budget of the session
/// that runs them, and take no signature for it.
#[must_use]
pub fn current() -> Budget {
    CURRENT.try_with(|current| current.borrow().clone()).ok().flatten().unwrap_or_else(Budget::process)
}

/// The bytes the current budget ([`current`]: the process's unless a session's command is running on another) holds that a read leaves room for: every [`Hold`] of a drawing, a stencil or a model
/// that is alive, summed. **The reservations of the reads that are running are not in it** ([`reserved`]): what a session's edit may leave of its model is the room the rest of the process
/// leaves it, and a read that is running holds all that is left of the budget, so that counting it there would take from an edit all its room, and an edit made while a cancelled Open still
/// parses would let go of every undo step it kept. **Nor is what the thread of a read holds before it has handed its drawing over** ([`Turn`]).
#[must_use]
pub fn held() -> u64 {
    current().held()
}

/// What the reads that are running have reserved ([`reserve_read`]) and the holds of drawings and stencils do not include: nothing when no file is
/// being read. A read is given the budget less [`held`] **and** this. A read takes its reservation after its file is loaded, and not before, so a
/// disk that does not answer holds nothing of the budget while it is waited for (a hung read thread would otherwise refuse every file after it). **What the thread of a read holds until it has
/// handed its drawing over is in it** ([`Turn`]).
#[must_use]
pub fn reserved() -> u64 {
    current().reserved()
}

/// The figure of a hold, locked. Nothing that runs with the lock held can panic, and a lock that was poisoned all the same still holds the figure.
fn locked(bytes: &Mutex<u64>) -> MutexGuard<'_, u64> {
    bytes.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(not(any(test, feature = "test-support")))]
mod seams {
    pub(super) fn room_given_back() {}
}

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../../unit-tests/crates/engine/src/io/disk/memory/seams.rs"]
pub mod seams;

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/disk/memory/tests.rs"]
mod tests;
