//! The service: promises through it, bounded waits, a clipboard that is not there, one that hangs or breaks, and the close at exit.

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use diacraft_clipboard::{Backend, CLOSE_WAIT, ClipboardError, Format, Item, MAX_OFFER_BYTES, MAX_PENDING, Pending, Persistence, Service};

use crate::fake::{Fake, Shared, count, counted, shapes};

const WAIT: Duration = Duration::from_secs(10);

/// A service over a fake, with the number of times it was opened.
fn fake() -> (Service, Shared, Arc<AtomicUsize>) {
    let board: Shared = Shared::default();
    let opened = Arc::new(AtomicUsize::new(0));
    let (b, o) = (Arc::clone(&board), Arc::clone(&opened));
    let service = Service::new(Box::new(move || {
        o.fetch_add(1, Ordering::SeqCst);
        Ok(Box::new(Fake::new(&b)) as Box<dyn Backend>)
    }))
    .unwrap();
    (service, board, opened)
}

#[test]
fn one_copy_offers_its_own_format_a_picture_and_text_and_a_paste_makes_only_its_own() {
    let (mut service, _board, _) = fake();
    let (own, picture) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
    let mut item = Item::new();
    item.promise(shapes(), counted(&own, b"shapes")).unwrap();
    item.promise(Format::Png, counted(&picture, b"picture")).unwrap();
    item.add(Format::Text, b"Alpha".to_vec()).unwrap();
    let written = service.put(item, WAIT).unwrap();
    assert_eq!(written.offered, [shapes(), Format::Png, Format::Text]);
    assert!(written.left_out.is_empty());
    assert_eq!((count(&own), count(&picture)), (0, 0));
    assert!(service.formats(WAIT).unwrap().contains(&"application/x-diacraft-shapes".to_owned()));
    assert_eq!((count(&own), count(&picture)), (0, 0), "listing makes nothing");
    assert_eq!(service.read(shapes(), 100, WAIT).unwrap(), Some(b"shapes".to_vec()));
    assert_eq!((count(&own), count(&picture)), (1, 0), "only the format asked for");
}

#[test]
fn a_new_copy_replaces_the_old_one_and_another_program_taking_the_clipboard_is_seen() {
    let (mut service, board, _) = fake();
    let old = Arc::new(AtomicUsize::new(0));
    let mut first = Item::new();
    first.promise(shapes(), counted(&old, b"first")).unwrap();
    service.put(first, WAIT).unwrap();
    assert_eq!(service.owns(WAIT), Ok(true));
    service.put(Item::text("second").unwrap(), WAIT).unwrap();
    assert_eq!(service.read(Format::Text, 100, WAIT).unwrap(), Some(b"second".to_vec()));
    assert_eq!(service.read(shapes(), 100, WAIT), Ok(None), "the old copy is gone");
    assert_eq!(count(&old), 0, "and what it promised was never made");
    board.lock().unwrap().taken = true;
    assert_eq!(service.owns(WAIT), Ok(false));
}

#[test]
fn an_unknown_format_is_not_on_the_clipboard_and_a_cap_is_held_to_the_most_a_format_may_be() {
    let (mut service, board, _) = fake();
    service.put(Item::text("t").unwrap(), WAIT).unwrap();
    assert_eq!(service.read(Format::Png, usize::MAX, WAIT), Ok(None));
    assert_eq!(service.read(Format::Text, 7, WAIT).unwrap(), Some(b"t".to_vec()));
    assert_eq!(board.lock().unwrap().caps, [MAX_OFFER_BYTES, 7]);
}

#[test]
fn more_than_the_cap_asked_for_is_refused_even_when_a_client_gives_it() {
    let (mut service, _board, _) = fake();
    service.put(Item::text("four").unwrap(), WAIT).unwrap();
    assert_eq!(service.read(Format::Text, 3, WAIT), Err(ClipboardError::TooLarge { limit: 3 }));
}

