//! The X server's side against a server of the tests' own, over a socket pair, that stops answering: every request of the port, the setup of a connection
//! and the clipboard's operations end by their limit. No test connects to a real server.
//!
//! No test looks at the time a call took: a call that should have given up is given a long while in a thread of its own, only so that a test that would hang
//! fails instead, and the tests look at the error and at what the server saw.

use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use x11rb::protocol::xproto::{Screen, Setup};
use x11rb::rust_connection::DefaultStream;
use x11rb::x11_utils::Serialize as _;

use super::*;
use crate::{Backend, ClipboardError, Format, Item};

/// The opcodes of the requests the server answers or watches.
const CREATE_WINDOW: u8 = 1;
const INTERN_ATOM: u8 = 16;
const CHANGE_PROPERTY: u8 = 18;
const SET_SELECTION_OWNER: u8 = 22;
const GET_SELECTION_OWNER: u8 = 23;
const GET_INPUT_FOCUS: u8 = 43;
const QUERY_EXTENSION: u8 = 98;
/// The mode of a `ChangeProperty` that appends.
const APPEND: u8 = 2;
/// The event of a changed property.
const PROPERTY_NOTIFY: u8 = 28;

/// How long a call that should have given up is waited for before the test fails.
const GUARD: Duration = Duration::from_secs(20);

/// Every request the port makes that the server has to answer.
const REQUESTS: [(&str, Call); 12] = [
    ("atom", |d| d.atom("CLIPBOARD").map(drop)),
    ("atom_name", |d| d.atom_name(1).map(drop)),
    ("set_owner", |d| d.set_owner(1, d.window(), 5)),
    ("owner", |d| d.owner(1).map(drop)),
    ("replace_bytes", |d| d.replace_bytes(d.window(), 1, 2, b"a")),
    ("replace_words", |d| d.replace_words(d.window(), 1, 2, &[3])),
    ("touch_property", |d| d.touch_property(d.window(), 1, 2)),
    ("get_property", |d| d.get_property(d.window(), 1, false, 0, 4).map(drop)),
    ("delete_property", |d| d.delete_property(d.window(), 1)),
    ("convert", |d| d.convert(1, 2, 3, 4)),
    ("notify", |d| d.notify(&Request { requestor: 77, selection: 1, target: 2, property: 3, time: 4 }, 3)),
    ("watch", |d| d.watch(77, true)),
];

/// What the server does from now on.
#[derive(Default)]
struct Mood {
    /// Reads the requests and answers none.
    silent: AtomicBool,
    /// Reads no more.
    deaf: AtomicBool,
    /// Sends events without end after the next request for the owner of a selection, which it does not answer.
    flood: AtomicBool,
    /// Answers the next request for the owner of a selection only with the one after it, each with its own owner.
    late: AtomicBool,
    /// The owner told, as the last `SetSelectionOwner` made it.
    owner: Mutex<u32>,
}

/// An X server as far as the tests' client goes. Requests and answers are in this machine's byte order, as x11rb sends them.
struct Server {
    socket: UnixStream,
    mood: Arc<Mood>,
    sequence: u16,
    atoms: u32,
    window: u32,
    /// The sequence of a request for an owner that is held back.
    held: Option<u16>,
}

type Call = fn(&mut Display) -> Result<(), ClipboardError>;

impl Server {
    fn read(&mut self, n: usize) -> Option<Vec<u8>> {
        let mut bytes = vec![0; n];
        self.socket.read_exact(&mut bytes).ok()?;
        Some(bytes)
    }

    /// A packet of 32 bytes: a reply (`kind` 1) or an event, with `sequence` and `words` from byte 4 on (replies) as 32-bit words from byte 8.
    fn reply(&mut self, sequence: u16, word: u32) {
        let mut packet = [0_u8; 32];
        packet[0] = 1;
        packet[2..4].copy_from_slice(&sequence.to_ne_bytes());
        packet[8..12].copy_from_slice(&word.to_ne_bytes());
        let _ = self.socket.write_all(&packet);
    }

