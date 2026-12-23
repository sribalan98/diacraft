//! The reads against a compositor of the tests' own that can stop answering. No test connects to a compositor.
//!
//! No test looks at the time a call took: a call that should have given up is given a long while in a thread of its own, only so that a test that would hang
//! fails instead, and the tests look at the error and at how often the compositor was asked.

use std::io::Write;
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use wl_clipboard_rs::paste;

use super::*;
use crate::{Backend, ClipboardError, Format};

/// How long a call that should have given up is waited for before the test fails.
const GUARD: Duration = Duration::from_secs(20);

/// A compositor that holds a call for as long as its gate is held shut.
struct Fake {
    listing: Arc<Mutex<()>>,
    contents: Arc<Mutex<()>>,
    /// A message for each call that reached the compositor.
    listed: mpsc::Sender<()>,
    handed: mpsc::Sender<()>,
    /// The next listing breaks, once.
    breaks: AtomicBool,
}

/// The test's side of a [`Fake`]: its gates, and the calls that reached it.
struct Gates {
    listing: Arc<Mutex<()>>,
    contents: Arc<Mutex<()>>,
    listed: mpsc::Receiver<()>,
    handed: mpsc::Receiver<()>,
}

impl Gates {
    /// How many listings reached the compositor, counted as they came: at least one is waited for.
    fn listings(&self) -> usize {
        self.listed.recv_timeout(GUARD).expect("the compositor was asked");
        1 + self.listed.try_iter().count()
    }
}

impl Asking {
    pub(super) fn new(compositor: Arc<dyn Compositor>) -> Asking {
        Asking { compositor, waiting: Arc::default() }
    }
}

impl Compositor for Fake {
    fn mime_types(&self) -> Result<Vec<String>, paste::Error> {
        let _ = self.listed.send(());
        drop(shut(&self.listing));
        assert!(!self.breaks.swap(false, Ordering::SeqCst), "the compositor's library broke");
        Ok(vec!["text/plain;charset=utf-8".to_owned()])
    }

    fn contents(&self, _mime: &str) -> Result<OwnedFd, paste::Error> {
        let _ = self.handed.send(());
        drop(shut(&self.contents));
        let (reader, mut writer) = UnixStream::pair().map_err(paste::Error::PipeCreation)?;
        writer.write_all(b"abc").map_err(paste::Error::PipeCreation)?;
        Ok(OwnedFd::from(reader))
    }
}

fn shut(gate: &Mutex<()>) -> MutexGuard<'_, ()> {
    gate.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A client of a fake compositor, and the test's side of it.
fn client() -> (Wayland, Gates) {
    let (listed, listed_by) = mpsc::channel();
    let (handed, handed_by) = mpsc::channel();
    let listing = Arc::<Mutex<()>>::default();
    let contents = Arc::<Mutex<()>>::default();
    let fake = Fake { listing: Arc::clone(&listing), contents: Arc::clone(&contents), listed, handed, breaks: AtomicBool::new(false) };
    let gates = Gates { listing, contents, listed: listed_by, handed: handed_by };
    (Wayland { held: None, asking: Asking::new(Arc::new(fake)) }, gates)
}

/// `call` made of `subject` in a thread of its own, and the subject back: a test whose call never ends fails.
fn on<S: Send + 'static, T: Send + 'static>(mut subject: S, call: impl FnOnce(&mut S) -> T + Send + 'static) -> (S, T) {
    let (done, waited) = mpsc::channel();
    std::thread::spawn(move || {
        let result = call(&mut subject);
        done.send((subject, result))
    });
    waited.recv_timeout(GUARD).expect("the call waited past its deadline")
}

fn passed() -> Instant {
    Instant::now()
}

fn later() -> Instant {
    Instant::now() + Duration::from_secs(60)
}

