//! The X11 selection protocol of the clipboard (ICCCM): owning it, answering what other clients ask, and asking them.
//!
//! **What another client sends is hostile.** Every wait has a deadline that is looked at between events (a flood of events cannot put it off), a request is
//! answered with at most a few transfers and pairs, data read is capped before it is held where the server tells its size and as it comes where it is sent in
//! pieces, and a window that is gone fails its own request and no other.

mod atoms;
mod timing;

pub use timing::Timing;

use atoms::Atoms;

use std::sync::Arc;
use std::time::Duration;
use web_time::Instant;

use super::port::{Atom, Event, Request, Time, Window, XPort};
use crate::backend::nameless_here;
use crate::text::{from_latin1, from_system, to_latin1};
use crate::{Backend, Capabilities, ClipboardError, Format, Item, MAX_LISTED_FORMATS, Persistence, WRITE_BUDGET, Waker, Written};

/// The most transfers in pieces under way at once.
const MAX_TRANSFERS: usize = 16;
/// The most pairs of one `MULTIPLE` request.
const MAX_PAIRS: u32 = 32;
/// The most events handled in one call of `serve`, so that a storm of requests does not keep the program's own waiting.
const EVENTS_PER_SERVE: usize = 64;
/// How long making the promised formats one request of a paster asks for may take.
const RENDER_BUDGET: Duration = Duration::from_secs(3);
/// The most bytes of a list of targets that are read.
const MAX_TARGET_BYTES: usize = MAX_LISTED_FORMATS * 4;
/// The server's "now".
const CURRENT_TIME: Time = 0;

/// What we own: the item, since when, and the target atoms of its formats, in order.
struct Held {
    item: Item,
    since: Time,
    names: Vec<(Atom, Format)>,
}

/// Data on its way to a paster in pieces.
struct Transfer {
    requestor: Window,
    property: Atom,
    kind: Atom,
    data: Arc<[u8]>,
    sent: usize,
    touched: Instant,
}

/// A client of the X11 clipboard over the requests of `P`.
pub struct X11Clipboard<P: XPort> {
    port: P,
    atoms: Atoms,
    timing: Timing,
    held: Option<Held>,
    transfers: Vec<Transfer>,
    /// Which of the answer properties the next read uses.
    turn: bool,
    /// By when the port's requests are to be answered, as it was last told.
    limit: Instant,
}

impl<P: XPort> X11Clipboard<P> {
    /// A client over `port`.
    pub fn new(port: P) -> Result<X11Clipboard<P>, ClipboardError> {
        X11Clipboard::with_timing(port, Timing::default())
    }

    /// A client that waits as `timing` says.
    pub fn with_timing(mut port: P, timing: Timing) -> Result<X11Clipboard<P>, ClipboardError> {
        let atoms = Atoms::new(&mut port)?;
        Ok(X11Clipboard { port, atoms, timing, held: None, transfers: Vec::new(), turn: false, limit: Instant::now() })
    }

    /// From now on the server has to answer by `deadline`.
    fn bound(&mut self, deadline: Instant) {
        self.limit = deadline;
        self.port.limit(deadline);
    }

    /// The server's requests, for a test.
    pub fn port(&mut self) -> &mut P {
        &mut self.port
    }

    /// The next event before `deadline`; [`ClipboardError::Timeout`] when there is none in time.
    fn wait(&mut self, deadline: Instant) -> Result<Event, ClipboardError> {
        in_time(deadline)?;
        self.port.next_event(deadline)?.ok_or(ClipboardError::Timeout)
    }

    /// What any event is to the clipboard, while it waits for something or serves.
    fn handle(&mut self, event: Event) -> Result<(), ClipboardError> {
        match event {
            Event::SelectionRequest(request) => self.answer(&request),
            Event::SelectionClear { selection, time } if selection == self.atoms.clipboard => {
                // A loss from before our latest claim is old news.
                if self.held.as_ref().is_some_and(|held| time == CURRENT_TIME || !earlier(time, held.since)) {
                    self.held = None;
                }
                Ok(())
            }
            Event::PropertyNotify { window, property, deleted: true, .. } => self.send_piece(window, property),
            Event::DestroyNotify { window } => {
                self.transfers.retain(|t| t.requestor != window);
                Ok(())
            }
            _ => Ok(()),
        }
    }