    fn property_notify(&mut self, window: u32, property: u32) -> bool {
        let mut packet = [0_u8; 32];
        packet[0] = PROPERTY_NOTIFY;
        packet[2..4].copy_from_slice(&self.sequence.to_ne_bytes());
        packet[4..8].copy_from_slice(&window.to_ne_bytes());
        packet[8..12].copy_from_slice(&property.to_ne_bytes());
        packet[12..16].copy_from_slice(&5_000_u32.to_ne_bytes());
        self.socket.write_all(&packet).is_ok()
    }

    /// The setup a client reads first.
    fn greet(&mut self) -> Option<()> {
        self.read(12)?;
        let mut setup = Setup {
            status: 1,
            protocol_major_version: 11,
            resource_id_base: 0x0040_0000,
            resource_id_mask: 0x001f_ffff,
            maximum_request_length: u16::MAX,
            roots: vec![Screen { root: 1, ..Screen::default() }],
            ..Setup::default()
        };
        setup.length = u16::try_from((setup.serialize().len() - 8) / 4).unwrap();
        self.socket.write_all(&setup.serialize()).ok()
    }

    /// One request: its opcode, its data byte and what follows its head.
    fn request(&mut self) -> Option<(u8, u8, Vec<u8>)> {
        let head = self.read(4)?;
        let mut words = usize::from(u16::from_ne_bytes([head[2], head[3]]));
        let mut taken = 4;
        if words == 0 {
            words = usize::try_from(u32::from_ne_bytes(self.read(4)?.try_into().unwrap())).unwrap();
            taken = 8;
        }
        let body = self.read(words * 4 - taken)?;
        self.sequence = self.sequence.wrapping_add(1);
        Some((head[0], head[1], body))
    }

    fn word(body: &[u8], at: usize) -> u32 {
        body.get(at..at + 4).map_or(0, |w| u32::from_ne_bytes(w.try_into().unwrap()))
    }

    fn serve(mut self) {
        if self.greet().is_none() {
            return;
        }
        loop {
            if self.mood.deaf.load(Ordering::SeqCst) {
                // The socket stays open and is not read: the test's client is dropped when it ends.
                std::thread::sleep(GUARD);
                return;
            }
            let Some((opcode, data, body)) = self.request() else { return };
            if self.mood.silent.load(Ordering::SeqCst) {
                continue;
            }
            let sequence = self.sequence;
            match opcode {
                CREATE_WINDOW => self.window = Self::word(&body, 0),
                GET_INPUT_FOCUS => self.reply(sequence, 0),
                QUERY_EXTENSION => self.reply(sequence, 0),
                INTERN_ATOM => {
                    self.atoms += 1;
                    let atom = 100 + self.atoms;
                    self.reply(sequence, atom);
                }
                CHANGE_PROPERTY if data == APPEND && Self::word(&body, 0) == self.window => {
                    self.property_notify(self.window, Self::word(&body, 4));
                }
                SET_SELECTION_OWNER => *self.mood.owner.lock().unwrap_or_else(PoisonError::into_inner) = Self::word(&body, 0),
                GET_SELECTION_OWNER => self.owner(sequence),
                _ => {}
            }
        }
    }

    fn owner(&mut self, sequence: u16) {
        if self.mood.flood.load(Ordering::SeqCst) {
            // Events for ever, a few at a time, until the client is gone.
            loop {
                for _ in 0..64 {
                    if !self.property_notify(self.window, 1) {
                        return;
                    }
                }
                std::thread::sleep(Duration::from_millis(1));
            }
        }
        if self.mood.late.load(Ordering::SeqCst) {
            match self.held.take() {
                None => {
                    self.held = Some(sequence);
                    return;
                }
                Some(first) => {
                    self.mood.late.store(false, Ordering::SeqCst);
                    self.reply(first, 111);
                    self.reply(sequence, 222);
                    return;
                }
            }
        }
        let owner = *self.mood.owner.lock().unwrap_or_else(PoisonError::into_inner);
        self.reply(sequence, owner);
    }
}

