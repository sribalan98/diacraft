//! The accept loop's own tests: what a panic in taking one connection does to the loop. The transport as a client sees it is
//! tested over TCP in `integration-tests/apps/diacraft/it/control_transport.rs`.

use std::io::Read;
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use log::{LevelFilter, Log, Metadata, Record};

use super::{MAX_LINE, accept_each, read_bounded_line};

/// How long a test waits for the loop to take a connection. It only ends a test whose loop is gone.
const WAIT: Duration = Duration::from_secs(10);

/// The records this test binary logged, kept so a test can see what the server said about a panic.
static RECORDS: Mutex<Vec<String>> = Mutex::new(Vec::new());

struct Capture;

/// A peer that has sent nothing since: a read of it runs out of time.
struct Silent;

impl Log for Capture {
    fn enabled(&self, _: &Metadata<'_>) -> bool {
        true
    }

    fn log(&self, record: &Record<'_>) {
        RECORDS.lock().unwrap().push(format!("{} {}", record.level(), record.args()));
    }

    fn flush(&self) {}
}

impl Read for Silent {
    fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
        Err(std::io::ErrorKind::TimedOut.into())
    }
}

fn capture_logs() {
    static ONCE: OnceLock<()> = OnceLock::new();
    ONCE.get_or_init(|| {
        // Another logger installed first would leave this test with nothing to read, and it would say so.
        let _ = log::set_logger(&Capture);
        log::set_max_level(LevelFilter::Info);
    });
}

fn records_with(marker: &str) -> Vec<String> {
    RECORDS.lock().unwrap().iter().filter(|r| r.contains(marker)).cloned().collect()
}

/// The loop ran the work for a connection that panics, and went on to take the next one: before the guard, the panic ended the
/// accept thread, and with it the control channel, without a word.
#[test]
fn a_panic_in_taking_one_connection_does_not_end_the_accept_loop() {
    capture_logs();
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let addr = listener.local_addr().unwrap();
    let (taken, taken_rx) = channel();
    let marker = "accept boom \u{1b}[2J \n marker-7d1";
    std::thread::spawn(move || {
        let mut n = 0_u32;
        accept_each(&listener, |stream: TcpStream| {
            n += 1;
            if n == 1 {
                panic!("{marker}");
            }
            taken.send((n, stream)).ok();
        });
    });
    let _first = TcpStream::connect(addr).unwrap();
    let _second = TcpStream::connect(addr).unwrap();
    match taken_rx.recv_timeout(WAIT) {
        Ok((n, _)) => assert_eq!(n, 2, "the second connection is the one that was taken after the panic"),
        Err(RecvTimeoutError::Timeout) => panic!("the accept loop took no connection after one that panicked: the loop is gone"),
        Err(RecvTimeoutError::Disconnected) => panic!("the accept loop ended after a panic"),
    }
    // The reason is in the log, escaped: the text of a panic can hold what a client sent.
    let ours = records_with("marker-7d1").into_iter().filter(|r| r.contains("accepting a connection")).collect::<Vec<_>>();
    assert_eq!(ours.len(), 1, "{ours:?}");
    assert!(ours[0].starts_with("ERROR ") && ours[0].contains("accept boom \\u{1b}[2J \\n marker-7d1"), "{ours:?}");
    assert!(!ours[0].chars().any(char::is_control), "{ours:?}");
}

/// A loop whose work does not panic still takes every connection, in order.
#[test]
fn every_connection_is_taken_when_nothing_panics() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let addr = listener.local_addr().unwrap();
    let (taken, taken_rx) = channel();
    std::thread::spawn(move || {
        let mut n = 0_u32;
        accept_each(&listener, |stream: TcpStream| {
            n += 1;
            taken.send((n, stream)).ok();
        });
    });
    let _clients: Vec<TcpStream> = (0..3).map(|_| TcpStream::connect(addr).unwrap()).collect();
    let order: Vec<u32> = (0..3).map(|_| taken_rx.recv_timeout(WAIT).unwrap().0).collect();
    assert_eq!(order, [1, 2, 3]);
}

/// The limit is the length of a line without its line ending (`docs/control-protocol.md`, "Limits": 4,194,304 bytes "without the newline"), and `\r\n` ends a line as `\n`
/// does: a line as long as the limit is taken whichever ends it, and the line after it is read whole.
#[test]
fn a_line_as_long_as_the_limit_is_taken_whether_lf_or_crlf_ends_it() {
    for ending in ["\n", "\r\n"] {
        let text = format!("{}{ending}{{\"next\":1}}\n", "a".repeat(MAX_LINE));
        let mut reader = std::io::BufReader::new(text.as_bytes());
        let mut line = Vec::new();
        assert_eq!(read_bounded_line(&mut reader, &mut line, MAX_LINE), Ok(true), "ended by {ending:?}");
        assert_eq!(line.len(), MAX_LINE, "ended by {ending:?}");
        assert_eq!(read_bounded_line(&mut reader, &mut line, MAX_LINE), Ok(true), "ended by {ending:?}");
        assert_eq!(line, b"{\"next\":1}", "ended by {ending:?}: the next line");
    }
}

/// A line is over the limit once the limit and two bytes have come with no newline: the refusal waits for no byte more, which a client that stopped there would never send.
/// One byte fewer is a line not yet ended, and waits until its time runs out.
#[test]
fn a_line_over_the_limit_is_refused_without_waiting_for_another_byte() {
    for (sent, refusal) in
        [(10, "request line longer than 8 bytes; closing the connection"), (9, "request line not completed in time; closing the connection")]
    {
        let text = vec![b'a'; sent];
        let mut reader = std::io::BufReader::new(text.as_slice().chain(Silent));
        assert_eq!(read_bounded_line(&mut reader, &mut Vec::new(), 8), Err(refusal.to_owned()), "{sent} bytes");
    }
}
