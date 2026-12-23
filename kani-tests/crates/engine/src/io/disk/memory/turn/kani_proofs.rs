//! Kani proofs of the ledger of the readers' memory with a [`Turn`], in one thread: what a turn gives up ([`holds_less`]), what is left of the reserved part when a turn is over, and whom
//! a read waits for ([`Ledger::busy`]).
//!
//! A harness runs one thread: what two threads do to the ledger at once is not proved, and the unit tests hold it.

use std::marker::PhantomData;
use std::mem::ManuallyDrop;
use std::sync::Condvar;
use std::sync::atomic::Ordering;

use super::super::handle::Handle;
use super::super::{Kind, Ledger};
use super::{Stage, Turn, holds_less, own, with_stage};

/// The ledger the laws are about, and another one.
static LEDGER: Ledger = Ledger::new();
static OTHER: Ledger = Ledger::new();

/// In place of `Condvar::notify_all`, a system call: no other thread is there to wake.
#[expect(dead_code, reason = "the stub's stand-in for `Condvar::notify_all`: only `kani::stub` names it")]
fn wakes_nobody(_: &Condvar) {}

/// The stage of a turn that is reading on `ledger` and has come to hold `holds` bytes there.
fn reading(ledger: &'static Ledger, holds: u64) -> Stage {
    Stage::Reading { ledger: ManuallyDrop::new(Handle::Static(ledger)), holds }
}

/// Puts the thread at any stage: no turn, a turn in which no read took the budget, or one that counts on [`OTHER`] or on [`LEDGER`] with any holds. → what it holds on [`LEDGER`], if it
/// counts there.
fn any_stage() -> Option<u64> {
    let holds: u64 = kani::any();
    let (stage, own) = match kani::any::<u8>() {
        0 => (Stage::Idle, None),
        1 => (Stage::Begun, None),
        2 => (reading(&OTHER, holds), None),
        _ => (reading(&LEDGER, holds), Some(holds)),
    };
    with_stage((), |of_the_thread| *of_the_thread = stage);
    own
}

/// [`holds_less`] at **every** stage and for **every** number of bytes let go of: never more than those bytes and never more than the turn held, and all of the one or of the other; the turn
/// holds exactly that much less. A turn that does not count on the ledger, or none, gives up nothing, and a turn on another ledger keeps what it holds.
#[kani::proof]
#[kani::unwind(2)]
fn a_turn_gives_up_what_its_thread_lets_go_of_and_never_more_than_it_held() {
    let (before, elsewhere, n): (Option<u64>, Option<u64>, u64) = (any_stage(), own(&OTHER), kani::any());
    let given = holds_less(&LEDGER, n);
    match before {
        Some(held) => {
            assert!(given <= n && given <= held);
            assert!(given == n || given == held);
            assert!(own(&LEDGER) == Some(held - given));
        }
        None => {
            assert!(given == 0);
            assert!(own(&LEDGER).is_none());
        }
    }
    assert!(own(&OTHER) == elsewhere);
    let held = before.unwrap_or(0);
    kani::cover!((given == n) & (n > 0) & (held > n), "all of it is the turn's");
    kani::cover!((given < n) & (given > 0), "more than the turn held");
    kani::cover!((elsewhere == Some(7)) & (n > 7), "a turn on another ledger");
}