/// A client's end of a socket whose other end is `mood`'s server.
fn wire(mood: &Arc<Mood>) -> DefaultStream {
    let (client, server) = UnixStream::pair().unwrap();
    let server = Server { socket: server, mood: Arc::clone(mood), sequence: 0, atoms: 0, window: 0, held: None };
    std::thread::spawn(move || server.serve());
    DefaultStream::from_unix_stream(client).unwrap().0
}

/// A time far enough that only the server's silence matters.
fn later() -> Instant {
    Instant::now() + Duration::from_secs(60)
}

/// A limit that has passed: whatever has not been answered is not waited for.
fn now() -> Instant {
    Instant::now()
}

/// A limit still to come, short.
fn soon() -> Instant {
    Instant::now() + Duration::from_millis(100)
}

/// What `call` gives, in a thread of its own: a test whose call never ends fails.
fn guarded<T: Send + 'static>(call: impl FnOnce() -> T + Send + 'static) -> T {
    let (done, waited) = mpsc::channel();
    std::thread::spawn(move || done.send(call()));
    waited.recv_timeout(GUARD).expect("the call waited past its limit")
}

/// `call` made of `subject` within the guard, and the subject back.
fn on<S: Send + 'static, T: Send + 'static>(mut subject: S, call: impl FnOnce(&mut S) -> T + Send + 'static) -> (S, T) {
    guarded(move || {
        let result = call(&mut subject);
        (subject, result)
    })
}

/// A client of a server in `mood`, its connection set up.
fn display(mood: &Arc<Mood>) -> Display {
    let socket = wire(mood);
    guarded(move || Display::greet(socket, 0, Auth::default(), later())).unwrap()
}

fn mood() -> Arc<Mood> {
    Arc::default()
}

#[test]
fn every_request_of_a_server_that_stops_answering_is_a_timeout() {
    for (name, call) in REQUESTS {
        let mood = mood();
        let mut display = display(&mood);
        mood.silent.store(true, Ordering::SeqCst);
        display.limit(now());
        let (_, result) = on(display, call);
        assert_eq!(result, Err(ClipboardError::Timeout), "{name}");
    }
}

#[test]
fn a_wait_for_a_reply_ends_at_a_limit_still_to_come() {
    let mood = mood();
    let mut display = display(&mood);
    mood.silent.store(true, Ordering::SeqCst);
    display.limit(soon());
    let (_, result) = on(display, |d| d.owner(1));
    assert_eq!(result, Err(ClipboardError::Timeout));
}

#[test]
fn a_flood_of_events_does_not_put_the_limit_off() {
    let mood = mood();
    let mut display = display(&mood);
    mood.flood.store(true, Ordering::SeqCst);
    display.limit(soon());
    let (_, result) = on(display, |d| d.owner(1));
    assert_eq!(result, Err(ClipboardError::Timeout));
}

#[test]
fn a_late_answer_is_not_taken_for_the_next_request() {
    let mood = mood();
    let mut display = display(&mood);
    mood.late.store(true, Ordering::SeqCst);
    display.limit(now());
    let (mut display, first) = on(display, |d| d.owner(1));
    assert_eq!(first, Err(ClipboardError::Timeout));
    display.limit(later());
    let (_, second) = on(display, |d| d.owner(1));
    assert_eq!(second, Ok(222), "the first request's answer (111) is not the second's");
}

