//! Reading a page for a drag's snap off the window's thread.
//!
//! The first snap of a gesture makes what its later moves ask: the index of the page's shapes (a frame and a box round the paths of each,
//! up to `MAX_INDEXED`) and the sorted set of targets the library is given (every line of every shape). On a page of thousands of shapes
//! that costs tens of milliseconds and more, so the window asks this reader for it when a drag begins, on a thread of its own, and the
//! first frames of the drag go as the pointer made them, unsnapped, until the answer is there. One thread works through the requests in
//! order and keeps only the newest gesture's of those that wait (both kinds of query a gesture asks for are made), so two requests for
//! one page never build its targets at once. Where a thread cannot be had (the web) or a test wants the order of events fixed,
//! [`SnapReader::submit`] does the work on the calling thread, and there such a page freezes the window for that time. The work is
//! [`warm`]: one query thrown away, keyed as the drag's own queries key theirs on the shared [`SnapPage`], so that they find it made.

mod warm;

/// What a drag will ask of its page: which kind of query it makes (the engine's: `diacraft_engine::snap::Kind`).
pub use diacraft_engine::snap::Kind;
pub use warm::Warm;

use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};

use diacraft_engine::doc::Document;
use diacraft_engine::guard;
use diacraft_engine::snap::{SnapPage, SnapSettings, make_ready};

/// One request: make `page` ready, by `warm`, for the document as it is.
pub struct Job {
    pub key: PageKey,
    pub warm: Warm,
    pub doc: Arc<Document>,
    pub page: Arc<SnapPage>,
    pub settings: SnapSettings,
}

/// The answer to a [`Job`]: the page and what it is now ready for. `made` is false when the work did not finish (it panicked).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Done {
    pub key: PageKey,
    pub warm: Warm,
    pub made: bool,
}

/// What the thread is told.
struct Msg {
    job: Job,
    hook: Option<Hook>,
}

enum Mode {
    Thread { jobs: Sender<Msg>, done: Receiver<Done> },
    Inline { done: VecDeque<Done> },
}

/// Where pages are made ready.
pub struct SnapReader {
    mode: Mode,
    hook: Option<Hook>,
    /// The window's context, to ask for a frame when an answer is ready; set by [`SnapReader::attach`] before the thread is started.
    ctx: Option<egui::Context>,
    /// Whether the thread has been started: it is, the first time it has work and a context to wake.
    started: bool,
    /// What was asked for and has not been answered: the key of the page and what it is to be ready for, **each kind of query a landing asks apart** (the Text tool's drag asks for
    /// two: a request for the second must not take the first for answered, nor ask it again at every frame while it waits). A request for another gesture (another page, revision or
    /// set of moving shapes) takes the place of these, as the thread makes only the newest of the requests that wait.
    pending: Vec<(PageKey, Warm)>,
    /// Requests made, for tests that count them.
    asked: usize,
}

/// The drawing, the revision and the page a reading is of.
pub(crate) type PageKey = (u64, u64, u32);

/// What is done on the thread: a hook a test gives, to hold the work back and to count it, and the work itself.
pub type Hook = Arc<dyn Fn() + Send + Sync>;

impl SnapReader {
    /// A reader that works on a thread of its own, started when it first has something to do.
    pub fn threaded() -> SnapReader {
        // The channels are made when the thread starts; until then these are ends of a pair that nothing sends on.
        let (jobs, _) = channel::<Msg>();
        let (_, done) = channel::<Done>();
        SnapReader { mode: Mode::Thread { jobs, done }, hook: None, ctx: None, started: false, pending: Vec::new(), asked: 0 }
    }

    /// A reader that does the work on the calling thread, at once.
    pub fn inline() -> SnapReader {
        SnapReader { mode: Mode::Inline { done: VecDeque::new() }, hook: None, ctx: None, started: false, pending: Vec::new(), asked: 0 }
    }

    /// Whether the work is done on the calling thread.
    pub fn is_inline(&self) -> bool {
        matches!(self.mode, Mode::Inline { .. })
    }

    /// Tells the reader the window's context, which it wakes when an answer is ready.
    pub fn attach(&mut self, ctx: &egui::Context) {
        if self.ctx.is_none() {
            self.ctx = Some(ctx.clone());
        }
    }