    /// Handles what is already waiting, without waiting for more.
    fn drain(&mut self) -> Result<(), ClipboardError> {
        for _ in 0..EVENTS_PER_SERVE {
            let Some(event) = self.port.next_event(Instant::now())? else { break };
            self.handle(event)?;
        }
        Ok(())
    }

    /// Handles one event met while serving.
    fn serve_event(&mut self, event: Event) -> Result<(), ClipboardError> {
        match self.handle(event) {
            // One request went unanswered. What is held stays, for the pasters of a server that answers again.
            Err(why @ ClipboardError::Timeout) => {
                log::warn!("a paster was not answered: {why}");
                Ok(())
            }
            done => done,
        }
    }

    /// Answers a paster.
    fn answer(&mut self, request: &Request) -> Result<(), ClipboardError> {
        let ours = self
            .held
            .as_ref()
            .is_some_and(|held| request.selection == self.atoms.clipboard && (request.time == CURRENT_TIME || !earlier(request.time, held.since)));
        let answered = if !ours {
            0
        } else if request.target == self.atoms.multiple {
            if request.property != 0 && self.answer_pairs(request)? { request.property } else { 0 }
        } else {
            // An obsolete client names no property: the answer goes in the target's (ICCCM).
            let into = if request.property == 0 { request.target } else { request.property };
            if self.convert_to(request.requestor, request.target, into, render_deadline())? { into } else { 0 }
        };
        done(self.port.notify(request, answered))?;
        done(self.port.flush())?;
        Ok(())
    }

    /// The pairs of a `MULTIPLE` request, each converted; the list is written back with the target of what could not be as None (0).
    fn answer_pairs(&mut self, request: &Request) -> Result<bool, ClipboardError> {
        let read = self.port.get_property(request.requestor, request.property, false, 0, MAX_PAIRS * 2);
        let Some(list) = read? else { return Ok(false) };
        if list.format != 32 || list.bytes_after > 0 {
            return Ok(false);
        }
        let mut pairs: Vec<u32> = words(&list.value).collect();
        if !pairs.len().is_multiple_of(2) {
            return Ok(false);
        }
        // The pairs share the request's budget: a pair whose format is not made when it runs out is refused, and one that was made before is still given.
        let deadline = render_deadline();
        for [target, property] in pairs.as_chunks_mut::<2>().0 {
            let converted = *property != 0 && *target != self.atoms.multiple && self.convert_to(request.requestor, *target, *property, deadline)?;
            if !converted {
                *target = 0;
            }
        }
        done(self.port.replace_words(request.requestor, request.property, self.atoms.atom_pair, &pairs))
    }

    /// Puts `target` of what we hold in `property` of `requestor`, in pieces if it is large; a format still to be made is made by `deadline`. `false`:
    /// refused.
    fn convert_to(&mut self, requestor: Window, target: Atom, property: Atom, deadline: Instant) -> Result<bool, ClipboardError> {
        let Some(held) = self.held.as_mut() else { return Ok(false) };
        let atoms = &self.atoms;
        if target == atoms.targets {
            let mut list = vec![atoms.targets, atoms.timestamp, atoms.multiple, atoms.save_targets];
            list.extend(held.names.iter().map(|(name, _)| *name));
            return done(self.port.replace_words(requestor, property, atoms.atom, &list));
        }
        if target == atoms.timestamp {
            let since = held.since;
            return done(self.port.replace_words(requestor, property, atoms.integer, &[since]));
        }
        if target == atoms.save_targets {
            return done(self.port.replace_words(requestor, property, atoms.null, &[]));
        }
        let Some((_, format)) = held.names.iter().find(|(name, _)| *name == target) else { return Ok(false) };
        let format = format.clone();
        let making = held.item.is_promised(&format).then(Instant::now);
        let fetched = held.item.fetch(&format, deadline);
        // The time a format takes to be made is not the server's: what the server has to answer by is put off by it.
        if let Some(later) = making.and_then(|started| self.limit.checked_add(started.elapsed())) {
            self.limit = later;
            self.port.limit(later);
        }
        let data = match fetched {
            Ok(Some(data)) => data,
            Ok(None) => return Ok(false),
            Err(why) => {
                log::warn!("a clipboard format could not be made for a paster: {why}");
                return Ok(false);
            }
        };
        let (kind, data) = if target == atoms.string {
            (atoms.string, std::str::from_utf8(&data).map(to_latin1).map(Arc::from).unwrap_or(data))
        } else if target == atoms.text {
            // `TEXT` leaves the encoding to the owner.
            (atoms.utf8, data)
        } else {
            (target, data)
        };
        let piece = self.port.max_chunk().max(1);
        if data.len() <= piece {
            return done(self.port.replace_bytes(requestor, property, kind, &data));
        }
        self.transfers.retain(|t| (t.requestor, t.property) != (requestor, property));
        if self.transfers.len() >= MAX_TRANSFERS {
            return Ok(false);
        }
        let size = u32::try_from(data.len()).unwrap_or(u32::MAX);
        let incr = self.atoms.incr;
        if !done(self.port.watch(requestor, true))? {
            return Ok(false);
        }
        if !done(self.port.replace_words(requestor, property, incr, &[size]))? {
            if !self.transfers.iter().any(|t| t.requestor == requestor) {
                done(self.port.watch(requestor, false))?;
            }
            return Ok(false);
        }
        self.transfers.push(Transfer { requestor, property, kind, data, sent: 0, touched: Instant::now() });
        Ok(true)
    }

