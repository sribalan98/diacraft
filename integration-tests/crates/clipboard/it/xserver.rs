//! An X server of the tests' own, as far as the selection protocol goes: atoms, properties, selection owners, events, another owner of the clipboard with
//! scripted answers, and a clipboard manager. No test connects to a real server.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Instant;

use diacraft_clipboard::x11::port::{Atom, Event, Property, Request, Time, Window, XPort};
use diacraft_clipboard::{ClipboardError, Waker};

/// Our window.
pub const OURS: Window = 10;
/// Another program that owns the clipboard.
pub const OTHER: Window = 20;
/// A clipboard manager.
pub const MANAGER: Window = 30;
/// A window of a program that pastes.
pub const PASTER: Window = 40;

/// How the other owner answers a request for a target.
#[derive(Clone, Debug)]
pub enum Reply {
    /// The bytes at once, as the target's kind.
    Data(Vec<u8>),
    /// A list of atoms by name.
    Atoms(Vec<String>),
    /// Atoms by number, as an owner that lies about its list would.
    Words(Vec<u32>),
    /// In pieces, after announcing `announced` bytes.
    Pieces { announced: u32, pieces: Vec<Vec<u8>> },
    /// Pieces of `size` bytes for ever.
    Endless { size: usize },
    /// The announcement of pieces, and none of them.
    Stall,
    /// Nothing at all.
    Silent,
    /// A refusal.
    Refuse,
}

#[derive(Debug)]
struct Pending {
    pieces: VecDeque<Vec<u8>>,
    endless: Option<usize>,
}

#[derive(Debug)]
pub struct Server {
    atoms: Vec<String>,
    owners: HashMap<Atom, Window>,
    props: HashMap<(Window, Atom), (Atom, u8, Vec<u8>)>,
    events: VecDeque<Event>,
    watched: HashSet<Window>,
    time: Time,
    pending: HashMap<Atom, Pending>,
    /// The answers sent to requests: the request, and the property it was answered in (0: refused).
    pub notices: Vec<(Request, Atom)>,
    /// The other owner's answers, by target name.
    pub replies: HashMap<String, Reply>,
    /// Targets whose first request is met with silence, its refusal kept for the next request.
    pub silent_once: HashSet<Atom>,
    /// Refusals held back until the same target is asked for again.
    deferred: HashMap<Atom, Event>,
    /// The requests our client made of others: selection and target.
    pub converts: Vec<(Atom, Atom)>,
    /// The most bytes our client may put in one property.
    pub chunk: usize,
    /// Another program's events without end.
    pub flood: bool,
    /// Windows that no longer exist.
    pub gone: HashSet<Window>,
    /// Properties whose read loses the connection.
    pub lose_get: HashSet<Atom>,
    /// Whether writing a property of 32-bit words fails.
    pub fail_words: bool,
    /// Whether a manager answers a hand-over.
    pub manager_answers: bool,
    /// The earliest server time a manager accepts a hand-over with.
    pub manager_not_before: Time,
    /// How often an event was asked for.
    pub polls: usize,
    /// By when our client wants each request answered, in the order it said so.
    pub limits: Vec<Instant>,
    /// Requests, by name, that the server does not answer: the client is told its time ran out.
    pub hung: HashSet<&'static str>,
    /// Our client's connection can no longer be used.
    pub broken: bool,
}

/// Our client's view of the server.
pub struct Port {
    pub server: Handle,
}

/// A handle on a server for a test.
pub type Handle = Arc<Mutex<Server>>;

impl Server {
    pub fn atom(&mut self, name: &str) -> Atom {
        let at = match self.atoms.iter().position(|a| a == name) {
            Some(at) => at,
            None => {
                self.atoms.push(name.to_owned());
                self.atoms.len() - 1
            }
        };
        u32::try_from(at).unwrap() + 100
    }

    pub fn name(&self, atom: Atom) -> String {
        self.atoms.get(atom as usize - 100).cloned().unwrap_or_else(|| format!("#{atom}"))
    }