#[test]
fn a_missing_clipboard_says_so_and_is_tried_again_no_more_than_once_a_second() {
    let opened = Arc::new(AtomicUsize::new(0));
    let o = Arc::clone(&opened);
    let start = Instant::now();
    let elapsed = Arc::new(AtomicU64::new(0));
    let clock = Arc::clone(&elapsed);
    let mut service = Service::with_clock(
        Box::new(move || {
            o.fetch_add(1, Ordering::SeqCst);
            Err(ClipboardError::Unavailable("no display".to_owned()))
        }),
        move || start + Duration::from_millis(clock.load(Ordering::SeqCst)),
    )
    .unwrap();
    for _ in 0..20 {
        assert_eq!(service.put(Item::text("a").unwrap(), WAIT), Err(ClipboardError::Unavailable("no display".to_owned())));
        assert_eq!(service.owns(WAIT), Err(ClipboardError::Unavailable("no display".to_owned())));
    }
    assert_eq!(count(&opened), 1, "40 requests at once, one connection");
    elapsed.store(900, Ordering::SeqCst);
    assert_eq!(service.put(Item::text("a").unwrap(), WAIT), Err(ClipboardError::Unavailable("no display".to_owned())));
    assert_eq!(count(&opened), 1, "before a second has passed, no second try");
    elapsed.store(1_001, Ordering::SeqCst);
    assert_eq!(service.put(Item::text("a").unwrap(), WAIT), Err(ClipboardError::Unavailable("no display".to_owned())));
    assert_eq!(count(&opened), 2);
}

#[test]
fn a_clipboard_that_does_not_answer_costs_one_wait_and_nothing_queues_behind_it() {
    let (mut service, board, _) = fake();
    service.put(Item::text("slow").unwrap(), WAIT).unwrap();
    let (release, hold) = mpsc::channel();
    board.lock().unwrap().hold_read = Some(hold);
    assert_eq!(service.read(Format::Text, 100, Duration::from_millis(100)), Err(ClipboardError::Timeout));
    for _ in 0..100 {
        assert_eq!(service.read(Format::Text, 100, Duration::from_secs(60)), Err(ClipboardError::Busy));
        assert_eq!(service.put(Item::text("x").unwrap(), Duration::from_secs(60)), Err(ClipboardError::Busy));
    }
    assert_eq!(board.lock().unwrap().caps, [100], "only the timed-out read reached the client");
    release.send(()).unwrap();
    let answered = (0..500).find_map(|_| {
        std::thread::sleep(Duration::from_millis(10));
        service.read(Format::Text, 100, WAIT).ok()
    });
    assert_eq!(answered, Some(Some(b"slow".to_vec())), "once the answer is in, requests are made again");
}

#[test]
fn a_client_that_panics_is_a_failure_and_is_opened_again() {
    let (mut service, board, opened) = fake();
    service.put(Item::text("a").unwrap(), WAIT).unwrap();
    board.lock().unwrap().panic_read = true;
    assert!(matches!(service.read(Format::Text, 100, WAIT), Err(ClipboardError::Failed(_))));
    assert_eq!(service.read(Format::Text, 100, WAIT).unwrap(), Some(b"a".to_vec()));
    assert_eq!(count(&opened), 2);
}

#[test]
fn a_client_that_must_be_served_is_served_and_woken_for_a_request() {
    let (mut service, board, _) = fake();
    board.lock().unwrap().serving = true;
    service.put(Item::text("a").unwrap(), WAIT).unwrap();
    std::thread::sleep(Duration::from_millis(100));
    for _ in 0..20 {
        assert_eq!(service.owns(WAIT), Ok(true));
    }
    let seen = board.lock().unwrap();
    assert!(seen.served >= 1 && seen.woken >= 1, "served {} woken {}", seen.served, seen.woken);
}

#[test]
fn closing_hands_the_clipboard_over_once() {
    let (mut service, board, _) = fake();
    service.put(Item::text("a").unwrap(), WAIT).unwrap();
    assert!(service.close(WAIT));
    assert_eq!(board.lock().unwrap().closed, 1);
}

#[test]
fn a_service_that_never_opened_a_clipboard_closes_without_opening_one() {
    let (service, board, opened) = fake();
    assert!(service.close(WAIT));
    assert_eq!((count(&opened), board.lock().unwrap().closed), (0, 0));
}

