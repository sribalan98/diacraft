use super::*;

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::JoinHandle;
use std::time::Duration;

use web_time::Instant;

use super::super::{Hold, Reservation, SLICE_BYTES};

// Each test counts on a ledger of its own: the process's is shared with every other test of the binary, which holds and releases at the same time.

/// A wait that no test reaches the end of.
const LONG: Duration = Duration::from_secs(600);

/// A thread that reads a file for another one, with a turn: it does the steps of a read when the test tells it to, and says when each is done.
struct Reader {
    next: Sender<()>,
    done: Receiver<()>,
    thread: JoinHandle<()>,
}

impl Reader {
    /// A read that makes a drawing of `drawing` bytes on `ledger`, whose budget is `budget`. The first step is done when this returns: the read has the budget.
    fn begin(ledger: &'static Ledger, budget: u64, drawing: u64) -> Reader {
        let (next, step) = channel();
        let (say, done) = channel();
        let thread = std::thread::spawn(move || {
            let _turn = Turn::begin();
            let reading = Reservation::on(ledger, budget);
            say.send(()).unwrap();
            step.recv().unwrap();
            let drawing = Hold::on(ledger, drawing);
            drop(reading);
            say.send(()).unwrap();
            step.recv().unwrap();
            drop(drawing);
            say.send(()).unwrap();
            step.recv().unwrap();
        });
        let reader = Reader { next, done, thread };
        reader.done.recv().unwrap();
        reader
    }

    /// The next step: the read has its drawing and has given its room back, then the drawing is dropped.
    fn step(&self) {
        self.next.send(()).unwrap();
        self.done.recv().unwrap();
    }

    /// The turn ends with the thread.
    fn end(self) {
        self.next.send(()).unwrap();
        self.thread.join().unwrap();
    }
}

/// Waits until a read that waits on `ledger` has looked at the room three times more, by its readings of the clock (one for each look): a read that did not wait has stopped looking.
fn until_it_has_looked_again(ledger: &Ledger, looks: &AtomicU64) {
    let seen = looks.load(Ordering::SeqCst);
    while ledger.waiting() == 1 && looks.load(Ordering::SeqCst) < seen + 3 {
        std::thread::yield_now();
    }
}

#[test]
fn a_read_that_waits_is_given_the_budget_once_the_drawing_of_the_read_before_it_is_gone_and_not_what_that_drawing_leaves() {
    static LOOKS: AtomicU64 = AtomicU64::new(0);
    static LEDGER: Ledger = Ledger::timed(|| {
        LOOKS.fetch_add(1, Ordering::SeqCst);
        Instant::now()
    });
    let cancelled = Reader::begin(&LEDGER, 10_000, 6_000);
    let waiter = std::thread::spawn(|| Reservation::waiting(&LEDGER, 10_000, LONG));
    while LEDGER.waiting() == 0 {
        std::thread::yield_now();
    }
    cancelled.step();
    until_it_has_looked_again(&LEDGER, &LOOKS);
    assert_eq!(LEDGER.waiting(), 1, "the read before it has given its room back and still holds its drawing: the next one waits");
    assert_eq!((LEDGER.total(), LEDGER.reserved(), LEDGER.held()), (6_000, 6_000, 0), "what is held is the read's, and no drawing's");
    cancelled.step();
    until_it_has_looked_again(&LEDGER, &LOOKS);
    assert_eq!(LEDGER.waiting(), 1, "the drawing is given back in the ledger, and its thread has not said that it is out of memory");
    cancelled.end();
    let got = waiter.join().unwrap();
    assert_eq!((got.bytes(), got.beside(), got.beside_reads()), (10_000, 0, 0), "it is given all of the budget, beside nothing");
    drop(got);
    assert_eq!((LEDGER.total(), LEDGER.reserved(), LEDGER.waiting()), (0, 0, 0));
}

#[test]
fn a_drawing_that_is_handed_over_is_held_when_the_turn_is_over_and_a_read_that_waited_is_given_the_rest() {
    static LEDGER: Ledger = Ledger::new();
    let turn = Turn::begin();
    let reading = Reservation::on(&LEDGER, 10_000);
    let waiter = std::thread::spawn(|| Reservation::waiting(&LEDGER, 10_000, LONG));
    while LEDGER.waiting() == 0 {
        std::thread::yield_now();
    }
    let drawing = Hold::on(&LEDGER, 5_000);
    drawing.set(6_000);
    drop(reading);
    drop(turn);
    let got = waiter.join().unwrap();
    assert_eq!((got.bytes(), got.beside(), got.beside_reads()), (4_000, 6_000, 0));
    assert_eq!((LEDGER.held(), LEDGER.reserved()), (6_000, 4_000), "the drawing is one that the process holds");
    drop(got);
    // It is given back from any thread, as every hold.
    std::thread::spawn(move || drop(drawing)).join().unwrap();
    assert_eq!((LEDGER.total(), LEDGER.reserved(), LEDGER.held()), (0, 0, 0));
}

