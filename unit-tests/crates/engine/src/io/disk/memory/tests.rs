use super::seams::{set_read_wait, when_room_given_back};
use super::*;

use std::sync::OnceLock;

// Each test counts on a ledger of its own: the process's is shared with every other test of the binary, which holds and releases at the same time.

/// A clock that a test moves by hand, for a ledger of its own: a fixed start plus what the test moved it, and it counts its readings (each look a waiting read takes reads it once).
struct HandClock {
    start: OnceLock<Instant>,
    moved_ms: AtomicU64,
    readings: AtomicU64,
}

impl HandClock {
    const fn new() -> HandClock {
        HandClock { start: OnceLock::new(), moved_ms: AtomicU64::new(0), readings: AtomicU64::new(0) }
    }

    fn read(&self) -> Instant {
        self.readings.fetch_add(1, Ordering::SeqCst);
        *self.start.get_or_init(Instant::now) + Duration::from_millis(self.moved_ms.load(Ordering::SeqCst))
    }

    fn advance(&self, by: Duration) {
        self.moved_ms.fetch_add(u64::try_from(by.as_millis()).unwrap(), Ordering::SeqCst);
    }

    fn readings(&self) -> u64 {
        self.readings.load(Ordering::SeqCst)
    }
}

/// Waits until a read waits on `ledger`, and checks that it reads the time from the hand clock: a ledger that did not would wait in real time.
fn until_a_read_waits(ledger: &Ledger, clock: &HandClock) {
    while ledger.waiting() == 0 {
        std::thread::yield_now();
    }
    assert!(clock.readings() > 0, "the wait reads the clock it was given");
}

#[test]
fn a_hold_adds_its_bytes_and_gives_them_back_when_it_is_dropped() {
    static LEDGER: Ledger = Ledger::new();
    assert_eq!(LEDGER.total(), 0);
    let one = Hold::on(&LEDGER, 1_000);
    let two = Hold::on(&LEDGER, 250);
    assert_eq!((one.bytes(), two.bytes(), LEDGER.total()), (1_000, 250, 1_250));
    drop(one);
    assert_eq!(LEDGER.total(), 250);
    drop(two);
    assert_eq!(LEDGER.total(), 0);
    // A hold of nothing is nothing.
    drop(Hold::on(&LEDGER, 0));
    assert_eq!(LEDGER.total(), 0);
}

#[test]
fn set_moves_the_total_by_the_difference_up_and_down_and_a_drop_gives_back_the_last_figure() {
    static LEDGER: Ledger = Ledger::new();
    let other = Hold::on(&LEDGER, 100);
    let hold = Hold::on(&LEDGER, 5_000);
    hold.set(8_000);
    assert_eq!((hold.bytes(), LEDGER.total()), (8_000, 8_100));
    hold.set(2_000);
    assert_eq!((hold.bytes(), LEDGER.total()), (2_000, 2_100));
    hold.set(2_000);
    assert_eq!(LEDGER.total(), 2_100, "the same figure changes nothing");
    hold.set(0);
    assert_eq!(LEDGER.total(), 100);
    hold.set(7);
    drop(hold);
    assert_eq!(LEDGER.total(), 100, "a drop gives back the last figure");
    drop(other);
    assert_eq!(LEDGER.total(), 0);
}

#[test]
fn a_hold_in_a_thread_that_panics_is_given_back() {
    static LEDGER: Ledger = Ledger::new();
    let outcome = std::thread::spawn(|| {
        let _hold = Hold::on(&LEDGER, 4_321);
        assert_eq!(LEDGER.total(), 4_321);
        panic!("a thread that ends in a panic while it holds");
    })
    .join();
    assert!(outcome.is_err(), "the thread panicked");
    assert_eq!(LEDGER.total(), 0, "the unwind dropped the hold");
}

#[test]
fn holds_made_and_dropped_in_many_threads_leave_nothing() {
    static LEDGER: Ledger = Ledger::new();
    let threads: Vec<_> = (1..=8u64)
        .map(|n| {
            std::thread::spawn(move || {
                for k in 0..2_000u64 {
                    let hold = Hold::on(&LEDGER, n);
                    hold.set(n + k % 7);
                }
            })
        })
        .collect();
    for t in threads {
        t.join().unwrap();
    }
    assert_eq!(LEDGER.total(), 0);
}

