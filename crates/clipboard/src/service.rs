//! The one thread a program's clipboard runs on, and the bounded waits for it.
//!
//! The thread opens the system's client when it is first asked for, tries again at most once a second while there is none, serves the requests for what the
//! program holds, and is asked one thing at a time. A caller waits a bounded time: when the answer does not come, further calls are refused at once until it
//! does, so that a clipboard that hangs costs one wait and not one for each key press. A client that panics is dropped and opened again. The reconnection with a
//! delay and the one-request-at-a-time worker follow VectorCraft's `apps/vectorcraft/src/clipboard.rs` (`Reopen`, `Loads`; MIT OR Apache-2.0,
//! `docs/provenance.md`).

mod link;
mod pending;
mod shared;
mod told;

pub use pending::Pending;

use link::Link;
use shared::Shared;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, TryRecvError};
use std::time::Duration;
use told::Told;

use web_time::Instant;

use crate::{Backend, Capabilities, ClipboardError, Format, Item, MAX_OFFER_BYTES, Written};

/// How long a write may take on the service's thread, making its formats included.
pub const WRITE_BUDGET: Duration = Duration::from_secs(5);

/// How long a client may take to open: what the longest request may. The opener is not told by when, so a client bounds its own opening with this.
#[cfg_attr(
    not(all(unix, not(any(target_os = "macos", target_os = "ios", target_os = "android", target_os = "emscripten")))),
    expect(dead_code, reason = "read only by the Wayland and X11 clients")
)]
pub(crate) const OPEN_BUDGET: Duration = WRITE_BUDGET;

/// How long dropping a [`Service`] waits for its thread to hand over what it holds.
pub const CLOSE_WAIT: Duration = Duration::from_millis(1_000);

/// The most requests that may wait for the thread at once.
pub const MAX_PENDING: usize = 8;

struct Job {
    number: u64,
    run: Run,
}

/// The clipboard of a program.
pub struct Service {
    /// `None` once the service is closing: the thread then ends.
    jobs: Option<mpsc::Sender<Job>>,
    shared: Arc<Shared>,
    /// The number of the last request made.
    asked: u64,
    /// The number of a request that was not answered in time; 0 for none.
    stuck: u64,
    /// Heard from when the thread has ended.
    ended: mpsc::Receiver<()>,
    /// The wait at the service's end: the channel's `recv_timeout` in every program. The tests set one of their own (`test_support`).
    pub(crate) end_wait: EndWait,
}

/// Opens a client of the system clipboard.
pub type Opener = Box<dyn FnMut() -> Result<Box<dyn Backend>, ClipboardError> + Send>;

/// Reads the time: `Instant::now` in every program. The tests set one of their own (`test_support`).
pub(crate) type Clock = Box<dyn Fn() -> Instant + Send>;

/// One request: run it with the client, or with why there is none. It sends its own answer.
type Run = Box<dyn FnOnce(Result<&mut dyn Backend, ClipboardError>) + Send>;

/// How the service waits at its end for its thread: it is given the channel the thread writes when it ends, and how long to wait.
type EndWait = Box<dyn FnMut(&mpsc::Receiver<()>, Duration) -> Result<(), RecvTimeoutError> + Send>;

impl Service {
    /// A service whose client is made by `open`, on the service's thread, when first asked for.
    pub fn new(open: Opener) -> Result<Service, ClipboardError> {
        Service::spawn(open, Box::new(Instant::now))
    }

    /// A service whose client is made by `open`, on the service's thread, and whose time is read by `clock`.
    pub(crate) fn spawn(open: Opener, clock: Clock) -> Result<Service, ClipboardError> {
        let (jobs, asked) = mpsc::channel();
        let (finished, ended) = mpsc::channel();
        let shared = Arc::new(Shared::default());
        let seen = Arc::clone(&shared);
        std::thread::Builder::new()
            .name("diacraft-clipboard".to_owned())
            .spawn(move || {
                work(asked, &seen, Link::new(open, clock));
                // Nobody listens when the program gave up waiting.
                let _ = finished.send(());
            })
            .map_err(|e| ClipboardError::Failed(format!("no clipboard thread: {e}")))?;
        Ok(Service { jobs: Some(jobs), shared, asked: 0, stuck: 0, ended, end_wait: Box::new(mpsc::Receiver::recv_timeout) })
    }

    /// The client of this machine's clipboard.
    pub fn system() -> Result<Service, ClipboardError> {
        Service::new(Box::new(crate::system::open))
    }

