use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use diacraft_engine::{PreviewAsk, Session};
use serde_json::json;

use super::*;

/// A drawing of two rectangles, and the preview work of aligning them left.
fn align_work(how: &str) -> PreviewWork {
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let a = session.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0})).unwrap();
    let b = session.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 6.0, "y": 5.0})).unwrap();
    let params = json!({"ids": [a["id"], b["id"]], "how": how, "page": 1});
    session.prepare_preview(1, PreviewAsk::Command { id: "shape.align", params: &params }).unwrap()
}

/// Polls until `serial` is answered, with a bound on the polls (no clock: a hang guard only).
fn answer_of(worker: &mut PreviewWorker, serial: u64) -> Done {
    for _ in 0..30_000 {
        if let Some(at) = worker.poll().into_iter().find(|done| done.serial == serial) {
            return at;
        }
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    panic!("the preview of serial {serial} was not made");
}

#[test]
fn an_inline_worker_makes_the_preview_inside_submit_and_the_answer_waits_for_the_poll() {
    let mut worker = PreviewWorker::inline();
    assert!(matches!(worker.mode, Mode::Inline { .. }));
    let serial = worker.submit(align_work("left"));
    let answers = worker.poll();
    assert_eq!(answers.len(), 1);
    assert_eq!(answers[0].serial, serial);
    assert!(answers[0].made.is_ok());
    assert!(worker.poll().is_empty(), "an answer is taken once");
}

#[test]
fn a_worker_thread_makes_the_preview_and_asks_the_window_for_a_frame() {
    let ctx = egui::Context::default();
    let woke = Arc::new(AtomicBool::new(false));
    let called = Arc::clone(&woke);
    ctx.set_request_repaint_callback(move |_| called.store(true, Ordering::SeqCst));
    let mut worker = PreviewWorker::spawn(ctx, None).expect("a thread");
    assert!(matches!(worker.mode, Mode::Thread { .. }));
    let serial = worker.submit(align_work("left"));
    let done = answer_of(&mut worker, serial);
    assert!(done.made.is_ok());
    // The answer is sent before the frame is asked for, so the call can come a moment later: polled with a bound, as in `answer_of`.
    for _ in 0..30_000 {
        if woke.load(Ordering::SeqCst) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    panic!("the window was not asked for a frame when the preview was made");
}

#[test]
fn a_panic_in_making_a_preview_is_the_answers_words_and_the_next_preview_is_made() {
    let done = answer(7, || panic!("no copy today"));
    assert_eq!(done.serial, 7);
    let words = done.made.unwrap_err();
    assert!(words.contains("the preview could not be made") && words.contains("no copy today"), "{words}");
    let mut worker = PreviewWorker::inline();
    let serial = worker.submit(align_work("top"));
    assert!(worker.poll().iter().any(|done| done.serial == serial && done.made.is_ok()));
}

#[test]
fn serials_rise_with_each_submit_so_that_an_answer_is_told_from_an_older_one() {
    let mut worker = PreviewWorker::inline();
    let first = worker.submit(align_work("left"));
    let second = worker.submit(align_work("right"));
    assert!(second > first);
    let serials: Vec<u64> = worker.poll().iter().map(|done| done.serial).collect();
    assert_eq!(serials, [first, second]);
}

#[test]
fn a_closed_gate_holds_the_job_until_it_opens() {
    let hold = PreviewHold::closed();
    let mut worker = PreviewWorker::spawn(egui::Context::default(), Some(Arc::clone(&hold))).expect("a thread");
    let serial = worker.submit(align_work("left"));
    for _ in 0..50 {
        std::thread::sleep(std::time::Duration::from_millis(2));
        assert!(worker.poll().is_empty(), "the job was made behind a closed gate");
    }
    hold.open();
    assert!(answer_of(&mut worker, serial).made.is_ok());
}