#[test]
fn one_hold_set_from_two_threads_at_once_leaves_the_total_at_its_own_figure() {
    // Two threads change one hold (a figure that goes up and down with nothing else held): the total must be the hold's own figure when they are done. The hold took its new figure
    // and then moved the total, so a thread that took before the other had added was cut at nothing, and the total was left with what the other added for good.
    static LEDGER: Ledger = Ledger::new();
    let hold = Hold::on(&LEDGER, 0);
    std::thread::scope(|scope| {
        scope.spawn(|| (0..1_500_000u64).for_each(|k| hold.set(1_000_000 + k % 3)));
        scope.spawn(|| (0..1_500_000u64).for_each(|_| hold.set(0)));
    });
    assert_eq!(LEDGER.total(), hold.bytes(), "the total is the figure of the one hold that is in it");
    drop(hold);
    assert_eq!(LEDGER.total(), 0, "and a drop gives back all of it");
}

#[test]
fn the_total_neither_wraps_nor_goes_under_nothing() {
    static LEDGER: Ledger = Ledger::new();
    let a = Hold::on(&LEDGER, u64::MAX - 5);
    let b = Hold::on(&LEDGER, 100);
    assert_eq!(LEDGER.total(), u64::MAX, "it stops at the most");
    drop(b);
    drop(a);
    assert_eq!(LEDGER.total(), 0, "and a total that was cut at the most is never given back more than it has");
}

// ---------------------------------------------------------------------------------------------------------------------------------- the reservation of a read in flight

/// The probe of a test (`when_room_given_back`) is called in its own thread each time a read's room is given back, after the ledger has it back, and for nothing else: not for a hold of a
/// drawing, not for a reservation of nothing, not in another thread, and not once `run` is over.
#[test]
fn the_probe_of_a_test_is_called_when_a_read_gives_its_room_back_and_for_nothing_else() {
    use std::rc::Rc;
    static LEDGER: Ledger = Ledger::new();
    let calls = Rc::new(std::cell::Cell::new(Vec::new()));
    let probe = {
        let calls = Rc::clone(&calls);
        move || {
            let mut seen = calls.take();
            seen.push((LEDGER.total(), LEDGER.reserved()));
            calls.set(seen);
        }
    };
    when_room_given_back(probe, || {
        let drawing = Hold::on(&LEDGER, 1_000);
        let first = Reservation::on(&LEDGER, 10_000);
        let nothing = Reservation::on(&LEDGER, 10_000);
        drop(nothing);
        drop(drawing);
        std::thread::spawn(|| drop(Reservation::on(&LEDGER, 10_000))).join().unwrap();
        assert!(calls.take().is_empty(), "a hold, a reservation of nothing and another thread's reservation call nothing");
        drop(first);
        assert_eq!(calls.take(), [(0, 0)], "called once, with the room back in the ledger");
        let slice = Reservation::brief(&LEDGER, 10_000);
        drop(slice);
        assert_eq!(calls.take(), [(0, 0)], "a slice, or the rest that a read that must not wait takes, is a room too");
    });
    drop(Reservation::on(&LEDGER, 10_000));
    assert!(calls.take().is_empty(), "nothing once run is over");
}

#[test]
fn a_reservation_takes_what_is_left_of_the_budget_and_a_second_finds_nothing_until_the_first_is_dropped() {
    static LEDGER: Ledger = Ledger::new();
    let drawing = Hold::on(&LEDGER, 1_000);
    let first = Reservation::on(&LEDGER, 10_000);
    assert_eq!((first.bytes(), first.beside(), first.beside_reads()), (9_000, 1_000, 0));
    assert_eq!(LEDGER.held(), 1_000, "what is held is what the drawings hold, and the reservation is not in it");
    assert_eq!((LEDGER.total(), LEDGER.reserved()), (10_000, 9_000), "the reservation is in the total, and is told apart from what a drawing holds");
    // A read that is running at the same moment is given nothing, and says that a read is running.
    let second = Reservation::on(&LEDGER, 10_000);
    assert_eq!((second.bytes(), second.beside(), second.beside_reads()), (0, 10_000, 9_000));
    assert_eq!((LEDGER.total(), LEDGER.reserved()), (10_000, 9_000), "a reservation of nothing changes nothing");
    drop(second);
    assert_eq!((LEDGER.total(), LEDGER.reserved()), (10_000, 9_000), "and gives back nothing");
    drop(first);
    assert_eq!((LEDGER.total(), LEDGER.reserved()), (1_000, 0), "the first gives back all it took, and the drawing is still held");
    let third = Reservation::on(&LEDGER, 10_000);
    assert_eq!(third.bytes(), 9_000, "what was given back can be taken again");
    drop(third);
    drop(drawing);
    assert_eq!((LEDGER.total(), LEDGER.reserved()), (0, 0));
}