    /// Whether the request for `page` made ready for `warm` has been asked for and not answered.
    pub fn is_pending(&self, key: PageKey, warm: &Warm) -> bool {
        self.pending.iter().any(|(k, w)| *k == key && w == warm)
    }

    /// How many requests have been made.
    pub fn asked(&self) -> usize {
        self.asked
    }

    /// Asks for a page to be made ready. On the thread it is queued and the answer comes through [`SnapReader::poll`]; inline it is made now.
    pub fn submit(&mut self, job: Job) {
        self.asked += 1;
        crate::work::count(|w| w.reads_asked += 1);
        self.pending.retain(|(k, w)| *k == job.key && w.moving == job.warm.moving && *w != job.warm);
        self.pending.push((job.key, job.warm.clone()));
        match &mut self.mode {
            Mode::Inline { done } => {
                crate::work::count(|w| w.reads_inline += 1);
                let answer = make(&job, None);
                done.push_back(answer);
            }
            Mode::Thread { jobs, done } => {
                if !self.started {
                    let (job_tx, job_rx) = channel::<Msg>();
                    let (done_tx, done_rx) = channel::<Done>();
                    let wake = self.ctx.clone();
                    let spawned = std::thread::Builder::new().name("diacraft-snap".into()).spawn(move || {
                        'work: while let Ok(first) = job_rx.recv() {
                            let mut batch = vec![first];
                            while let Ok(newer) = job_rx.try_recv() {
                                batch.push(newer);
                            }
                            // Only the newest gesture's requests matter: a drag that began after another (another page, revision or set of moving shapes) has no use for what the
                            // other asked. **The requests of that one gesture are all made, in order**: a landing may ask for two kinds of query (the Text tool's drag does), and
                            // a request for the second must not do away with the first.
                            let newest = batch.last().map(|m| (m.job.key, m.job.warm.moving.clone()));
                            batch.retain(|m| Some((m.job.key, m.job.warm.moving.clone())) == newest);
                            for msg in batch {
                                let answer = make(&msg.job, msg.hook.as_ref());
                                // A send that fails means the window is gone: there is nobody to tell.
                                if done_tx.send(answer).is_err() {
                                    break 'work;
                                }
                                if let Some(ctx) = &wake {
                                    ctx.request_repaint();
                                }
                            }
                        }
                    });
                    match spawned {
                        Ok(_) => {
                            (*jobs, *done) = (job_tx, done_rx);
                            self.started = true;
                        }
                        Err(_) => {
                            // No thread to be had: the work is done here, as inline does.
                            crate::work::count(|w| w.reads_inline += 1);
                            let answer = make(&job, None);
                            self.mode = Mode::Inline { done: VecDeque::from([answer]) };
                            return;
                        }
                    }
                }
                let msg = Msg { job, hook: self.hook.clone() };
                // The thread is gone only if the process is ending; there is then nobody to make a page ready for.
                if jobs.send(msg).is_err() {
                    self.pending.pop();
                }
            }
        }
    }

    /// The answers that have arrived since the last call, oldest first.
    pub fn poll(&mut self) -> Vec<Done> {
        let answers: Vec<Done> = match &mut self.mode {
            Mode::Thread { done, .. } => done.try_iter().collect(),
            Mode::Inline { done } => done.drain(..).collect(),
        };
        for done in &answers {
            self.pending.retain(|(k, w)| !(*k == done.key && *w == done.warm));
        }
        answers
    }
}

impl Default for SnapReader {
    fn default() -> SnapReader {
        if cfg!(target_arch = "wasm32") { SnapReader::inline() } else { SnapReader::threaded() }
    }
}

/// Makes `job.page` ready for the queries of `job.warm` (`diacraft_engine::snap::make_ready`: one query whose answer is thrown away).
pub fn warm(job: &Job) {
    make_ready(&job.doc, &job.page, &job.settings, &job.warm.moving, job.warm.kind);
}

/// The work of one request, under the panic net: a request that panics is an answer that says it did not finish, and the thread goes on.
fn make(job: &Job, hook: Option<&Hook>) -> Done {
    let made = guard::catch_panic(|| {
        if let Some(hook) = hook {
            hook();
        }
        warm(job);
    })
    .is_ok();
    Done { key: job.key, warm: job.warm.clone(), made }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/canvas/snap_reader/tests.rs"]
mod tests;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../unit-tests/crates/ui-egui/src/canvas/snap_reader/seams.rs"]
mod seams;
