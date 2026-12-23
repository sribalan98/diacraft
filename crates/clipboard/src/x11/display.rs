//! The X server's side of [`super::port::XPort`], over x11rb's pure-Rust connection.

mod bounded;

use bounded::Bounded;
use std::io::{ErrorKind, Read, Write};
use std::os::unix::net::UnixStream;
use std::sync::Arc;
use std::time::Instant;

use rustix::event::{PollFd, PollFlags, Timespec, poll};
use x11rb::connection::{Connection, RequestConnection};
use x11rb::errors::{ConnectError, ConnectionError, ReplyError};
use x11rb::protocol::Event as ServerEvent;
use x11rb::protocol::xproto::{
    AtomEnum, ChangeWindowAttributesAux, ConnectionExt as _, CreateWindowAux, EventMask, PropMode, Property as PropertyState, SELECTION_NOTIFY_EVENT,
    SelectionNotifyEvent, WindowClass,
};
use x11rb::reexports::x11rb_protocol::parse_display::parse_display;
use x11rb::reexports::x11rb_protocol::xauth::get_auth;
use x11rb::rust_connection::{DefaultStream, RustConnection};
use x11rb::wrapper::ConnectionExt as _;

use super::X11Clipboard;
use super::port::{Atom, Event, Property, Request, Time, Window, XPort};
use crate::service::OPEN_BUDGET;
use crate::{ClipboardError, Waker};

/// The most bytes put in a property at once, whatever the server takes: a piece larger than this holds the other requests up.
const MAX_PIECE: usize = 256 * 1024;
/// The bytes of a `ChangeProperty` request besides its data, rounded up.
const REQUEST_HEAD: usize = 64;

/// A connection to the X server, with a window of our own. Every wait for the server ends by the limit the clipboard sets ([`XPort::limit`]).
pub struct Display {
    connection: RustConnection<Bounded>,
    window: Window,
    piece: usize,
    wake: UnixStream,
    waker: Arc<UnixStream>,
}

/// What an X server asks a client to show of itself: the name of a way and its data.
type Auth = (Vec<u8>, Vec<u8>);

impl Display {
    fn connect() -> Result<Display, ClipboardError> {
        let deadline = Instant::now() + OPEN_BUDGET;
        let (socket, screen, auth) = reach(None)?;
        Display::greet(socket, screen, auth, deadline)
    }

    /// The setup of a connection over `socket`, and our window, all by `deadline`.
    fn greet(socket: DefaultStream, screen: usize, (name, data): Auth, deadline: Instant) -> Result<Display, ClipboardError> {
        let socket = Bounded::new(socket, deadline);
        let connection = RustConnection::connect_to_stream_with_auth_info(socket, screen, name, data).map_err(|why| match why {
            ConnectError::IoError(why) if why.kind() == ErrorKind::TimedOut => ClipboardError::Timeout,
            why => no_server(why),
        })?;
        let root = connection.setup().roots.get(screen).map(|s| s.root).ok_or_else(|| ClipboardError::Unavailable("no X screen".to_owned()))?;
        let window = connection.generate_id().map_err(|why| ClipboardError::Failed(format!("no window id: {why}")))?;
        let events = CreateWindowAux::new().event_mask(EventMask::PROPERTY_CHANGE);
        // A window that is never shown: it owns the selection and receives the property events.
        connection
            .create_window(
                x11rb::COPY_DEPTH_FROM_PARENT,
                window,
                root,
                0,
                0,
                1,
                1,
                0,
                WindowClass::COPY_FROM_PARENT,
                x11rb::COPY_FROM_PARENT,
                &events,
            )
            .map_err(lost)?
            .check()
            .map_err(refused)?;
        let piece = connection.maximum_request_bytes().saturating_sub(REQUEST_HEAD).clamp(1, MAX_PIECE);
        let (wake, waker) = UnixStream::pair().map_err(no_socket)?;
        wake.set_nonblocking(true).map_err(no_socket)?;
        waker.set_nonblocking(true).map_err(no_socket)?;
        Ok(Display { connection, window, piece, wake, waker: Arc::new(waker) })
    }

    /// Empties the wake-up socket.
    fn quiet(&mut self) {
        let mut buffer = [0; 64];
        // Whatever is left wakes the next wait once more, which only finds nothing to do.
        let _ = self.wake.read(&mut buffer);
    }
}

