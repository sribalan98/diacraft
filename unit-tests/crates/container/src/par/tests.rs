use super::*;
use crate::fault;
use std::sync::{Arc, Condvar, Mutex};

/// A gate a thread of a test waits at until the test opens it.
pub(super) struct Gate {
    open: Mutex<bool>,
    signal: Condvar,
}

/// Opens its gates when it is dropped, so that a test that fails with threads at a gate ends instead of waiting to join them.
pub(super) struct OpenAll(pub(super) Vec<Arc<Gate>>);

impl Gate {
    pub(super) fn new() -> Arc<Gate> {
        Arc::new(Gate { open: Mutex::new(false), signal: Condvar::new() })
    }

    pub(super) fn wait(&self) {
        let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        while !*open {
            open = self.signal.wait(open).unwrap_or_else(PoisonError::into_inner);
        }
    }

    pub(super) fn open(&self) {
        *self.open.lock().unwrap_or_else(PoisonError::into_inner) = true;
        self.signal.notify_all();
    }
}

impl Drop for OpenAll {
    fn drop(&mut self) {
        for gate in &self.0 {
            gate.open();
        }
    }
}

#[test]
fn the_count_is_the_setting_when_it_is_a_whole_number_held_to_the_range_and_else_the_cores_less_one() {
    assert_eq!(from_setting(Some("4"), 32), 4);
    assert_eq!(from_setting(Some(" 31 "), 32), 31);
    assert_eq!(from_setting(Some("0"), 32), 1, "none is the single-threaded path");
    assert_eq!(from_setting(Some("1"), 32), 1);
    assert_eq!(from_setting(Some("64"), 32), 64);
    assert_eq!(from_setting(Some("65"), 32), MAX_THREADS);
    assert_eq!(from_setting(Some("99999999999999999999999"), 32), 31, "a number past a word is no number");
    assert_eq!(from_setting(Some("-3"), 32), 31);
    assert_eq!(from_setting(Some("many"), 32), 31);
    assert_eq!(from_setting(None, 32), 31);
    assert_eq!(from_setting(None, 2), 1);
    assert_eq!(from_setting(None, 1), 1, "a core is left for the window, and at least one is had");
    assert_eq!(from_setting(None, 0), 1);
    assert_eq!(from_setting(None, 500), MAX_THREADS);
    assert_eq!(from_setting(Some(" 7 "), 32), 7);
    assert_eq!(from_setting(Some("9999"), 32), MAX_THREADS);
    assert_eq!(from_setting(Some("many"), 4), 3, "text that is not a number is not an override");
    assert_eq!(from_setting(Some("-2"), 4), 3);
}

#[test]
fn the_address_space_limit_is_read_from_the_text_of_the_systems_limits() {
    let text = "Limit                     Soft Limit           Hard Limit           Units     \nMax cpu time              unlimited            unlimited            seconds   \nMax address space         3072000000           unlimited            bytes     \nMax locked memory         8388608              8388608              bytes     \n";
    assert_eq!(limit_in(text), Some(3_072_000_000));
    assert_eq!(limit_in(&text.replace("3072000000", "unlimited")), None);
    assert_eq!(limit_in("Max cpu time unlimited unlimited seconds\n"), None);
    assert_eq!(limit_in(""), None);
    assert_eq!(limit_in("Max address space"), None);
    assert_eq!(limit_in("Max address space         -3 unlimited bytes"), None);
}

fn all(workers: usize, count: usize) -> Vec<usize> {
    lane(workers, |lane: &Lane<'_, '_, usize>| {
        for i in 0..count {
            // Tasks of uneven length finish out of order.
            lane.submit(1, move || {
                if i % 3 == 0 {
                    std::thread::sleep(std::time::Duration::from_millis(3));
                }
                i
            });
        }
        let mut out = Vec::new();
        while let Some(result) = lane.take() {
            out.push(result.unwrap_or(usize::MAX));
        }
        out
    })
}