#[test]
fn a_read_that_must_not_wait_is_given_a_slice_beside_a_drawing_that_is_not_handed_over() {
    static LEDGER: Ledger = Ledger::new();
    const BUDGET: u64 = 10 * SLICE_BYTES;
    let read = Reader::begin(&LEDGER, BUDGET, BUDGET);
    read.step();
    let stencil = Reservation::brief(&LEDGER, BUDGET);
    assert_eq!(
        (stencil.bytes(), stencil.beside_reads()),
        (SLICE_BYTES, BUDGET),
        "the drawing is a read's that is running, and its room is not free yet"
    );
    drop(stencil);
    read.step();
    read.end();
    assert_eq!((LEDGER.total(), LEDGER.reserved()), (0, 0));
}

#[test]
fn a_thread_sees_what_it_holds_in_its_own_turn_as_held_and_does_not_wait_for_itself() {
    static LEDGER: Ledger = Ledger::new();
    const BUDGET: u64 = 10 * SLICE_BYTES;
    let turn = Turn::begin();
    drop(Reservation::on(&LEDGER, BUDGET));
    let drawing = Hold::on(&LEDGER, BUDGET - SLICE_BYTES / 2);
    assert_eq!((LEDGER.held(), LEDGER.reserved()), (BUDGET - SLICE_BYTES / 2, 0));
    // The stencils its drawing names: half a slice is left, and no slice is given beside a budget that no other read holds.
    let stencil = Reservation::brief(&LEDGER, BUDGET);
    assert_eq!((stencil.bytes(), stencil.beside_reads()), (SLICE_BYTES / 2, 0));
    drop(stencil);
    let next = Reservation::waiting(&LEDGER, BUDGET, LONG);
    assert_eq!(next.bytes(), SLICE_BYTES / 2, "a read of the same thread is given the rest at once");
    drop((next, drawing, turn));
    assert_eq!((LEDGER.total(), LEDGER.reserved()), (0, 0));
}

#[test]
fn a_turn_in_which_no_read_took_the_budget_keeps_nobody_waiting() {
    static LEDGER: Ledger = Ledger::new();
    let _turn = Turn::begin();
    let other = std::thread::spawn(|| Reservation::waiting(&LEDGER, 10_000, LONG).bytes()).join().unwrap();
    assert_eq!(other, 10_000, "a disk that does not answer holds nothing, and the next file is read");
    // Nor does a read that found nothing left: it is refused, and makes no drawing.
    let _full = std::thread::spawn(|| Hold::on(&LEDGER, 10_000)).join().unwrap();
    assert_eq!(Reservation::on(&LEDGER, 10_000).bytes(), 0);
    let other = std::thread::spawn(|| Reservation::waiting(&LEDGER, 11_000, LONG).bytes()).join().unwrap();
    assert_eq!(other, 1_000);
}

#[test]
fn a_turn_that_is_begun_in_another_ends_with_that_one() {
    static LEDGER: Ledger = Ledger::new();
    let outer = Turn::begin();
    drop(Turn::begin());
    drop(Reservation::on(&LEDGER, 10_000));
    let drawing = Hold::on(&LEDGER, 6_000);
    drop(Turn::begin());
    let seen = || std::thread::spawn(|| (LEDGER.held(), LEDGER.reserved())).join().unwrap();
    assert_eq!(seen(), (0, 6_000), "the turn is not over");
    drop(outer);
    assert_eq!(seen(), (6_000, 0));
    drop(drawing);
}

#[test]
fn a_turn_is_over_when_its_thread_panics() {
    static LEDGER: Ledger = Ledger::new();
    let outcome = std::thread::spawn(|| {
        let _turn = Turn::begin();
        let _reading = Reservation::on(&LEDGER, 10_000);
        let _drawing = Hold::on(&LEDGER, 6_000);
        panic!("a thread that ends in a panic in its turn");
    })
    .join();
    assert!(outcome.is_err(), "the thread panicked");
    let next = Reservation::waiting(&LEDGER, 10_000, LONG);
    assert_eq!((next.bytes(), next.beside()), (10_000, 0));
}

#[test]
fn a_turn_lets_go_of_the_ledger_it_counted_on_when_it_is_over() {
    let ledger = Arc::new(Ledger::new());
    let turn = Turn::begin();
    took_the_budget(&Handle::Shared(Arc::clone(&ledger)));
    assert_eq!(Arc::strong_count(&ledger), 2, "the stage of the thread keeps it");
    drop(turn);
    assert_eq!(Arc::strong_count(&ledger), 1);
}
