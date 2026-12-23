//! What the selection protocol needs of an X server, so that the protocol is tested against a server of our own making.

use web_time::Instant;

use crate::{ClipboardError, Waker};

/// A request another client makes of the selection we own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Request {
    pub requestor: Window,
    pub selection: Atom,
    pub target: Atom,
    /// Where the answer goes; 0 in a request of an obsolete client.
    pub property: Atom,
    pub time: Time,
}

/// An event the protocol cares about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// Another client asks for data of a selection we own.
    SelectionRequest(Request),
    /// Another client took a selection we owned.
    SelectionClear { selection: Atom, time: Time },
    /// The answer to a request of ours; `property` is 0 when the owner refused.
    SelectionNotify { requestor: Window, selection: Atom, target: Atom, property: Atom, time: Time },
    /// A property of a window we watch changed.
    PropertyNotify { window: Window, property: Atom, time: Time, deleted: bool },
    /// A window we watch is gone.
    DestroyNotify { window: Window },
    /// The waker was called.
    Woken,
}

/// The value of a property.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Property {
    pub kind: Atom,
    /// 8, 16 or 32.
    pub format: u8,
    /// The bytes after the ones read.
    pub bytes_after: usize,
    /// The bytes read; 32-bit items are in this machine's byte order.
    pub value: Vec<u8>,
}

/// The requests of the X protocol the clipboard makes. A request about a window of another client that is gone fails with an error that is not
/// [`ClipboardError::Unavailable`]; a lost connection is `Unavailable`; a server that has not answered by the [`XPort::limit`] is
/// [`ClipboardError::Timeout`].
pub trait XPort: Send {
    /// By when the server has to answer the requests made from now on, until the next call of this: a wait for it ends there.
    fn limit(&mut self, deadline: Instant);
    /// Whether the connection can no longer be used: a request was cut short while it was sent, so that what follows would be read as part of it.
    fn broken(&self) -> bool {
        false
    }
    /// The atom of `name`, made if need be.
    fn atom(&mut self, name: &str) -> Result<Atom, ClipboardError>;
    /// The name of an atom.
    fn atom_name(&mut self, atom: Atom) -> Result<String, ClipboardError>;
    /// Our own window, which receives property events.
    fn window(&self) -> Window;
    /// Makes `owner` the owner of `selection` as of `time`.
    fn set_owner(&mut self, selection: Atom, owner: Window, time: Time) -> Result<(), ClipboardError>;
    /// The owner of `selection`; 0 when none.
    fn owner(&mut self, selection: Atom) -> Result<Window, ClipboardError>;
    /// Replaces a property with 8-bit data.
    fn replace_bytes(&mut self, window: Window, property: Atom, kind: Atom, data: &[u8]) -> Result<(), ClipboardError>;
    /// Replaces a property with 32-bit data.
    fn replace_words(&mut self, window: Window, property: Atom, kind: Atom, data: &[u32]) -> Result<(), ClipboardError>;
    /// Appends nothing to a property: the event it makes carries the server's time (ICCCM).
    fn touch_property(&mut self, window: Window, property: Atom, kind: Atom) -> Result<(), ClipboardError>;
    /// `words` 32-bit words of a property from word `offset`; `None` when there is no such property. Deleting is done only when nothing is left after.
    fn get_property(&mut self, window: Window, property: Atom, delete: bool, offset: u32, words: u32) -> Result<Option<Property>, ClipboardError>;
    /// Deletes a property.
    fn delete_property(&mut self, window: Window, property: Atom) -> Result<(), ClipboardError>;
    /// Asks the owner of `selection` to put `target` in `property` of our window.
    fn convert(&mut self, selection: Atom, target: Atom, property: Atom, time: Time) -> Result<(), ClipboardError>;
    /// Tells the requestor the answer is in `property` (0: refused).
    fn notify(&mut self, request: &Request, property: Atom) -> Result<(), ClipboardError>;
    /// Starts or stops receiving the property and destroy events of another client's window.
    fn watch(&mut self, window: Window, on: bool) -> Result<(), ClipboardError>;
    /// The next event, waiting until `until` at most; `None` when the time is up.
    fn next_event(&mut self, until: Instant) -> Result<Option<Event>, ClipboardError>;
    /// The most bytes to put in a property at once; larger data goes in pieces.
    fn max_chunk(&self) -> usize;
    /// Sends what is waiting to be sent.
    fn flush(&mut self) -> Result<(), ClipboardError>;
    /// What wakes a waiting [`XPort::next_event`].
    fn waker(&self) -> Option<Waker>;
}

/// An atom.
pub type Atom = u32;
/// A window's id.
pub type Window = u32;
/// The server's time, which wraps.
pub type Time = u32;