/// The listing of `client`, asked again while it says that an earlier call has not ended.
fn listing_once_free(mut client: Wayland) -> (Wayland, Result<Vec<String>, ClipboardError>) {
    let until = Instant::now() + GUARD;
    loop {
        let (back, answer) = on(client, |c| c.formats(later()));
        if answer != Err(ClipboardError::Busy) || Instant::now() >= until {
            return (back, answer);
        }
        client = back;
        std::thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn a_listing_the_compositor_never_answers_is_a_timeout_and_then_busy() {
    let (client, gates) = client();
    let held = shut(&gates.listing);
    let (client, first) = on(client, |c| c.formats(passed()));
    assert_eq!(first, Err(ClipboardError::Timeout));
    assert_eq!(gates.listings(), 1);
    let (client, second) = on(client, |c| c.formats(passed()));
    assert_eq!(second, Err(ClipboardError::Busy), "one call waits on the compositor, not one for each key press");
    let (client, third) = on(client, |c| c.read(&Format::Text, 100, passed()));
    assert_eq!(third, Err(ClipboardError::Busy));
    assert_eq!(gates.listed.try_iter().count(), 0, "the compositor was not asked again");
    drop(held);
    let (_, answered) = listing_once_free(client);
    assert_eq!(answered, Ok(vec!["text/plain;charset=utf-8".to_owned()]));
}

#[test]
fn a_read_whose_listing_is_never_answered_is_a_timeout() {
    let (client, gates) = client();
    let held = shut(&gates.listing);
    let (_, read) = on(client, |c| c.read(&Format::Text, 100, passed()));
    assert_eq!(read, Err(ClipboardError::Timeout));
    assert_eq!(gates.listings(), 1);
    assert_eq!(gates.handed.try_iter().count(), 0, "nothing was asked for after the listing");
    drop(held);
}

#[test]
fn a_read_whose_data_is_never_handed_over_is_a_timeout() {
    let (client, gates) = client();
    let held = shut(&gates.contents);
    // The listing is answered at once and the request for the data never: the deadline leaves the listing's thread ample time to run, a busy machine's too.
    let (_, read) = on(client, |c| c.read(&Format::Text, 100, Instant::now() + Duration::from_secs(3)));
    assert_eq!(read, Err(ClipboardError::Timeout));
    gates.handed.recv_timeout(GUARD).expect("the data was asked for");
    assert_eq!(gates.handed.try_iter().count(), 0);
    drop(held);
}

#[test]
fn an_answering_compositor_is_read_as_before() {
    let (client, _gates) = client();
    let (client, read) = on(client, |c| c.read(&Format::Text, 100, later()));
    assert_eq!(read, Ok(Some(b"abc".to_vec())));
    let (_, listed) = on(client, |c| c.formats(later()));
    assert_eq!(listed, Ok(vec!["text/plain;charset=utf-8".to_owned()]));
}

#[test]
fn a_compositor_that_never_answers_does_not_hold_the_opening() {
    let (client, gates) = client();
    let held = shut(&gates.listing);
    let asking = client.asking;
    let (_, opened) = on(asking, |a| Wayland::over(a.clone(), passed()).map(drop));
    assert_eq!(opened, Err(ClipboardError::Timeout));
    assert_eq!(gates.listings(), 1);
    drop(held);
}

#[test]
fn a_call_that_breaks_does_not_leave_the_next_one_busy() {
    let (listed, _listed_by) = mpsc::channel();
    let (handed, _handed_by) = mpsc::channel();
    let fake = Fake { listing: Arc::default(), contents: Arc::default(), listed, handed, breaks: AtomicBool::new(true) };
    let client = Wayland { held: None, asking: Asking::new(Arc::new(fake)) };
    let (client, broke) = on(client, |c| c.formats(later()));
    assert_eq!(broke, Err(ClipboardError::Failed("the clipboard thread stopped".to_owned())));
    let (_, after) = on(client, |c| c.formats(later()));
    assert_eq!(after, Ok(vec!["text/plain;charset=utf-8".to_owned()]));
}