/// One hold made ([`Ledger::add`]), or one hold, reservation or slice given back ([`Ledger::take`]), of **any** size in **any** state of a turn that is reading, and then the end of the turn.
/// After the step the reserved part is what the running reads have reserved and the other turns hold (less a reservation given back) and what the turn holds, so never more than the total,
/// which moved by exactly the step's bytes. When the turn is over the reserved part is without the turn's holds, and those are the drawings'. The state before the step is any that a step
/// leaves, so this is the law of any number of steps in any order.
///
/// The bytes in the ledger are counted in 64 bits, and nothing gives back more than is held: `Hold` and `Reservation` give back what they added.
#[kani::proof]
#[kani::unwind(2)]
#[kani::stub(std::sync::Condvar::notify_all, wakes_nobody)]
fn the_reserved_part_is_what_it_was_without_the_turn_when_the_turn_is_over_and_never_more_than_the_total() {
    // What the running reads have reserved and the other turns hold, the slice that is in it, what the turn holds and what the drawings hold.
    let (reads, slice, holds, drawings): (u64, u64, u64, u64) = (kani::any(), kani::any(), kani::any(), kani::any());
    let others: u64 = kani::any();
    kani::assume(slice <= reads && others < u64::MAX);
    let sum = reads.checked_add(holds).and_then(|reserved| reserved.checked_add(drawings));
    kani::assume(sum.is_some());
    let before = sum.unwrap_or(0);
    LEDGER.total.store(before, Ordering::Relaxed);
    LEDGER.reserved.store(reads + holds, Ordering::Relaxed);
    LEDGER.slice.store(slice, Ordering::Relaxed);
    LEDGER.turns.store(others + 1, Ordering::Relaxed);
    with_stage((), |stage| *stage = reading(&LEDGER, holds));

    let n: u64 = kani::any();
    let given_back = match kani::any::<u8>() {
        0 => None,
        1 => Some(Kind::Held),
        2 => Some(Kind::Reserved),
        _ => Some(Kind::Slice),
    };
    let left = match given_back {
        None => {
            kani::assume(n <= u64::MAX - before);
            LEDGER.add(n);
            reads
        }
        Some(kind) => {
            kani::assume(match kind {
                Kind::Held => n <= holds + drawings,
                Kind::Reserved => n <= reads - slice,
                Kind::Slice => n <= slice,
            });
            LEDGER.take(kind, n);
            if kind == Kind::Held { reads } else { reads - n }
        }
    };
    let (total, reserved, of_the_turn) = (LEDGER.total(), LEDGER.reserved.load(Ordering::Relaxed), own(&LEDGER));
    assert!(total == if given_back.is_none() { before + n } else { before - n });
    assert!(of_the_turn.is_some());
    let of_the_turn = of_the_turn.unwrap_or(0);
    assert!(reserved == left + of_the_turn);
    assert!(reserved <= total);

    drop(Turn { began: true, thread: PhantomData });
    assert!(LEDGER.reserved.load(Ordering::Relaxed) == left);
    assert!(LEDGER.total() == total && LEDGER.held() == total - left);
    assert!(LEDGER.turns.load(Ordering::Relaxed) == others && own(&LEDGER).is_none());
    kani::cover!(given_back.is_none() & (of_the_turn > holds), "a drawing made in the turn");
    kani::cover!((given_back == Some(Kind::Held)) & (n > holds) & (holds > 0), "a hold let go of that is the turn's in part");
    kani::cover!((given_back == Some(Kind::Reserved)) & (left == 0) & (of_the_turn > 0), "a reservation given back, and the drawing left");
    kani::cover!((given_back == Some(Kind::Slice)) & (n > 0), "a slice given back");
}

/// [`Ledger::busy`] at **every** stage of the thread and for **every** ledger: a read waits exactly for a read that holds the budget or for the turn of another thread. So it never waits for
/// its own turn, whatever that holds, nor for a slice.
#[kani::proof]
#[kani::unwind(2)]
fn a_read_waits_for_a_reservation_of_the_budget_or_the_turn_of_another_thread_and_never_for_its_own() {
    let own_holds = any_stage();
    // What the running reads have reserved of the budget and as slices, how many turns other threads have, and what those hold.
    let (budget, slice, others, theirs): (u64, u64, u64, u64) = (kani::any(), kani::any(), kani::any(), kani::any());
    kani::assume(others < u64::MAX && (others > 0 || theirs == 0));
    let sum = budget.checked_add(slice).and_then(|n| n.checked_add(theirs)).and_then(|n| n.checked_add(own_holds.unwrap_or(0)));
    kani::assume(sum.is_some());
    LEDGER.reserved.store(sum.unwrap_or(0), Ordering::Relaxed);
    LEDGER.slice.store(slice, Ordering::Relaxed);
    LEDGER.turns.store(others + u64::from(own_holds.is_some()), Ordering::Relaxed);
    let busy = LEDGER.busy();
    assert!(busy == (budget > 0 || others > 0));
    kani::cover!(!busy & (own_holds == Some(7)) & (slice > 0), "its own turn holds a drawing, and a slice is out");
    kani::cover!(busy & (budget == 0) & (theirs == 0), "the turn of another thread that has let go of its drawing");
}