#[test]
fn a_reservation_beside_the_whole_budget_or_more_is_of_nothing_and_nothing_wraps() {
    static LEDGER: Ledger = Ledger::new();
    let drawing = Hold::on(&LEDGER, 20_000);
    let none = Reservation::on(&LEDGER, 10_000);
    assert_eq!((none.bytes(), none.beside()), (0, 20_000));
    assert_eq!(LEDGER.total(), 20_000, "nothing was taken from a total that is over the budget");
    assert_eq!(none.limits().max_memory, 0);
    drop((none, drawing));
    assert_eq!(LEDGER.total(), 0);
}

#[test]
fn the_limits_of_a_reservation_are_the_readers_own_with_the_memory_it_took() {
    static LEDGER: Ledger = Ledger::new();
    let _drawing = Hold::on(&LEDGER, 1_234_567);
    let reservation = Reservation::on(&LEDGER, diacraft_vsdx::MAX_MEMORY);
    let limits = reservation.limits();
    assert_eq!(limits.max_memory, diacraft_vsdx::MAX_MEMORY - 1_234_567);
    assert_eq!(limits.max_memory, reservation.bytes());
    let own = diacraft_vsdx::Limits::default();
    assert_eq!((limits.max_items, limits.max_xml_bytes), (own.max_items, own.max_xml_bytes), "every other limit is the reader's own");
}

#[test]
fn a_reservation_in_a_thread_that_panics_or_that_is_cancelled_is_given_back() {
    static LEDGER: Ledger = Ledger::new();
    let outcome = std::thread::spawn(|| {
        let reservation = Reservation::on(&LEDGER, 7_000);
        assert_eq!((reservation.bytes(), LEDGER.reserved()), (7_000, 7_000));
        panic!("a read that ends in a panic while it holds its reservation");
    })
    .join();
    assert!(outcome.is_err(), "the thread panicked");
    assert_eq!((LEDGER.total(), LEDGER.reserved()), (0, 0), "the unwind dropped the reservation");
    // A read that is cancelled still runs to its end (a thread cannot be stopped); the reservation goes with it, whether or not anyone waits for the answer.
    let (done, wait) = std::sync::mpsc::channel::<()>();
    let reader = std::thread::spawn(move || {
        let _reservation = Reservation::on(&LEDGER, 7_000);
        let _ = wait.recv();
    });
    while LEDGER.reserved() == 0 {
        std::thread::yield_now();
    }
    assert_eq!(LEDGER.total(), 7_000, "while it runs it holds");
    drop(done);
    reader.join().unwrap();
    assert_eq!((LEDGER.total(), LEDGER.reserved()), (0, 0), "and when it ends it gives it back");
}

#[test]
fn a_reservation_that_waits_is_given_the_room_when_the_read_that_holds_it_ends() {
    static LEDGER: Ledger = Ledger::new();
    let running = Reservation::on(&LEDGER, 10_000);
    assert_eq!(running.bytes(), 10_000);
    let waiter = std::thread::spawn(|| Reservation::waiting(&LEDGER, 10_000, std::time::Duration::from_secs(600)));
    // The reader is in the wait before the read that holds the room ends (the waiter is counted from the moment it waits).
    while LEDGER.waiting() == 0 {
        std::thread::yield_now();
    }
    assert_eq!(LEDGER.reserved(), 10_000, "the read that runs still holds, and the waiter has taken nothing");
    drop(running);
    let got = waiter.join().unwrap();
    assert_eq!(got.bytes(), 10_000, "the room the read held is the waiter's when it ends");
    assert_eq!(LEDGER.waiting(), 0, "and nobody waits");
    drop(got);
    assert_eq!((LEDGER.total(), LEDGER.reserved()), (0, 0));
}