    /// The paster read a piece: sends the next, and an empty one when nothing is left.
    fn send_piece(&mut self, window: Window, property: Atom) -> Result<(), ClipboardError> {
        let Some(at) = self.transfers.iter().position(|t| (t.requestor, t.property) == (window, property)) else { return Ok(()) };
        let size = self.port.max_chunk().max(1);
        let Some(transfer) = self.transfers.get_mut(at) else { return Ok(()) };
        let end = transfer.sent.saturating_add(size).min(transfer.data.len());
        let piece = transfer.data.get(transfer.sent..end).unwrap_or_default();
        let last = piece.is_empty();
        let sent = done(self.port.replace_bytes(window, property, transfer.kind, piece))?;
        done(self.port.flush())?;
        transfer.sent = end;
        transfer.touched = Instant::now();
        if last || !sent {
            self.forget(at)?;
        }
        Ok(())
    }

    /// Ends a transfer, and stops watching its window if it was the window's last.
    fn forget(&mut self, at: usize) -> Result<(), ClipboardError> {
        if at >= self.transfers.len() {
            return Ok(());
        }
        let window = self.transfers.remove(at).requestor;
        if !self.transfers.iter().any(|t| t.requestor == window) {
            done(self.port.watch(window, false))?;
        }
        Ok(())
    }

    /// Forgets the transfers whose paster has read nothing for too long.
    fn prune(&mut self) -> Result<(), ClipboardError> {
        let idle = self.timing.transfer_idle;
        while let Some(at) = self.transfers.iter().position(|t| t.touched.elapsed() >= idle) {
            self.forget(at)?;
        }
        Ok(())
    }

    /// The server's time now (ICCCM: a claim is made with a real time, never `CurrentTime`).
    fn now(&mut self, deadline: Instant) -> Result<Time, ClipboardError> {
        let window = self.port.window();
        self.port.touch_property(window, self.atoms.clock, self.atoms.integer)?;
        self.port.flush()?;
        loop {
            match self.wait(deadline)? {
                Event::PropertyNotify { window: w, property, time, .. } if w == window && property == self.atoms.clock => return Ok(time),
                event => self.handle(event)?,
            }
        }
    }

    /// Asks the owner for `target`, at most `cap` bytes: the kind of the answer and its bytes, `None` when it refuses.
    fn request(&mut self, target: Atom, cap: usize, deadline: Instant) -> Result<Option<(Atom, Vec<u8>)>, ClipboardError> {
        let window = self.port.window();
        let asked = self.now(deadline)?;
        self.turn = !self.turn;
        let [a, b] = self.atoms.answers;
        let into = if self.turn { a } else { b };
        done(self.port.delete_property(window, into))?;
        self.port.convert(self.atoms.clipboard, target, into, asked)?;
        self.port.flush()?;
        loop {
            match self.wait(deadline)? {
                Event::SelectionNotify { requestor, selection, target: answered, property, time: when }
                    if requestor == window
                        && selection == self.atoms.clipboard
                        && answered == target
                        && (property == into || property == 0)
                        && when == asked =>
                {
                    if property == 0 {
                        return Ok(None);
                    }
                    break;
                }
                event => self.handle(event)?,
            }
        }
        self.receive(into, cap, deadline)
    }