    pub fn owner_of(&mut self, selection: &str) -> Window {
        let selection = self.atom(selection);
        self.owners.get(&selection).copied().unwrap_or(0)
    }

    pub fn own(&mut self, selection: &str, window: Window) {
        let selection = self.atom(selection);
        self.owners.insert(selection, window);
    }

    pub fn push(&mut self, event: Event) {
        self.events.push_back(event);
    }

    pub fn time(&self) -> Time {
        self.time
    }

    pub fn watches(&self, window: Window) -> bool {
        self.watched.contains(&window)
    }

    /// What a window's property holds, left in place.
    pub fn peek(&mut self, window: Window, property: &str) -> Option<(String, u8, Vec<u8>)> {
        let property = self.atom(property);
        let (kind, format, value) = self.props.get(&(window, property)).cloned()?;
        Some((self.name(kind), format, value))
    }

    /// The paster reads a property of its window and deletes it, which our client is told if it watches the window.
    pub fn take(&mut self, window: Window, property: &str) -> Option<(String, Vec<u8>)> {
        let atom = self.atom(property);
        let (kind, _, value) = self.props.remove(&(window, atom))?;
        self.deleted(window, atom);
        Some((self.name(kind), value))
    }

    fn changed(&mut self, window: Window, property: Atom) {
        if window == OURS || self.watched.contains(&window) {
            self.time += 1;
            let time = self.time;
            self.push(Event::PropertyNotify { window, property, time, deleted: false });
        }
    }

    fn deleted(&mut self, window: Window, property: Atom) {
        if window == OURS {
            self.next_piece(property);
        } else if self.watched.contains(&window) {
            self.time += 1;
            let time = self.time;
            self.push(Event::PropertyNotify { window, property, time, deleted: true });
        }
    }

    /// The other owner puts the next piece of a transfer in our window once the last was read.
    fn next_piece(&mut self, property: Atom) {
        let Some(pending) = self.pending.get_mut(&property) else { return };
        let piece = match (pending.pieces.pop_front(), pending.endless) {
            (Some(piece), _) => piece,
            (None, Some(size)) => vec![b'x'; size],
            (None, None) => {
                self.pending.remove(&property);
                Vec::new()
            }
        };
        let kind = self.atom("UTF8_STRING");
        self.props.insert((OURS, property), (kind, 8, piece));
        self.changed(OURS, property);
    }

    /// The owner of a selection answers our client's request.
    fn answer(&mut self, selection: Atom, target: Atom, property: Atom, time: Time) {
        let notify = |property| Event::SelectionNotify { requestor: OURS, selection, target, property, time };
        if let Some(event) = self.deferred.remove(&target) {
            self.push(event);
        }
        if self.silent_once.remove(&target) {
            self.deferred.insert(target, notify(0));
            return;
        }
        if !self.owners.contains_key(&selection) {
            self.push(notify(0));
            return;
        }
        if self.name(selection) == "CLIPBOARD_MANAGER" {
            self.save(target, property, time, selection);
            return;
        }
        let name = self.name(target);
        match self.replies.get(&name).cloned().unwrap_or(Reply::Refuse) {
            Reply::Silent => return,
            Reply::Refuse => {
                self.push(notify(0));
                return;
            }
            Reply::Data(bytes) => {
                self.props.insert((OURS, property), (target, 8, bytes));
            }
            Reply::Atoms(names) => {
                let words: Vec<u8> = names.iter().flat_map(|n| self.atom(n).to_ne_bytes()).collect();
                let kind = self.atom("ATOM");
                self.props.insert((OURS, property), (kind, 32, words));
            }
            Reply::Words(words) => {
                let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_ne_bytes()).collect();
                let kind = self.atom("ATOM");
                self.props.insert((OURS, property), (kind, 32, bytes));
            }
            Reply::Pieces { announced, pieces } => {
                let kind = self.atom("INCR");
                self.props.insert((OURS, property), (kind, 32, announced.to_ne_bytes().to_vec()));
                self.pending.insert(property, Pending { pieces: pieces.into(), endless: None });
            }
            Reply::Stall => {
                let kind = self.atom("INCR");
                self.props.insert((OURS, property), (kind, 32, 1u32.to_ne_bytes().to_vec()));
            }
            Reply::Endless { size } => {
                let kind = self.atom("INCR");
                self.props.insert((OURS, property), (kind, 32, 1u32.to_ne_bytes().to_vec()));
                self.pending.insert(property, Pending { pieces: VecDeque::new(), endless: Some(size) });
            }
        }
        self.changed(OURS, property);
        self.push(notify(property));
    }

    /// The manager asks for every target listed, then says it is done.
    fn save(&mut self, target: Atom, property: Atom, time: Time, manager: Atom) {
        if !self.manager_answers {
            return;
        }
        if time < self.manager_not_before {
            self.push(Event::SelectionNotify { requestor: OURS, selection: manager, target, property: 0, time });
            return;
        }
        let listed = self.props.get(&(OURS, property)).map(|(_, _, v)| v.clone()).unwrap_or_default();
        let clipboard = self.atom("CLIPBOARD");
        for word in listed.as_chunks::<4>().0 {
            let wanted = u32::from_ne_bytes(*word);
            let into = self.atom(&format!("MANAGER_{}", self.name(wanted)));
            self.push(Event::SelectionRequest(Request { requestor: MANAGER, selection: clipboard, target: wanted, property: into, time: 0 }));
        }
        self.push(Event::SelectionNotify { requestor: OURS, selection: manager, target, property, time });
    }
}