#[test]
fn a_reservation_that_waits_gives_up_when_the_wait_ends_and_the_room_is_still_held() {
    static CLOCK: HandClock = HandClock::new();
    static LEDGER: Ledger = Ledger::timed(|| CLOCK.read());
    let running = Reservation::on(&LEDGER, 10_000);
    let waiter = std::thread::spawn(|| Reservation::waiting(&LEDGER, 10_000, Duration::from_secs(600)));
    until_a_read_waits(&LEDGER, &CLOCK);
    CLOCK.advance(Duration::from_secs(600));
    let none = waiter.join().unwrap();
    assert_eq!((none.bytes(), none.beside(), none.beside_reads()), (0, 10_000, 10_000), "nothing was taken, and it says a read holds the room");
    assert_eq!(LEDGER.waiting(), 0);
    drop((none, running));
    assert_eq!(LEDGER.total(), 0);
}

#[test]
fn a_reservation_does_not_wait_for_room_that_drawings_hold_and_no_read_gives_back() {
    static LEDGER: Ledger = Ledger::new();
    let drawing = Hold::on(&LEDGER, 20_000);
    // A wait of ten minutes that is not cut short would stay in this test until the runner ends it: no read holds, so there is nothing to wait for.
    let none = Reservation::waiting(&LEDGER, 10_000, std::time::Duration::from_secs(600));
    assert_eq!((none.bytes(), none.beside(), none.beside_reads()), (0, 20_000, 0));
    drop((none, drawing));
    assert_eq!(LEDGER.total(), 0);
}

#[test]
fn readers_that_wait_for_each_other_never_share_the_room_and_every_one_is_given_it_in_turn() {
    static LEDGER: Ledger = Ledger::new();
    static LIVE: AtomicU64 = AtomicU64::new(0);
    const BUDGET: u64 = 1_000;
    let threads: Vec<_> = (0..8)
        .map(|_| {
            std::thread::spawn(|| {
                let mut turns = 0u32;
                for _ in 0..200 {
                    let reservation = Reservation::waiting(&LEDGER, BUDGET, std::time::Duration::from_secs(600));
                    let bytes = reservation.bytes();
                    assert_eq!(bytes, BUDGET, "with no drawing held, each is given all of it in its turn");
                    let live = LIVE.fetch_add(bytes, Ordering::SeqCst) + bytes;
                    assert!(live <= BUDGET, "the reservations that are alive together are {live} of a budget of {BUDGET}");
                    LIVE.fetch_sub(bytes, Ordering::SeqCst);
                    turns += 1;
                }
                turns
            })
        })
        .collect();
    let turns: u32 = threads.into_iter().map(|t| t.join().unwrap()).sum();
    assert_eq!(turns, 8 * 200);
    assert_eq!((LEDGER.total(), LEDGER.reserved(), LEDGER.waiting()), (0, 0, 0));
}

#[test]
fn a_waiter_takes_no_part_of_the_room_a_drawing_gives_back_while_a_read_still_holds_the_budget() {
    // A drawing that is closed while a read waits gives part of the budget back, and the read that holds the rest has not ended. A waiter that took
    // that part would be given too little, and refused at once where main opens the file.
    static CLOCK: HandClock = HandClock::new();
    static LEDGER: Ledger = Ledger::timed(|| CLOCK.read());
    let drawing = Hold::on(&LEDGER, 4_000);
    let running = Reservation::on(&LEDGER, 10_000);
    assert_eq!(running.bytes(), 6_000);
    let waiter = std::thread::spawn(|| Reservation::waiting(&LEDGER, 10_000, std::time::Duration::from_secs(600)));
    until_a_read_waits(&LEDGER, &CLOCK);
    drop(drawing);
    // The waiter is given every chance to take what is free: it looks again every `POLL` and reads the clock at each look, and one that took it would have stopped waiting.
    let seen = CLOCK.readings();
    while LEDGER.waiting() == 1 && CLOCK.readings() < seen + 3 {
        std::thread::yield_now();
    }
    assert_eq!(LEDGER.waiting(), 1, "it is waiting still");
    assert_eq!((LEDGER.total(), LEDGER.reserved()), (6_000, 6_000), "and has taken nothing of the 4,000 that are free");
    drop(running);
    let got = waiter.join().unwrap();
    assert_eq!((got.bytes(), got.beside(), got.beside_reads()), (10_000, 0, 0), "it is given all of it when the read that held it has ended");
    assert_eq!(LEDGER.waiting(), 0);
}