    /// Reads the answer in `property` of our window, whole or in pieces.
    fn receive(&mut self, property: Atom, cap: usize, deadline: Instant) -> Result<Option<(Atom, Vec<u8>)>, ClipboardError> {
        let window = self.port.window();
        let Some(head) = self.port.get_property(window, property, false, 0, 0)? else { return Ok(None) };
        if head.kind == self.atoms.incr {
            return self.receive_pieces(property, cap, deadline);
        }
        if head.bytes_after > cap {
            self.port.delete_property(window, property)?;
            return Err(ClipboardError::TooLarge { limit: cap });
        }
        let Some(whole) = self.port.get_property(window, property, true, 0, words_for(head.bytes_after))? else { return Ok(None) };
        if whole.bytes_after > 0 || whole.value.len() > cap {
            self.port.delete_property(window, property)?;
            return Err(ClipboardError::TooLarge { limit: cap });
        }
        Ok(Some((whole.kind, whole.value)))
    }

    /// Reads an answer sent in pieces (`INCR`): deleting the property asks for the next, an empty one ends.
    fn receive_pieces(&mut self, property: Atom, cap: usize, deadline: Instant) -> Result<Option<(Atom, Vec<u8>)>, ClipboardError> {
        let window = self.port.window();
        // The announcement, a lower bound of the size; deleting it starts the transfer.
        let announced = self.port.get_property(window, property, true, 0, 1)?;
        let bound = announced.as_ref().and_then(|a| words(&a.value).next()).map_or(0, |w| usize::try_from(w).unwrap_or(usize::MAX));
        self.port.flush()?;
        if bound > cap {
            return Err(ClipboardError::TooLarge { limit: cap });
        }
        let mut data = Vec::new();
        let mut kind = 0;
        loop {
            let next = within(deadline, self.timing.chunk_idle);
            loop {
                match self.wait(next)? {
                    Event::PropertyNotify { window: w, property: p, deleted: false, .. } if w == window && p == property => break,
                    event => self.handle(event)?,
                }
            }
            let Some(head) = self.port.get_property(window, property, false, 0, 0)? else { continue };
            if head.bytes_after == 0 {
                self.port.delete_property(window, property)?;
                self.port.flush()?;
                return Ok(Some((kind, data)));
            }
            if head.bytes_after > cap.saturating_sub(data.len()) {
                self.port.delete_property(window, property)?;
                return Err(ClipboardError::TooLarge { limit: cap });
            }
            let Some(piece) = self.port.get_property(window, property, true, 0, words_for(head.bytes_after))? else { continue };
            self.port.flush()?;
            if piece.value.len() > cap.saturating_sub(data.len()) {
                return Err(ClipboardError::TooLarge { limit: cap });
            }
            kind = piece.kind;
            data.extend_from_slice(&piece.value);
            // Events of the owner's own pace do not put the deadline off.
            in_time(deadline)?;
        }
    }

    /// The targets the owner lists; `None` when it gives no list.
    fn offered(&mut self, deadline: Instant) -> Result<Option<Vec<Atom>>, ClipboardError> {
        match self.request(self.atoms.targets, MAX_TARGET_BYTES, deadline) {
            Ok(Some((_, bytes))) => Ok(Some(words(&bytes).collect())),
            Ok(None) => Ok(None),
            // A list too long to read is no list: the names are asked for one by one.
            Err(ClipboardError::TooLarge { .. }) => Ok(None),
            Err(why) => Err(why),
        }
    }

    /// Bytes of an owner's answer as the format's: text in UTF-8 with LF lines.
    fn decode(&self, format: &Format, target: Atom, bytes: Vec<u8>, cap: usize) -> Result<Option<Vec<u8>>, ClipboardError> {
        if *format != Format::Text {
            return Ok(Some(bytes));
        }
        let text = if target == self.atoms.string { from_latin1(&bytes) } else { String::from_utf8_lossy(&bytes).into_owned() };
        let text = from_system(&text).into_bytes();
        if text.len() > cap { Err(ClipboardError::TooLarge { limit: cap }) } else { Ok(Some(text)) }
    }