impl XPort for Display {
    fn limit(&mut self, deadline: Instant) {
        self.connection.stream().set_limit(deadline);
    }

    fn broken(&self) -> bool {
        self.connection.stream().is_broken()
    }

    fn atom(&mut self, name: &str) -> Result<Atom, ClipboardError> {
        Ok(self.connection.intern_atom(false, name.as_bytes()).map_err(lost)?.reply().map_err(refused)?.atom)
    }

    fn atom_name(&mut self, atom: Atom) -> Result<String, ClipboardError> {
        let reply = self.connection.get_atom_name(atom).map_err(lost)?.reply().map_err(refused)?;
        Ok(String::from_utf8_lossy(&reply.name).into_owned())
    }

    fn window(&self) -> Window {
        self.window
    }

    fn set_owner(&mut self, selection: Atom, owner: Window, time: Time) -> Result<(), ClipboardError> {
        self.connection.set_selection_owner(owner, selection, time).map_err(lost)?.check().map_err(refused)
    }

    fn owner(&mut self, selection: Atom) -> Result<Window, ClipboardError> {
        Ok(self.connection.get_selection_owner(selection).map_err(lost)?.reply().map_err(refused)?.owner)
    }

    fn replace_bytes(&mut self, window: Window, property: Atom, kind: Atom, data: &[u8]) -> Result<(), ClipboardError> {
        self.connection.change_property8(PropMode::REPLACE, window, property, kind, data).map_err(lost)?.check().map_err(refused)
    }

    fn replace_words(&mut self, window: Window, property: Atom, kind: Atom, data: &[u32]) -> Result<(), ClipboardError> {
        self.connection.change_property32(PropMode::REPLACE, window, property, kind, data).map_err(lost)?.check().map_err(refused)
    }

    fn touch_property(&mut self, window: Window, property: Atom, kind: Atom) -> Result<(), ClipboardError> {
        self.connection.change_property32(PropMode::APPEND, window, property, kind, &[]).map_err(lost)?.check().map_err(refused)
    }

    fn get_property(&mut self, window: Window, property: Atom, delete: bool, offset: u32, words: u32) -> Result<Option<Property>, ClipboardError> {
        let reply = self.connection.get_property(delete, window, property, AtomEnum::ANY, offset, words).map_err(lost)?.reply().map_err(refused)?;
        if reply.type_ == x11rb::NONE {
            return Ok(None);
        }
        let bytes_after = usize::try_from(reply.bytes_after).unwrap_or(usize::MAX);
        Ok(Some(Property { kind: reply.type_, format: reply.format, bytes_after, value: reply.value }))
    }

    fn delete_property(&mut self, window: Window, property: Atom) -> Result<(), ClipboardError> {
        self.connection.delete_property(window, property).map_err(lost)?.check().map_err(refused)
    }

    fn convert(&mut self, selection: Atom, target: Atom, property: Atom, time: Time) -> Result<(), ClipboardError> {
        self.connection.convert_selection(self.window, selection, target, property, time).map_err(lost)?.check().map_err(refused)
    }

    fn notify(&mut self, request: &Request, property: Atom) -> Result<(), ClipboardError> {
        let event = SelectionNotifyEvent {
            response_type: SELECTION_NOTIFY_EVENT,
            sequence: 0,
            time: request.time,
            requestor: request.requestor,
            selection: request.selection,
            target: request.target,
            property,
        };
        self.connection.send_event(false, request.requestor, EventMask::NO_EVENT, event).map_err(lost)?.check().map_err(refused)
    }

    fn watch(&mut self, window: Window, on: bool) -> Result<(), ClipboardError> {
        // Only our own wish for events of that window changes: another client's masks are its own.
        if window == self.window {
            return Ok(());
        }
        let mask = if on { EventMask::PROPERTY_CHANGE | EventMask::STRUCTURE_NOTIFY } else { EventMask::NO_EVENT };
        let aux = ChangeWindowAttributesAux::new().event_mask(mask);
        self.connection.change_window_attributes(window, &aux).map_err(lost)?.check().map_err(refused)
    }