#[test]
fn results_come_in_the_order_the_tasks_were_given_at_any_number_of_workers() {
    let expected: Vec<usize> = (0..40).collect();
    for workers in [0, 1, 2, 7, 31, 64, 500] {
        assert_eq!(all(workers, 40), expected, "{workers} workers");
    }
}

#[test]
fn try_take_never_waits_and_gives_only_the_oldest_when_it_is_made() {
    lane(2, |lane: &Lane<'_, '_, u32>| {
        assert!(lane.try_take().is_none(), "nothing given");
        let gate = Arc::new((Mutex::new(false), Condvar::new()));
        let held = Arc::clone(&gate);
        lane.submit(5, move || {
            let (open, signal) = &*held;
            let mut now = open.lock().unwrap_or_else(PoisonError::into_inner);
            while !*now {
                now = signal.wait(now).unwrap_or_else(PoisonError::into_inner);
            }
            1
        });
        lane.submit_done(1, 2);
        // The second is made and the first is not: nothing is given, in order.
        assert!(lane.try_take().is_none());
        assert_eq!((lane.pending(), lane.charged()), (2, 6));
        *gate.0.lock().unwrap_or_else(PoisonError::into_inner) = true;
        gate.1.notify_all();
        assert_eq!(lane.take(), Some(Ok(1)));
        assert_eq!(lane.try_take(), Some(Ok(2)));
        assert!(lane.try_take().is_none());
        assert_eq!((lane.pending(), lane.charged()), (0, 0));
    });
}

#[test]
fn a_worker_the_system_is_slow_to_start_is_counted_free_and_no_other_is_started_for_the_task_it_will_take() {
    // The second worker is held back as it starts, as a loaded system holds a new thread back. The first runs the first task and then the second, and is never seen
    // waiting. A third task given then is the held worker's to take: no third worker is started for it, since two tasks are the most that were ever in flight.
    let held = Gate::new();
    let (first, second, running) = (Gate::new(), Gate::new(), Gate::new());
    let hold: Arc<dyn Fn(usize) + Send + Sync> = {
        let held = Arc::clone(&held);
        Arc::new(move |place: usize| {
            if place == 1 {
                held.wait();
            }
        })
    };
    let out = lane_with(31, Starter(fault::Hold(Some(hold))), |lane: &Lane<'_, '_, u32>| {
        let _open = OpenAll(vec![Arc::clone(&held), Arc::clone(&first), Arc::clone(&second), Arc::clone(&running)]);
        let (gate, started) = (Arc::clone(&first), Arc::clone(&running));
        lane.submit(1, move || {
            started.open();
            gate.wait();
            1
        });
        // The first worker holds the first task.
        running.wait();
        let gate = Arc::clone(&second);
        lane.submit(1, move || {
            gate.wait();
            2
        });
        assert_eq!(lane.started(), 2, "a second task while the first runs starts a second worker");
        first.open();
        assert_eq!(lane.take(), Some(Ok(1)));
        // The first worker took the second task in the hold of the lock that showed the first result; the held one has not started.
        lane.submit(1, || 3);
        assert_eq!(lane.started(), 2, "a worker that is starting is free: no third is started for the task it will take");
        held.open();
        second.open();
        vec![lane.take(), lane.take(), lane.take()]
    });
    assert_eq!(out, vec![Some(Ok(2)), Some(Ok(3)), None]);
}

#[test]
fn run_ordered_gives_every_result_in_order_and_a_panic_in_its_place() {
    for workers in [0, 1, 5, 31] {
        let tasks: Vec<Ordered<'_, usize>> = (0..30usize)
            .map(|i| Ordered {
                charge: 10,
                task: Box::new(move || {
                    if i == 7 {
                        panic!("a task of a test that panics");
                    }
                    i
                }),
            })
            .collect();
        let out = run_ordered(workers, 25, tasks);
        assert_eq!(out.len(), 30, "{workers} workers");
        for (i, result) in out.iter().enumerate() {
            assert_eq!(*result, if i == 7 { Err(Failed) } else { Ok(i) }, "{workers} workers, task {i}");
        }
    }
}
