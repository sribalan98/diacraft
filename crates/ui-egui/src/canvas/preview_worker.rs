//! Making the copy of a preview off the window's thread, so that a menu the pointer passes over never makes the window wait.
//!
//! The window sends a [`Job`] (the engine's [`PreviewWork`]: a command or a theme made ready on the window's thread, which is cheap) and later takes back a [`Done`] for
//! it. The thread runs the work, which costs (the command on the copy of the drawing, within the preview's steps), and asks the window for a frame when the answer is
//! ready. Only the newest job waits its turn: a job that a newer one has replaced before it began is not run. A job that has begun is run to its end, since a command has
//! no way to be stopped half done; the window takes its answer and drops it if the pointer is on another row by then.
//!
//! Where a thread cannot be had (the web) or a test wants the order of events to be fixed, the work runs inline: on the calling thread, inside [`PreviewWorker::submit`], and
//! the answer is waiting for the next [`PreviewWorker::poll`].

mod preview_hold;

pub use preview_hold::PreviewHold;

use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};

use diacraft_engine::PreviewWork;
use diacraft_engine::doc::Document;
use diacraft_engine::guard;

/// One preview to make.
struct Job {
    serial: u64,
    work: PreviewWork,
}

/// The answer to a [`Job`].
pub(crate) struct Done {
    pub(crate) serial: u64,
    pub(crate) made: Made,
}

enum Mode {
    Thread { jobs: Sender<Job>, done: Receiver<Done> },
    Inline { done: VecDeque<Done> },
}

/// Where previews are made.
pub(crate) struct PreviewWorker {
    mode: Mode,
    serial: u64,
}

/// What the thread makes of a [`PreviewWork`]: the drawing that shows the preview, or the words that say why there is none (empty where a press would refuse too).
pub(crate) type Made = Result<Document, String>;

impl PreviewWorker {
    /// A worker thread that asks the window for a frame whenever a preview is made, and waits for `hold` to be open before it makes one. `None` when no thread can be had (the web): the
    /// caller then uses [`PreviewWorker::inline`].
    pub(crate) fn spawn(ctx: egui::Context, hold: Option<Arc<PreviewHold>>) -> Option<PreviewWorker> {
        if cfg!(target_arch = "wasm32") {
            return None;
        }
        let (jobs, job_rx) = channel::<Job>();
        let (done_tx, done) = channel::<Done>();
        std::thread::Builder::new()
            .name("diacraft-preview".into())
            .spawn(move || {
                while let Ok(mut job) = job_rx.recv() {
                    // Only the newest request matters: the ones it replaces are not worth making.
                    while let Ok(newer) = job_rx.try_recv() {
                        job = newer;
                    }
                    if let Some(hold) = &hold {
                        hold.wait_open();
                    }
                    if done_tx.send(make(job)).is_err() {
                        break;
                    }
                    ctx.request_repaint();
                }
            })
            .ok()?;
        Some(PreviewWorker { mode: Mode::Thread { jobs, done }, serial: 0 })
    }

    /// A worker that makes the preview on the calling thread, inside [`PreviewWorker::submit`].
    pub(crate) fn inline() -> PreviewWorker {
        PreviewWorker { mode: Mode::Inline { done: VecDeque::new() }, serial: 0 }
    }

    /// Asks for a preview. → the serial its answer carries.
    pub(crate) fn submit(&mut self, work: PreviewWork) -> u64 {
        self.serial = self.serial.wrapping_add(1);
        let job = Job { serial: self.serial, work };
        match &mut self.mode {
            Mode::Thread { jobs, .. } => {
                // The thread is gone only if the process is ending; there is then nobody to make it for.
                let _ = jobs.send(job);
            }
            Mode::Inline { done } => done.push_back(make(job)),
        }
        self.serial
    }

    /// The answers that have arrived since the last call, oldest first.
    pub(crate) fn poll(&mut self) -> Vec<Done> {
        match &mut self.mode {
            Mode::Thread { done, .. } => done.try_iter().collect(),
            Mode::Inline { done } => done.drain(..).collect(),
        }
    }
}

/// Makes the preview of `job`.
fn make(job: Job) -> Done {
    answer(job.serial, || job.work.run())
}

/// The answer of the job `serial`, made by `work`; a panic in it is the answer's words, and the thread makes the next one as if nothing had happened.
fn answer(serial: u64, work: impl FnOnce() -> Made) -> Done {
    let made = guard::catch_panic(work).unwrap_or_else(|why| Err(format!("the preview could not be made: {why}")));
    Done { serial, made }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/canvas/preview_worker/tests.rs"]
mod tests;