#[test]
fn a_server_that_answers_is_read_as_before() {
    let mut display = display(&mood());
    display.limit(later());
    let (_, results) = on(display, |d| {
        let ours = d.window();
        (d.owner(1), d.set_owner(1, ours, 5), d.owner(1), d.atom("CLIPBOARD").is_ok(), d.replace_bytes(ours, 1, 2, b"a"), d.broken(), ours)
    });
    let (before, set, after, atom, replaced, broken, ours) = results;
    assert_eq!((before, set, after), (Ok(0), Ok(()), Ok(ours)));
    assert!(atom);
    assert_eq!(replaced, Ok(()));
    assert!(!broken);
}

#[test]
fn a_write_the_server_does_not_read_ends_and_gives_the_connection_up() {
    let mood = mood();
    let mut display = display(&mood);
    // The server reads this one request and then no more.
    mood.silent.store(true, Ordering::SeqCst);
    mood.deaf.store(true, Ordering::SeqCst);
    display.limit(now());
    let (mut display, _) = on(display, |d| d.owner(1));
    display.limit(soon());
    let (mut display, results) = on(display, |d| {
        let data = vec![0_u8; 200_000];
        let mut results = Vec::new();
        // The socket's buffer holds some; a request it has no room for is cut short in the middle.
        while results.len() < 32 && !d.broken() {
            results.push(d.replace_bytes(d.window(), 1, 2, &data));
        }
        results
    });
    assert!(display.broken(), "{results:?}");
    assert!(results.iter().all(|r| *r == Err(ClipboardError::Timeout)), "{results:?}");
    display.limit(later());
    let (_, after) = on(display, |d| d.owner(1));
    assert!(matches!(after, Err(ClipboardError::Unavailable(_))), "{after:?}");
}

#[test]
fn a_server_that_does_not_answer_the_setup_is_a_timeout() {
    let (client, server) = UnixStream::pair().unwrap();
    let socket = DefaultStream::from_unix_stream(client).unwrap().0;
    let result = guarded(move || Display::greet(socket, 0, Auth::default(), now()).map(drop));
    assert_eq!(result, Err(ClipboardError::Timeout));
    drop(server);
}

#[test]
fn a_server_that_greets_and_then_says_nothing_is_a_timeout() {
    let mood = mood();
    mood.silent.store(true, Ordering::SeqCst);
    let socket = wire(&mood);
    let result = guarded(move || Display::greet(socket, 0, Auth::default(), soon()).map(drop));
    assert_eq!(result, Err(ClipboardError::Timeout));
}

#[test]
fn each_operation_of_the_clipboard_says_a_server_that_stops_answering_did_not_answer() {
    let mood = mood();
    let display = display(&mood);
    let client = guarded(move || X11Clipboard::new(display)).unwrap();
    let (client, written) = on(client, |c| c.write(Item::text("a").unwrap(), later()).map(|w| w.offered));
    assert_eq!(written, Ok(vec![Format::Text]), "the answering server takes the item");
    mood.silent.store(true, Ordering::SeqCst);
    let (client, owns) = on(client, |c| c.owns(now()));
    assert_eq!(owns, Err(ClipboardError::Timeout), "owns");
    let (client, formats) = on(client, |c| c.formats(soon()));
    assert_eq!(formats, Err(ClipboardError::Timeout), "formats");
    let (client, read) = on(client, |c| c.read(&Format::Text, 100, now()));
    assert_eq!(read, Err(ClipboardError::Timeout), "read");
    let (client, write) = on(client, |c| c.write(Item::text("b").unwrap(), now()).map(drop));
    assert_eq!(write, Err(ClipboardError::Timeout), "write");
    let (_, close) = on(client, |c| c.close(now()));
    assert_eq!(close, Err(ClipboardError::Timeout), "close");
}

#[test]
fn a_server_that_says_nothing_to_a_new_client_is_a_timeout() {
    let mood = mood();
    let mut display = display(&mood);
    mood.silent.store(true, Ordering::SeqCst);
    display.limit(now());
    let result = guarded(move || X11Clipboard::new(display).map(drop));
    assert_eq!(result, Err(ClipboardError::Timeout));
}