#[test]
fn a_waiter_whose_wait_is_over_takes_what_there_is_and_says_a_read_holds_the_rest() {
    static CLOCK: HandClock = HandClock::new();
    static LEDGER: Ledger = Ledger::timed(|| CLOCK.read());
    let drawing = Hold::on(&LEDGER, 4_000);
    let running = Reservation::on(&LEDGER, 10_000);
    drop(drawing);
    let waiter = std::thread::spawn(|| Reservation::waiting(&LEDGER, 10_000, Duration::from_secs(600)));
    until_a_read_waits(&LEDGER, &CLOCK);
    CLOCK.advance(Duration::from_secs(600));
    let got = waiter.join().unwrap();
    assert_eq!((got.bytes(), got.beside(), got.beside_reads()), (4_000, 6_000, 6_000));
    drop((got, running));
    assert_eq!((LEDGER.total(), LEDGER.reserved(), LEDGER.waiting()), (0, 0, 0));
}

#[test]
fn a_brief_reservation_is_given_a_slice_beside_a_read_that_holds_the_budget_one_at_a_time_and_no_read_waits_for_a_slice() {
    static LEDGER: Ledger = Ledger::new();
    // A budget of ten slices, and a drawing of one.
    const SLICE: u64 = SLICE_BYTES;
    let (budget, drawing) = (10 * SLICE, Hold::on(&LEDGER, SLICE));
    // Nothing holds the budget: a brief read is given what is left, as any read is, and no slice.
    let alone = Reservation::brief(&LEDGER, budget);
    assert_eq!((alone.bytes(), alone.beside_reads()), (9 * SLICE, 0));
    drop(alone);
    let running = Reservation::on(&LEDGER, budget);
    assert_eq!(running.bytes(), 9 * SLICE);
    // A read holds it all: a brief read is given a slice, beside the budget, and a second finds none while the first is out.
    let first = Reservation::brief(&LEDGER, budget);
    assert_eq!((first.bytes(), first.beside(), first.beside_reads()), (SLICE, budget, 9 * SLICE));
    assert_eq!(
        (LEDGER.held(), LEDGER.holding(), LEDGER.reserved()),
        (SLICE, 9 * SLICE, 10 * SLICE),
        "the slice is reserved, and is not held and is not of the budget"
    );
    let second = Reservation::brief(&LEDGER, budget);
    assert_eq!(second.bytes(), 0);
    assert_eq!(LEDGER.reserved(), 10 * SLICE, "a second slice is not taken");
    // A read that waits does not wait for a slice: with the read that held the budget gone, it is given all that is left at once (ten minutes would be a test that did not end).
    drop((second, running));
    let waiter = Reservation::waiting(&LEDGER, budget, Duration::from_secs(600));
    assert_eq!(waiter.bytes(), 8 * SLICE, "it did not wait for the slice that is out, and is given what is left beside it and the drawing");
    drop((waiter, first));
    assert_eq!(
        (LEDGER.total(), LEDGER.reserved(), LEDGER.holding()),
        (SLICE, 0, 0),
        "and the slice that is given back leaves the figures as they were"
    );
    // The slice is taken again once it has been given back.
    let running = Reservation::on(&LEDGER, budget);
    let again = Reservation::brief(&LEDGER, budget);
    assert_eq!(again.bytes(), SLICE);
    drop((again, running, drawing));
    assert_eq!((LEDGER.total(), LEDGER.reserved()), (0, 0));
}