    fn next_event(&mut self, until: Instant) -> Result<Option<Event>, ClipboardError> {
        loop {
            if let Some(event) = self.connection.poll_for_event().map_err(lost)? {
                match translate(event) {
                    Some(event) => return Ok(Some(event)),
                    None if Instant::now() >= until => return Ok(None),
                    None => continue,
                }
            }
            self.flush()?;
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Ok(None);
            }
            let timeout = Timespec::try_from(left).map_err(|_| ClipboardError::Failed("the wait is too long".to_owned()))?;
            let woken = {
                let mut waits = [PollFd::new(self.connection.stream(), PollFlags::IN), PollFd::new(&self.wake, PollFlags::IN)];
                match poll(&mut waits, Some(&timeout)) {
                    Ok(_) => waits.get(1).is_some_and(|w| w.revents().contains(PollFlags::IN)),
                    Err(rustix::io::Errno::INTR) => false,
                    Err(why) => return Err(ClipboardError::Unavailable(format!("waiting for the X server: {why}"))),
                }
            };
            if woken {
                self.quiet();
                return Ok(Some(Event::Woken));
            }
        }
    }

    fn max_chunk(&self) -> usize {
        self.piece
    }

    fn flush(&mut self) -> Result<(), ClipboardError> {
        self.connection.flush().map_err(lost)
    }

    fn waker(&self) -> Option<Waker> {
        let end = Arc::clone(&self.waker);
        Some(Arc::new(move || {
            // A socket already full holds a wake-up that has not been read.
            let _ = (&*end).write(&[1]);
        }))
    }
}

/// A client of the clipboard of the display named by `DISPLAY`.
pub fn open() -> Result<X11Clipboard<Display>, ClipboardError> {
    X11Clipboard::new(Display::connect()?)
}

fn lost(why: ConnectionError) -> ClipboardError {
    match why {
        // The limit passed (`Bounded`): x11rb has no time limit of its own.
        ConnectionError::IoError(why) if why.kind() == ErrorKind::TimedOut => ClipboardError::Timeout,
        why => ClipboardError::Unavailable(format!("the X server: {why}")),
    }
}

/// A lost connection is unavailable; an error of the protocol is a failed request.
fn refused(why: ReplyError) -> ClipboardError {
    match why {
        ReplyError::ConnectionError(why) => lost(why),
        why @ ReplyError::X11Error(_) => ClipboardError::Failed(format!("the X server refused: {why}")),
    }
}

fn no_socket(why: std::io::Error) -> ClipboardError {
    ClipboardError::Failed(format!("no wake-up socket: {why}"))
}

fn no_server(why: impl std::fmt::Display) -> ClipboardError {
    ClipboardError::Unavailable(format!("no X server: {why}"))
}

/// The socket of the display named `name` (`DISPLAY` when none), its screen and what to show it: as x11rb's own `connect` finds them.
fn reach(name: Option<&str>) -> Result<(DefaultStream, usize, Auth), ClipboardError> {
    let parsed = parse_display(name).map_err(no_server)?;
    let mut failed = None;
    for address in parsed.connect_instruction() {
        match DefaultStream::connect(&address) {
            Ok((socket, (family, peer))) => {
                // No cookie found is a connection tried without one.
                let auth = get_auth(family, &peer, parsed.display).unwrap_or(None).unwrap_or_default();
                return Ok((socket, parsed.screen.into(), auth));
            }
            Err(why) => failed = Some(why),
        }
    }
    Err(failed.map_or_else(|| no_server("no address of the display"), no_server))
}

/// The event as the protocol knows it, if it is one of those.
fn translate(event: ServerEvent) -> Option<Event> {
    Some(match event {
        ServerEvent::SelectionRequest(e) => {
            Event::SelectionRequest(Request { requestor: e.requestor, selection: e.selection, target: e.target, property: e.property, time: e.time })
        }
        ServerEvent::SelectionClear(e) => Event::SelectionClear { selection: e.selection, time: e.time },
        ServerEvent::SelectionNotify(e) => {
            Event::SelectionNotify { requestor: e.requestor, selection: e.selection, target: e.target, property: e.property, time: e.time }
        }
        ServerEvent::PropertyNotify(e) => {
            Event::PropertyNotify { window: e.window, property: e.atom, time: e.time, deleted: e.state == PropertyState::DELETE }
        }
        ServerEvent::DestroyNotify(e) => Event::DestroyNotify { window: e.window },
        // The errors of requests about other clients' windows that are gone come here when not checked: each request here is checked.
        _ => return None,
    })
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/clipboard/src/x11/display/tests.rs"]
mod tests;
