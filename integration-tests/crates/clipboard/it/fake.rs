//! A clipboard of the tests' own, put in the place of a system's: it can hang, panic, lose ownership, and keep promises until they are asked for.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use diacraft_clipboard::{Backend, Capabilities, ClipboardError, CustomFormat, Format, Item, Persistence, RenderBudget, Waker, Written};

/// What the test sees of the fake and tells it to do.
#[derive(Default)]
pub struct Board {
    /// The item held, as a late-rendering client keeps it.
    pub item: Option<Item>,
    /// Whether another program has taken the clipboard.
    pub taken: bool,
    /// The next read waits for a message here before it answers.
    pub hold_read: Option<mpsc::Receiver<()>>,
    /// The close waits for a message here.
    pub hold_close: Option<mpsc::Receiver<()>>,
    /// The next read panics.
    pub panic_read: bool,
    /// Whether the client asks to be served.
    pub serving: bool,
    /// The caps and times each read was given.
    pub caps: Vec<usize>,
    /// How often the client was closed.
    pub closed: usize,
    /// The times the client was served.
    pub served: usize,
    /// The times the waker was called.
    pub woken: usize,
}

pub struct Fake {
    board: Shared,
    wake: mpsc::Receiver<()>,
    waker: mpsc::Sender<()>,
}

pub type Shared = Arc<Mutex<Board>>;

impl Fake {
    pub fn new(board: &Shared) -> Fake {
        let (waker, wake) = mpsc::channel();
        Fake { board: Arc::clone(board), wake, waker }
    }
}

impl Backend for Fake {
    fn capabilities(&self) -> Capabilities {
        Capabilities { name: "fake", late_render: true, persistence: Persistence::WhileRunning }
    }

    fn write(&mut self, item: Item, _deadline: Instant) -> Result<Written, ClipboardError> {
        let offered = item.formats();
        let mut board = self.board.lock().unwrap();
        board.item = Some(item);
        board.taken = false;
        Ok(Written { offered, left_out: Vec::new() })
    }

    fn formats(&mut self, _deadline: Instant) -> Result<Vec<String>, ClipboardError> {
        let board = self.board.lock().unwrap();
        Ok(board.item.as_ref().map(|i| i.formats().iter().flat_map(|f| f.mime_names().into_iter().map(str::to_owned)).collect()).unwrap_or_default())
    }

    fn read(&mut self, format: &Format, cap: usize, deadline: Instant) -> Result<Option<Vec<u8>>, ClipboardError> {
        let (hold, panics) = {
            let mut board = self.board.lock().unwrap();
            board.caps.push(cap);
            (board.hold_read.take(), std::mem::take(&mut board.panic_read))
        };
        assert!(!panics, "the client broke");
        if let Some(hold) = hold {
            let _ = hold.recv_timeout(Duration::from_secs(20));
        }
        let mut board = self.board.lock().unwrap();
        let Some(item) = board.item.as_mut() else { return Ok(None) };
        Ok(item.fetch(format, deadline)?.map(|bytes| bytes.to_vec()))
    }

    fn owns(&mut self, _deadline: Instant) -> Result<bool, ClipboardError> {
        let board = self.board.lock().unwrap();
        Ok(board.item.is_some() && !board.taken)
    }

    fn needs_serving(&self) -> bool {
        self.board.lock().unwrap().serving
    }

    fn serve(&mut self, until: Instant) -> Result<(), ClipboardError> {
        self.board.lock().unwrap().served += 1;
        if self.wake.recv_timeout(until.saturating_duration_since(Instant::now())).is_ok() {
            self.board.lock().unwrap().woken += 1;
        }
        Ok(())
    }

    fn waker(&self) -> Option<Waker> {
        let sender = Mutex::new(self.waker.clone());
        Some(Arc::new(move || {
            let _ = sender.lock().unwrap().send(());
        }))
    }

    fn close(&mut self, _deadline: Instant) -> Result<(), ClipboardError> {
        let hold = {
            let mut board = self.board.lock().unwrap();
            board.closed += 1;
            board.hold_close.take()
        };
        if let Some(hold) = hold {
            let _ = hold.recv_timeout(Duration::from_secs(20));
        }
        Ok(())
    }
}

/// The format of a program's own that the tests offer.
pub fn shapes() -> Format {
    Format::Custom(CustomFormat::new("DiaCraft Shapes", "app.diacraft.shapes", "application/x-diacraft-shapes").unwrap())
}

/// A renderer that gives `bytes` and counts its calls.
pub fn counted(calls: &Arc<AtomicUsize>, bytes: &'static [u8]) -> impl FnOnce(&RenderBudget) -> Result<Vec<u8>, String> + Send + 'static {
    let calls = Arc::clone(calls);
    move |_| {
        calls.fetch_add(1, Ordering::SeqCst);
        Ok(bytes.to_vec())
    }
}

pub fn count(calls: &Arc<AtomicUsize>) -> usize {
    calls.load(Ordering::SeqCst)
}