#[test]
fn a_brief_reservation_is_given_no_slice_when_drawings_hold_the_budget_and_no_read_runs() {
    // A slice is room beside a read that holds the budget. Drawings that hold the budget, and no read running, leave nothing for a read and no slice: the slice would be room beside
    // nothing, on top of a budget that is held.
    static LEDGER: Ledger = Ledger::new();
    const BUDGET: u64 = 10 * SLICE_BYTES;
    let drawings = Hold::on(&LEDGER, BUDGET);
    let brief = Reservation::brief(&LEDGER, BUDGET);
    assert_eq!((brief.bytes(), brief.beside(), brief.beside_reads()), (0, BUDGET, 0));
    assert_eq!((LEDGER.total(), LEDGER.reserved(), LEDGER.slice.load(Ordering::Acquire)), (BUDGET, 0, 0), "nothing was taken, and no slice is out");
    let past = Hold::on(&LEDGER, 3 * SLICE_BYTES);
    let brief_past = Reservation::brief(&LEDGER, BUDGET);
    assert_eq!(brief_past.bytes(), 0, "drawings past the budget leave nothing either");
    drop((brief, brief_past, past, drawings));
    assert_eq!(LEDGER.total(), 0);
}

#[test]
fn a_brief_reservation_is_given_what_is_free_and_not_a_slice_when_that_is_a_slice_or_more() {
    static LEDGER: Ledger = Ledger::new();
    let drawing = Hold::on(&LEDGER, 5 * SLICE_BYTES);
    let running = Reservation::on(&LEDGER, 10 * SLICE_BYTES);
    assert_eq!(running.bytes(), 5 * SLICE_BYTES);
    drop(drawing);
    let brief = Reservation::brief(&LEDGER, 10 * SLICE_BYTES);
    assert_eq!((brief.bytes(), brief.beside_reads()), (5 * SLICE_BYTES, 5 * SLICE_BYTES), "what is free, which is more than a slice");
    assert_eq!(LEDGER.slice.load(Ordering::Acquire), 0, "and no slice is out");
    drop((brief, running));
    assert_eq!(LEDGER.total(), 0);
}

#[test]
fn the_wait_a_read_is_given_is_the_one_that_was_set_and_is_thirty_seconds_until_then() {
    assert_eq!(read_wait(), READ_WAIT);
    assert_eq!(READ_WAIT, Duration::from_secs(30));
    set_read_wait(Duration::from_millis(1_234));
    assert_eq!(read_wait(), Duration::from_millis(1_234));
    set_read_wait(Duration::ZERO);
    assert_eq!(read_wait(), Duration::ZERO);
    set_read_wait(READ_WAIT);
    assert_eq!(read_wait(), READ_WAIT);
}

#[test]
fn the_figures_of_a_budget_follow_the_reads_that_run_the_reads_that_wait_and_the_holds() {
    // A budget of this test's own: the process's is shared with every other test of the binary when the tests run in one process.
    let budget = Budget::private();
    assert_eq!((budget.held(), budget.reserved(), budget.waiting_reads()), (0, 0, 0));
    let drawing = budget.hold(5_000);
    assert_eq!((budget.held(), budget.reserved()), (5_000, 0));
    assert_eq!(budget.read_limits().max_memory, diacraft_vsdx::MAX_MEMORY - 5_000, "a read made now is given the budget less what is held");
    let running = budget.reserve_read();
    assert_eq!(running.bytes(), diacraft_vsdx::MAX_MEMORY - 5_000);
    assert_eq!((budget.held(), budget.reserved()), (5_000, running.bytes()), "the reservation is not held, and is reserved");
    assert_eq!(budget.read_limits().max_memory, 0, "and a read made now is given nothing");
    let waiter = std::thread::spawn({
        let budget = budget.clone();
        move || budget.reserve_read_waiting(Duration::from_secs(600))
    });
    while budget.waiting_reads() == 0 {
        std::thread::yield_now();
    }
    assert_eq!(budget.waiting_reads(), 1);
    drop(running);
    let got = waiter.join().unwrap();
    assert_eq!((got.bytes(), budget.waiting_reads(), budget.reserved()), (diacraft_vsdx::MAX_MEMORY - 5_000, 0, got.bytes()));
    drop((got, drawing));
    assert_eq!((budget.held(), budget.reserved(), budget.waiting_reads()), (0, 0, 0));
}

