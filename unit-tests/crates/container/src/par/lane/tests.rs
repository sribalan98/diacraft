use super::super::lane;
use super::super::tests::{Gate, OpenAll};
use super::*;
use std::sync::Arc;

#[test]
fn a_lane_with_nothing_given_has_nothing_to_take_and_nothing_charged() {
    lane(4, |lane: &Lane<'_, '_, u8>| {
        assert!(lane.take().is_none());
        assert_eq!((lane.pending(), lane.charged()), (0, 0));
    });
}

#[test]
fn the_charge_of_a_task_is_held_until_its_result_is_taken_and_then_given_back() {
    lane(3, |lane: &Lane<'_, '_, u32>| {
        lane.submit(100, || 1);
        lane.submit(20, || 2);
        lane.submit_done(3, 3);
        assert_eq!((lane.pending(), lane.charged()), (3, 123));
        assert_eq!(lane.take(), Some(Ok(1)));
        assert_eq!((lane.pending(), lane.charged()), (2, 23));
        assert_eq!(lane.take(), Some(Ok(2)));
        assert_eq!(lane.take(), Some(Ok(3)));
        assert_eq!((lane.pending(), lane.charged()), (0, 0));
        assert_eq!(lane.take(), None);
    });
}

#[test]
fn a_task_that_panics_is_an_error_in_its_place_and_the_tasks_round_it_are_not_lost() {
    for workers in [0, 1, 4] {
        let seen = lane(workers, |lane: &Lane<'_, '_, u32>| {
            lane.submit(1, || 10);
            lane.submit(1, || -> u32 { panic!("a task of a test that panics") });
            lane.submit(1, || 30);
            let mut out = Vec::new();
            while let Some(result) = lane.take() {
                out.push(result);
            }
            out
        });
        assert_eq!(seen, vec![Ok(10), Err(Failed), Ok(30)], "{workers} workers");
    }
}

#[test]
fn a_lane_that_is_left_with_tasks_waiting_ends_and_joins_its_workers() {
    // One worker, one task that holds it and many behind it: the body ends without taking any, and the lane drops the ones that never began instead of waiting for them.
    // The first task is let go only when a task behind it is dropped, and only the lane's close drops one unrun, so exactly one runs, whatever the schedule:
    // it was a sleep of 20 ms in each task, which a caller stalled for a second would have let all run.
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
    let ran = Arc::new(AtomicUsize::new(0));
    let (let_go, running) = (Gate::new(), Gate::new());
    lane(1, |lane: &Lane<'_, '_, ()>| {
        let (first, gate, started) = (Arc::clone(&ran), Arc::clone(&let_go), Arc::clone(&running));
        lane.submit(1, move || {
            first.fetch_add(1, SeqCst);
            started.open();
            gate.wait();
        });
        for _ in 1..50 {
            let (ran, opens) = (Arc::clone(&ran), OpenAll(vec![Arc::clone(&let_go)]));
            lane.submit(1, move || {
                ran.fetch_add(1, SeqCst);
                drop(opens);
            });
        }
        // The worker holds the first task when the body ends.
        running.wait();
    });
    assert_eq!(ran.load(SeqCst), 1, "the tasks that were waiting when the lane closed were dropped unrun");
}

#[test]
fn no_more_workers_are_started_than_the_tasks_in_flight_need() {
    // One task given and taken at a time: one worker, however many are allowed and in whatever order the system runs the threads. A worker that has
    // made its result and not yet gone back to wait is not counted busy: counted busy, under load the next task would start another (3 to 6 threads
    // in 22 of 200 runs at load 50).
    let names = lane(31, |lane: &Lane<'_, '_, String>| {
        let mut names = std::collections::BTreeSet::new();
        for round in 0..200 {
            lane.submit(1, || format!("{:?}", std::thread::current().id()));
            if let Some(Ok(name)) = lane.take() {
                names.insert(name);
            }
            assert_eq!(lane.started(), 1, "workers started by round {round}, each task taken before the next was given");
        }
        names
    });
    assert_eq!(names.len(), 1, "threads that ran 200 tasks that were each taken before the next was given");
}

#[test]
fn a_caller_that_keeps_at_most_k_tasks_pending_has_at_most_k_workers() {
    // The tasks in flight are never more than the ones given and not taken, and the workers are never more than the most tasks in flight at once, under any schedule.
    for most in [2usize, 3, 5] {
        lane(31, |lane: &Lane<'_, '_, usize>| {
            for i in 0..300 {
                if lane.pending() == most {
                    assert_eq!(lane.take().map(|result| result.is_ok()), Some(true));
                }
                lane.submit(1, move || i);
                assert!(lane.started() <= most, "{} workers with at most {most} tasks pending, task {i}", lane.started());
            }
            while lane.take().is_some() {}
        });
    }
}

#[test]
fn a_burst_of_tasks_that_all_wait_starts_a_worker_for_each_up_to_the_count() {
    for (count, tasks) in [(5usize, 8usize), (8, 8), (31, 4)] {
        let gate = Gate::new();
        let out = lane(count, |lane: &Lane<'_, '_, usize>| {
            let _open = OpenAll(vec![Arc::clone(&gate)]);
            for i in 0..tasks {
                let gate = Arc::clone(&gate);
                lane.submit(1, move || {
                    gate.wait();
                    i
                });
                assert_eq!(lane.started(), (i + 1).min(count), "{count} workers allowed, {} tasks in flight", i + 1);
            }
            gate.open();
            let mut out = Vec::new();
            while let Some(result) = lane.take() {
                out.push(result);
            }
            out
        });
        assert_eq!(out, (0..tasks).map(Ok).collect::<Vec<_>>(), "{count} workers allowed");
    }
}

#[test]
fn tasks_may_borrow_what_the_caller_holds() {
    let data: Vec<u32> = (1..=100).collect();
    let sums = lane(4, |lane: &Lane<'_, '_, u32>| {
        for chunk in data.chunks(10) {
            lane.submit(0, move || chunk.iter().sum());
        }
        let mut out = Vec::new();
        while let Some(Ok(sum)) = lane.take() {
            out.push(sum);
        }
        out
    });
    assert_eq!(sums.iter().sum::<u32>(), 5050);
    assert_eq!(sums.len(), 10);
}