    /// Runs `op` on the thread, within `budget` for the client, and waits at most `wait` for the answer.
    fn call<T: Send + 'static>(
        &mut self,
        wait: Duration,
        budget: Duration,
        op: impl FnOnce(&mut dyn Backend, Instant) -> Result<T, ClipboardError> + Send + 'static,
    ) -> Result<T, ClipboardError> {
        if self.stuck > self.shared.done.load(Ordering::SeqCst) {
            return Err(ClipboardError::Busy);
        }
        let Some(jobs) = &self.jobs else { return Err(ClipboardError::Closed) };
        let (answer, answered) = mpsc::sync_channel(1);
        let deadline = Instant::now().checked_add(budget).ok_or(ClipboardError::Timeout)?;
        let run: Run = Box::new(move |client| {
            let result = client.and_then(|client| op(client, deadline));
            // Nobody listens when the caller gave up.
            let _ = answer.send(result);
        });
        self.asked = self.asked.saturating_add(1);
        jobs.send(Job { number: self.asked, run }).map_err(|_| ClipboardError::Closed)?;
        self.shared.wake();
        match answered.recv_timeout(wait) {
            Ok(result) => result,
            Err(RecvTimeoutError::Timeout) => {
                self.stuck = self.asked;
                Err(ClipboardError::Timeout)
            }
            Err(RecvTimeoutError::Disconnected) => Err(ClipboardError::Failed("the clipboard client broke while answering".to_owned())),
        }
    }

    /// Starts `op` on the service's thread and returns at once: it runs in its turn, after every request made before it, within `budget` from when it begins.
    /// `done` is called once the answer can be had ([`Pending::poll`]), and also when there will be none. At most [`MAX_PENDING`] requests wait at once; more
    /// are refused as [`ClipboardError::Busy`], and nothing of a refused request ever reaches the client.
    pub fn start<T: Send + 'static>(
        &mut self,
        budget: Duration,
        done: Box<dyn FnOnce() + Send>,
        op: impl FnOnce(&mut dyn Backend, Instant) -> Result<T, ClipboardError> + Send + 'static,
    ) -> Result<Pending<T>, ClipboardError> {
        let Some(jobs) = &self.jobs else { return Err(ClipboardError::Closed) };
        if self.asked.saturating_sub(self.shared.done.load(Ordering::SeqCst)) >= u64::try_from(MAX_PENDING).unwrap_or(u64::MAX) {
            return Err(ClipboardError::Busy);
        }
        let (answer, answered) = mpsc::sync_channel(1);
        let cancelled = Arc::new(AtomicBool::new(false));
        let given_up = Arc::clone(&cancelled);
        let told = Told(Some(done));
        let run: Run = Box::new(move |client| {
            // `told` is let go after the answer is sent, or when the request is dropped without one.
            let _told = told;
            let result = if given_up.load(Ordering::SeqCst) {
                Err(ClipboardError::Failed("the request was given up before it began".to_owned()))
            } else {
                let deadline = Instant::now().checked_add(budget).ok_or(ClipboardError::Timeout);
                client.and_then(|client| op(client, deadline?))
            };
            // Nobody listens when the caller gave up.
            let _ = answer.send(result);
        });
        self.asked = self.asked.saturating_add(1);
        jobs.send(Job { number: self.asked, run }).map_err(|_| ClipboardError::Closed)?;
        self.shared.wake();
        Ok(Pending { answered, cancelled, deadline: Instant::now().checked_add(budget), taken: false })
    }

    /// Puts `item` on the clipboard and waits at most `wait` to hear what it did. A write that is not answered in time is still made, within [`WRITE_BUDGET`].
    pub fn put(&mut self, item: Item, wait: Duration) -> Result<Written, ClipboardError> {
        if item.is_empty() {
            return Err(ClipboardError::Unsupported("an item with no format".to_owned()));
        }
        self.call(wait, WRITE_BUDGET, move |client, deadline| client.write(item, deadline))
    }

    /// The names of the formats the clipboard holds.
    pub fn formats(&mut self, wait: Duration) -> Result<Vec<String>, ClipboardError> {
        self.call(wait, wait, |client, deadline| {
            let mut names = client.formats(deadline)?;
            names.truncate(crate::MAX_LISTED_FORMATS);
            Ok(names)
        })
    }

    /// The data of `format`, at most `cap` bytes (and never more than a format may be); `None` when the clipboard does not hold it.
    pub fn read(&mut self, format: Format, cap: usize, wait: Duration) -> Result<Option<Vec<u8>>, ClipboardError> {
        let cap = cap.min(MAX_OFFER_BYTES);
        self.call(wait, wait, move |client, deadline| match client.read(&format, cap, deadline)? {
            Some(data) if data.len() > cap => Err(ClipboardError::TooLarge { limit: cap }),
            data => Ok(data),
        })
    }

    /// Whether what this program wrote last is still on the clipboard.
    pub fn owns(&mut self, wait: Duration) -> Result<bool, ClipboardError> {
        self.call(wait, wait, |client, deadline| client.owns(deadline))
    }

    /// What the system's client can do.
    pub fn capabilities(&mut self, wait: Duration) -> Result<Capabilities, ClipboardError> {
        self.call(wait, wait, |client, _| Ok(client.capabilities()))
    }

    /// Ends the service, waiting at most `wait` for the client to hand over what it holds. `false` when it was still busy.
    pub fn close(mut self, wait: Duration) -> bool {
        self.end(wait)
    }

    /// Lets the thread end and waits at most `wait` for it. `false` when it had not ended.
    fn end(&mut self, wait: Duration) -> bool {
        if self.jobs.take().is_none() {
            return true;
        }
        self.shared.wake();
        !matches!((self.end_wait)(&self.ended, wait), Err(RecvTimeoutError::Timeout))
    }
}

impl Drop for Service {
    fn drop(&mut self) {
        // A client that is still busy keeps its thread, which ends with the program.
        let _ = self.end(CLOSE_WAIT);
    }
}

/// The thread: requests in turn, and the serving of what the program holds between them, until the service goes.
fn work(jobs: mpsc::Receiver<Job>, shared: &Shared, mut link: Link) {
    loop {
        let job = if link.serving() {
            match jobs.try_recv() {
                Ok(job) => job,
                Err(TryRecvError::Empty) => {
                    link.serve(shared);
                    continue;
                }
                Err(TryRecvError::Disconnected) => break,
            }
        } else {
            match jobs.recv() {
                Ok(job) => job,
                Err(_) => break,
            }
        };
        link.run(job, shared);
    }
    link.close(shared);
}