#[test]
fn a_private_budget_counts_nothing_of_another_and_is_given_back_from_any_thread() {
    // (The process's budget is shared with every other test of the binary, so what it holds cannot be asserted in a process that runs them together: two budgets of this test's own.)
    let (process, own, other) = (Budget::process(), Budget::private(), Budget::private());
    assert!(process.is_process() && !own.is_process());
    assert!(own.is_same(&own.clone()) && !own.is_same(&process) && !own.is_same(&other) && process.is_same(&Budget::process()));
    let held = own.hold(7_000);
    let reading = own.reserve_read();
    assert_eq!((own.held(), own.reserved(), reading.bytes()), (7_000, diacraft_vsdx::MAX_MEMORY - 7_000, diacraft_vsdx::MAX_MEMORY - 7_000));
    // What the one holds and reads is nothing of the other's: a read on the other budget is given all of it, as if nothing ran.
    assert_eq!((other.held(), other.reserved(), other.waiting_reads()), (0, 0, 0));
    let beside = other.reserve_read();
    assert_eq!((beside.bytes(), beside.beside(), beside.beside_reads()), (diacraft_vsdx::MAX_MEMORY, 0, 0));
    drop(beside);
    // A hold and a reservation made in one thread are given back from another.
    std::thread::spawn(move || drop((held, reading))).join().unwrap();
    assert_eq!((own.held(), own.reserved()), (0, 0));
}

#[test]
fn the_free_functions_are_on_the_budget_that_is_entered_in_the_thread_and_on_the_process_where_none_is() {
    let (own, inner) = (Budget::private(), Budget::private());
    assert!(current().is_process(), "nothing entered: the process's");
    {
        let _entered = own.enter();
        assert!(current().is_same(&own));
        let hold = Hold::new(1_234);
        assert_eq!((held(), own.held()), (1_234, 1_234), "a hold is on the budget that is current");
        {
            let _nested = inner.enter();
            assert!(current().is_same(&inner), "the budget entered last is the current one");
            let nested = Hold::new(5);
            assert_eq!((inner.held(), own.held()), (5, 1_234));
            drop(nested);
        }
        assert!(current().is_same(&own), "and the one before it comes back when its guard is dropped");
        // Another thread has entered nothing: it is on the process's budget.
        std::thread::scope(|scope| {
            scope.spawn(|| assert!(current().is_process())).join().unwrap();
        });
        // A hold goes back to the budget it was made on, whichever is current when it is dropped.
        let elsewhere = inner.enter();
        drop(hold);
        assert_eq!(own.held(), 0);
        drop(elsewhere);
    }
    assert!(current().is_process(), "all guards dropped: the process's again");
    assert_eq!((own.held(), inner.held()), (0, 0));
}

#[test]
fn reservations_made_in_many_threads_never_share_the_same_room() {
    static LEDGER: Ledger = Ledger::new();
    static LIVE: AtomicU64 = AtomicU64::new(0);
    const BUDGET: u64 = 1_000;
    let threads: Vec<_> = (0..8)
        .map(|_| {
            std::thread::spawn(|| {
                let mut took = 0u64;
                for _ in 0..20_000 {
                    let reservation = Reservation::on(&LEDGER, BUDGET);
                    let bytes = reservation.bytes();
                    took += bytes;
                    let live = LIVE.fetch_add(bytes, Ordering::SeqCst) + bytes;
                    assert!(live <= BUDGET, "the reservations that are alive together are {live} of a budget of {BUDGET}");
                    assert!(LEDGER.total() <= BUDGET, "the total is never past the budget when only reads hold");
                    LIVE.fetch_sub(bytes, Ordering::SeqCst);
                }
                took
            })
        })
        .collect();
    let took: u64 = threads.into_iter().map(|t| t.join().unwrap()).sum();
    assert!(took > 0, "some read was given room");
    assert_eq!((LEDGER.total(), LEDGER.reserved(), LIVE.load(Ordering::SeqCst)), (0, 0, 0));
}