#[test]
fn a_close_that_hangs_does_not_hold_the_program_at_exit() {
    let (mut service, board, _) = fake();
    service.put(Item::text("a").unwrap(), WAIT).unwrap();
    let (release, hold) = mpsc::channel();
    board.lock().unwrap().hold_close = Some(hold);
    assert!(!service.close(Duration::from_millis(100)), "the close is still busy");
    let end = Instant::now() + WAIT;
    while board.lock().unwrap().closed == 0 {
        assert!(Instant::now() < end, "the client's close never began");
        std::thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(board.lock().unwrap().closed, 1, "the client's close began once and was left waiting");
    release.send(()).unwrap();
}

#[test]
fn dropping_a_service_whose_client_is_stuck_does_not_wait_for_it() {
    let (mut service, board, _) = fake();
    service.put(Item::text("a").unwrap(), WAIT).unwrap();
    let (release, hold) = mpsc::channel();
    board.lock().unwrap().hold_read = Some(hold);
    assert_eq!(service.read(Format::Text, 100, Duration::from_millis(50)), Err(ClipboardError::Timeout));
    drop(service);
    // The read is still waiting on the client: the drop did not wait for it to answer.
    assert!(release.send(()).is_ok(), "the client's read still waits");
}

#[test]
fn dropping_a_service_whose_client_is_stuck_waits_a_bounded_time() {
    let (service, board, _) = fake();
    let limits = Arc::new(Mutex::new(Vec::new()));
    let asked = Arc::clone(&limits);
    // The wait at the end stands at its limit: it says how long it would wait and that the thread was not heard from. No time passes.
    let mut service = service.with_end_wait(move |_: &mpsc::Receiver<()>, limit| {
        asked.lock().unwrap().push(limit);
        Err(mpsc::RecvTimeoutError::Timeout)
    });
    service.put(Item::text("a").unwrap(), WAIT).unwrap();
    let (release, hold) = mpsc::channel();
    board.lock().unwrap().hold_read = Some(hold);
    assert_eq!(service.read(Format::Text, 100, Duration::from_millis(50)), Err(ClipboardError::Timeout));
    drop(service);
    assert_eq!(*limits.lock().unwrap(), [CLOSE_WAIT], "one wait, of CLOSE_WAIT");
    release.send(()).unwrap();
}

#[test]
fn a_write_the_caller_gave_up_on_is_still_made() {
    let board: Shared = Shared::default();
    let (b, gate) = (Arc::clone(&board), Mutex::new(Some(Duration::from_millis(300))));
    let mut service = Service::new(Box::new(move || {
        // The first connection to the system takes longer than the caller waits.
        if let Some(slow) = gate.lock().unwrap().take() {
            std::thread::sleep(slow);
        }
        Ok(Box::new(Fake::new(&b)) as Box<dyn Backend>)
    }))
    .unwrap();
    assert_eq!(service.put(Item::text("late").unwrap(), Duration::from_millis(20)), Err(ClipboardError::Timeout));
    let made = (0..500).any(|_| {
        std::thread::sleep(Duration::from_millis(10));
        board.lock().unwrap().item.is_some()
    });
    assert!(made);
}

#[test]
fn the_services_capabilities_are_the_clients() {
    let (mut service, _, _) = fake();
    let capabilities = service.capabilities(WAIT).unwrap();
    assert_eq!((capabilities.name, capabilities.late_render, capabilities.persistence), ("fake", true, Persistence::WhileRunning));
}

// ---- requests that are not waited for ------------------------------------------------------------------------------------------------------

/// A flag the service sets when a request has answered.
fn told() -> (Arc<AtomicUsize>, Box<dyn FnOnce() + Send>) {
    let calls = Arc::new(AtomicUsize::new(0));
    let seen = Arc::clone(&calls);
    (
        calls,
        Box::new(move || {
            seen.fetch_add(1, Ordering::SeqCst);
        }),
    )
}

/// Waits for the answer of `pending`, polling it as a window does.
fn answer<T>(pending: &mut Pending<T>) -> Result<T, ClipboardError> {
    let end = Instant::now() + WAIT;
    loop {
        if let Some(answer) = pending.poll() {
            return answer;
        }
        assert!(Instant::now() < end, "no answer");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn a_request_started_returns_at_once_and_answers_when_the_client_has() {
    let (mut service, board, _) = fake();
    service.put(Item::text("held").unwrap(), WAIT).unwrap();
    let (release, hold) = mpsc::channel();
    board.lock().unwrap().hold_read = Some(hold);
    let (calls, done) = told();
    let mut pending = service.start(WAIT, done, |client, deadline| client.read(&Format::Text, 100, deadline)).unwrap();
    assert!(pending.poll().is_none() && !pending.overdue());
    assert_eq!(count(&calls), 0);
    release.send(()).unwrap();
    assert_eq!(answer(&mut pending).unwrap(), Some(b"held".to_vec()));
    assert!(pending.poll().is_none(), "the answer is given once");
    // The word that it is answered comes after the answer can be had.
    let end = Instant::now() + WAIT;
    while count(&calls) == 0 {
        assert!(Instant::now() < end);
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(count(&calls), 1);
}

#[test]
fn requests_run_in_the_order_they_were_made_so_that_an_older_copy_never_covers_a_newer_one() {
    let (mut service, board, _) = fake();
    service.put(Item::text("first").unwrap(), WAIT).unwrap();
    let (release, hold) = mpsc::channel();
    board.lock().unwrap().hold_read = Some(hold);
    let mut slow = service.start(WAIT, told().1, |client, deadline| client.read(&Format::Text, 100, deadline)).unwrap();
    let mut copy = service.start(WAIT, told().1, |client, deadline| client.write(Item::text("second").unwrap(), deadline)).unwrap();
    let mut after = service.start(WAIT, told().1, |client, deadline| client.read(&Format::Text, 100, deadline)).unwrap();
    std::thread::sleep(Duration::from_millis(50));
    assert!(copy.poll().is_none() && after.poll().is_none(), "nothing overtakes the request that hangs");
    release.send(()).unwrap();
    assert_eq!(answer(&mut slow).unwrap(), Some(b"first".to_vec()));
    assert_eq!(answer(&mut copy).unwrap().offered, [Format::Text]);
    assert_eq!(answer(&mut after).unwrap(), Some(b"second".to_vec()));
}

#[test]
fn a_request_given_up_before_it_began_never_reaches_the_client() {
    let (mut service, board, _) = fake();
    service.put(Item::text("mine").unwrap(), WAIT).unwrap();
    let (release, hold) = mpsc::channel();
    board.lock().unwrap().hold_read = Some(hold);
    let mut slow = service.start(WAIT, told().1, |client, deadline| client.read(&Format::Text, 100, deadline)).unwrap();
    let mut dropped = service.start(WAIT, told().1, |client, deadline| client.write(Item::text("never").unwrap(), deadline)).unwrap();
    dropped.cancel();
    release.send(()).unwrap();
    answer(&mut slow).unwrap();
    assert_eq!(answer(&mut dropped), Err(ClipboardError::Failed("the request was given up before it began".to_owned())));
    assert_eq!(service.read(Format::Text, 100, WAIT).unwrap(), Some(b"mine".to_vec()));
}

#[test]
fn a_request_past_its_budget_is_overdue_and_not_failed_and_a_broken_client_fails_it() {
    let (mut service, board, _) = fake();
    service.put(Item::text("x").unwrap(), WAIT).unwrap();
    let (release, hold) = mpsc::channel();
    board.lock().unwrap().hold_read = Some(hold);
    let mut slow = service.start(Duration::from_millis(10), told().1, |client, deadline| client.read(&Format::Text, 100, deadline)).unwrap();
    std::thread::sleep(Duration::from_millis(60));
    assert!(slow.overdue());
    assert!(slow.poll().is_none(), "how it ends is not known yet");
    release.send(()).unwrap();
    // The fake keeps no deadline of its own: whatever it says in the end is the answer.
    let _ = answer(&mut slow);
    board.lock().unwrap().panic_read = true;
    let (calls, done) = told();
    let mut broken = service.start(WAIT, done, |client, deadline| client.read(&Format::Text, 100, deadline)).unwrap();
    assert!(matches!(answer(&mut broken), Err(ClipboardError::Failed(_))));
    let end = Instant::now() + WAIT;
    while count(&calls) == 0 {
        assert!(Instant::now() < end, "a broken client is told of too");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn a_hung_client_takes_no_more_than_a_few_requests() {
    let (mut service, board, _) = fake();
    service.put(Item::text("x").unwrap(), WAIT).unwrap();
    let (release, hold) = mpsc::channel();
    board.lock().unwrap().hold_read = Some(hold);
    let _slow = service.start(WAIT, told().1, |client, deadline| client.read(&Format::Text, 100, deadline)).unwrap();
    let mut taken = Vec::new();
    let refused = (0..64).find_map(|_| match service.start(WAIT, told().1, |client, deadline| client.owns(deadline)) {
        Ok(pending) => {
            taken.push(pending);
            None
        }
        Err(why) => Some(why),
    });
    assert_eq!(refused, Some(ClipboardError::Busy));
    assert!(taken.len() < MAX_PENDING, "{}", taken.len());
    release.send(()).unwrap();
}