impl Port {
    pub fn new(server: &Handle) -> Port {
        Port { server: Arc::clone(server) }
    }

    fn answers(&self, request: &str) -> Result<(), ClipboardError> {
        if lock(&self.server).hung.contains(request) { Err(ClipboardError::Timeout) } else { Ok(()) }
    }

    fn gone(&self, window: Window) -> Result<(), ClipboardError> {
        if lock(&self.server).gone.contains(&window) { Err(ClipboardError::Failed("BadWindow".to_owned())) } else { Ok(()) }
    }
}

impl Default for Server {
    fn default() -> Server {
        Server {
            atoms: Vec::new(),
            owners: HashMap::new(),
            props: HashMap::new(),
            events: VecDeque::new(),
            watched: HashSet::new(),
            time: 1_000,
            pending: HashMap::new(),
            notices: Vec::new(),
            replies: HashMap::new(),
            silent_once: HashSet::new(),
            deferred: HashMap::new(),
            converts: Vec::new(),
            chunk: 1024,
            flood: false,
            gone: HashSet::new(),
            lose_get: HashSet::new(),
            fail_words: false,
            manager_answers: true,
            manager_not_before: 0,
            polls: 0,
            limits: Vec::new(),
            hung: HashSet::new(),
            broken: false,
        }
    }
}

impl XPort for Port {
    fn limit(&mut self, deadline: Instant) {
        lock(&self.server).limits.push(deadline);
    }

    fn broken(&self) -> bool {
        lock(&self.server).broken
    }

    fn atom(&mut self, name: &str) -> Result<Atom, ClipboardError> {
        Ok(lock(&self.server).atom(name))
    }

    fn atom_name(&mut self, atom: Atom) -> Result<String, ClipboardError> {
        self.answers("atom_name")?;
        let server = lock(&self.server);
        if atom < 100 || atom as usize - 100 >= server.atoms.len() {
            return Err(ClipboardError::Failed("BadAtom".to_owned()));
        }
        Ok(server.name(atom))
    }

    fn window(&self) -> Window {
        OURS
    }

    fn set_owner(&mut self, selection: Atom, owner: Window, _time: Time) -> Result<(), ClipboardError> {
        lock(&self.server).owners.insert(selection, owner);
        Ok(())
    }

    fn owner(&mut self, selection: Atom) -> Result<Window, ClipboardError> {
        self.answers("owner")?;
        Ok(lock(&self.server).owners.get(&selection).copied().unwrap_or(0))
    }