    /// Whether we still own the clipboard, as far as the server says.
    fn still_owner(&mut self) -> Result<bool, ClipboardError> {
        self.drain()?;
        Ok(self.held.is_some() && self.port.owner(self.atoms.clipboard)? == self.port.window())
    }
}

impl<P: XPort> Backend for X11Clipboard<P> {
    fn capabilities(&self) -> Capabilities {
        Capabilities { name: "X11", late_render: true, persistence: Persistence::IfAManagerTakesIt }
    }

    fn write(&mut self, item: Item, deadline: Instant) -> Result<Written, ClipboardError> {
        self.bound(deadline);
        let mut names = Vec::new();
        for format in item.formats() {
            for name in format.mime_names() {
                names.push((self.port.atom(name)?, format.clone()));
            }
        }
        let since = self.now(deadline)?;
        let window = self.port.window();
        self.port.set_owner(self.atoms.clipboard, window, since)?;
        if self.port.owner(self.atoms.clipboard)? != window {
            return Err(ClipboardError::Failed("another program kept the clipboard".to_owned()));
        }
        let (offered, nameless): (Vec<Format>, Vec<Format>) = item.formats().into_iter().partition(|format| !format.mime_names().is_empty());
        self.held = Some(Held { item, since, names });
        self.port.flush()?;
        Ok(Written { offered, left_out: nameless.into_iter().map(|format| (format, nameless_here())).collect() })
    }

    fn formats(&mut self, deadline: Instant) -> Result<Vec<String>, ClipboardError> {
        self.bound(deadline);
        if self.still_owner()? {
            let held = self.held.as_ref();
            return Ok(held
                .map(|h| h.item.formats().iter().flat_map(|f| f.mime_names().into_iter().map(str::to_owned)).collect())
                .unwrap_or_default());
        }
        if self.port.owner(self.atoms.clipboard)? == 0 {
            return Ok(Vec::new());
        }
        let Some(targets) = self.offered(deadline)? else { return Ok(Vec::new()) };
        let mut names = Vec::new();
        for target in targets.into_iter().take(MAX_LISTED_FORMATS) {
            in_time(deadline)?;
            match self.port.atom_name(target) {
                Ok(name) => names.push(name),
                Err(why @ (ClipboardError::Unavailable(_) | ClipboardError::Timeout)) => return Err(why),
                // An atom the server does not know is the owner's mistake.
                Err(_) => {}
            }
        }
        Ok(names)
    }

    fn read(&mut self, format: &Format, cap: usize, deadline: Instant) -> Result<Option<Vec<u8>>, ClipboardError> {
        self.bound(deadline);
        if self.still_owner()? {
            let Some(held) = self.held.as_mut() else { return Ok(None) };
            return match held.item.fetch(format, deadline)? {
                Some(data) if data.len() > cap => Err(ClipboardError::TooLarge { limit: cap }),
                data => Ok(data.map(|d| d.to_vec())),
            };
        }
        if self.port.owner(self.atoms.clipboard)? == 0 {
            return Ok(None);
        }
        let mut wanted = Vec::new();
        for name in format.mime_names() {
            wanted.push(self.port.atom(name)?);
        }
        let listed = self.offered(deadline)?;
        // With a list, the best name on it; with none, each name in turn.
        let try_these: Vec<Atom> = match listed {
            Some(listed) => wanted.iter().copied().find(|w| listed.contains(w)).into_iter().collect(),
            None => wanted,
        };
        // Latin-1 and UTF-8 differ in size, so a `STRING` answer is capped on its own bytes and again as text.
        for target in try_these {
            if let Some((_, bytes)) = self.request(target, cap, deadline)? {
                return self.decode(format, target, bytes, cap);
            }
        }
        Ok(None)
    }

    fn owns(&mut self, deadline: Instant) -> Result<bool, ClipboardError> {
        self.bound(deadline);
        self.still_owner()
    }

    fn needs_serving(&self) -> bool {
        // A connection that can no longer be used is served once more, which fails and gets it dropped and opened again.
        self.held.is_some() || !self.transfers.is_empty() || self.port.broken()
    }