    fn replace_bytes(&mut self, window: Window, property: Atom, kind: Atom, data: &[u8]) -> Result<(), ClipboardError> {
        self.gone(window)?;
        let mut server = lock(&self.server);
        assert!(data.len() <= server.chunk, "a piece of {} bytes is larger than the server takes", data.len());
        server.props.insert((window, property), (kind, 8, data.to_vec()));
        server.changed(window, property);
        Ok(())
    }

    fn replace_words(&mut self, window: Window, property: Atom, kind: Atom, data: &[u32]) -> Result<(), ClipboardError> {
        self.gone(window)?;
        let mut server = lock(&self.server);
        if server.fail_words {
            return Err(ClipboardError::Failed("BadAlloc".to_owned()));
        }
        server.props.insert((window, property), (kind, 32, data.iter().flat_map(|w| w.to_ne_bytes()).collect()));
        server.changed(window, property);
        Ok(())
    }

    fn touch_property(&mut self, window: Window, property: Atom, _kind: Atom) -> Result<(), ClipboardError> {
        self.gone(window)?;
        lock(&self.server).changed(window, property);
        Ok(())
    }

    fn get_property(&mut self, window: Window, property: Atom, delete: bool, offset: u32, words: u32) -> Result<Option<Property>, ClipboardError> {
        self.answers("get_property")?;
        self.gone(window)?;
        let mut server = lock(&self.server);
        if server.lose_get.contains(&property) {
            return Err(ClipboardError::Unavailable("the X connection was lost".to_owned()));
        }
        let Some((kind, format, value)) = server.props.get(&(window, property)).cloned() else { return Ok(None) };
        let from = (offset as usize * 4).min(value.len());
        let to = from.saturating_add(words as usize * 4).min(value.len());
        let bytes_after = value.len() - to;
        if delete && bytes_after == 0 {
            server.props.remove(&(window, property));
            server.deleted(window, property);
        }
        Ok(Some(Property { kind, format, bytes_after, value: value[from..to].to_vec() }))
    }

    fn delete_property(&mut self, window: Window, property: Atom) -> Result<(), ClipboardError> {
        self.gone(window)?;
        let mut server = lock(&self.server);
        if server.props.remove(&(window, property)).is_some() {
            server.deleted(window, property);
        }
        Ok(())
    }

    fn convert(&mut self, selection: Atom, target: Atom, property: Atom, time: Time) -> Result<(), ClipboardError> {
        let mut server = lock(&self.server);
        server.converts.push((selection, target));
        server.answer(selection, target, property, time);
        Ok(())
    }

    fn notify(&mut self, request: &Request, property: Atom) -> Result<(), ClipboardError> {
        self.gone(request.requestor)?;
        lock(&self.server).notices.push((*request, property));
        Ok(())
    }

    fn watch(&mut self, window: Window, on: bool) -> Result<(), ClipboardError> {
        self.gone(window)?;
        let mut server = lock(&self.server);
        if on {
            server.watched.insert(window);
        } else {
            server.watched.remove(&window);
        }
        Ok(())
    }

    fn next_event(&mut self, until: Instant) -> Result<Option<Event>, ClipboardError> {
        {
            let mut server = lock(&self.server);
            server.polls += 1;
            if server.flood {
                return Ok(Some(Event::PropertyNotify { window: 999, property: 1, time: 1, deleted: false }));
            }
            if let Some(event) = server.events.pop_front() {
                return Ok(Some(event));
            }
        }
        std::thread::sleep(until.saturating_duration_since(Instant::now()));
        Ok(None)
    }

    fn max_chunk(&self) -> usize {
        lock(&self.server).chunk
    }

    fn flush(&mut self) -> Result<(), ClipboardError> {
        Ok(())
    }

    fn waker(&self) -> Option<Waker> {
        None
    }
}

pub fn lock(server: &Handle) -> MutexGuard<'_, Server> {
    server.lock().unwrap()
}