    fn serve(&mut self, until: Instant) -> Result<(), ClipboardError> {
        self.bound(serving_limit());
        self.prune()?;
        let mut until = until;
        if let Some(oldest) = self.transfers.iter().map(|t| t.touched).min() {
            until = oldest.checked_add(self.timing.transfer_idle).map_or(until, |end| end.min(until));
        }
        for n in 0..EVENTS_PER_SERVE {
            // Waits for the first event only: the rest are what is already there.
            let wait = if n == 0 { until } else { Instant::now() };
            match self.port.next_event(wait)? {
                Some(Event::Woken) | None => break,
                Some(event) => self.serve_event(event)?,
            }
        }
        self.prune()
    }

    fn waker(&self) -> Option<Waker> {
        self.port.waker()
    }

    /// Asks a clipboard manager, when there is one, to take over what we hold (the freedesktop.org `SAVE_TARGETS` request), so that it outlives the
    /// program; every promised format is made for it.
    fn close(&mut self, deadline: Instant) -> Result<(), ClipboardError> {
        self.bound(deadline);
        if !self.still_owner()? {
            return Ok(());
        }
        let manager = self.port.owner(self.atoms.manager)?;
        let window = self.port.window();
        if manager == 0 || manager == window {
            return Ok(());
        }
        let Some(held) = self.held.as_mut() else { return Ok(()) };
        let mut ready = Vec::new();
        for format in held.item.formats() {
            match held.item.fetch(&format, deadline) {
                Ok(_) => ready.push(format),
                Err(why) => log::warn!("a clipboard format could not be made to hand over: {why}"),
            }
        }
        let saved: Vec<Atom> = held.names.iter().filter(|(_, f)| ready.contains(f)).map(|(a, _)| *a).collect();
        if saved.is_empty() {
            return Ok(());
        }
        let since = self.now(deadline)?;
        self.port.replace_words(window, self.atoms.save, self.atoms.atom, &saved)?;
        self.port.convert(self.atoms.manager, self.atoms.save_targets, self.atoms.save, since)?;
        self.port.flush()?;
        loop {
            match self.wait(deadline)? {
                Event::SelectionNotify { requestor, selection, target: answered, time, .. }
                    if requestor == window && selection == self.atoms.manager && answered == self.atoms.save_targets && time == since =>
                {
                    break;
                }
                event => self.handle(event)?,
            }
        }
        // The manager's transfers in pieces are finished first.
        while !self.transfers.is_empty() {
            let event = self.wait(deadline)?;
            self.handle(event)?;
            self.prune()?;
        }
        Ok(())
    }
}

/// Whether `a` is before `b` in the server's time, which wraps.
fn earlier(a: Time, b: Time) -> bool {
    a.wrapping_sub(b) > u32::MAX / 2
}

/// The 32-bit items of a property's bytes.
fn words(bytes: &[u8]) -> impl Iterator<Item = u32> + '_ {
    bytes.as_chunks::<4>().0.iter().map(|word| u32::from_ne_bytes(*word))
}

/// The 32-bit words that hold `bytes` bytes.
fn words_for(bytes: usize) -> u32 {
    u32::try_from(bytes.div_ceil(4)).unwrap_or(u32::MAX)
}

/// A request about another client's window: `false` when that failed for its window alone. A lost connection is an error.
fn done(result: Result<(), ClipboardError>) -> Result<bool, ClipboardError> {
    match result {
        Ok(()) => Ok(true),
        Err(why @ ClipboardError::Unavailable(_)) => Err(why),
        Err(why) => {
            log::debug!("a request to the X server for a paster failed: {why}");
            Ok(false)
        }
    }
}

/// `deadline`, or the end of `step` from now if that comes first.
fn within(deadline: Instant, step: Duration) -> Instant {
    Instant::now().checked_add(step).map_or(deadline, |end| end.min(deadline))
}

/// By when what one request of a paster asks for is made: one budget for the request, however many pairs it holds.
fn render_deadline() -> Instant {
    within(Instant::now() + RENDER_BUDGET, RENDER_BUDGET)
}

/// By when the server has to answer what one serving asks of it, which has no deadline of a caller's: the longest budget a request has. Making a paster's
/// formats is not counted against it.
fn serving_limit() -> Instant {
    Instant::now() + WRITE_BUDGET
}

/// The time is up: a wait that goes on while events keep coming looks at this between them.
fn in_time(deadline: Instant) -> Result<(), ClipboardError> {
    if Instant::now() >= deadline { Err(ClipboardError::Timeout) } else { Ok(()) }
}
