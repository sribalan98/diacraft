//! What a system's clipboard client does, so that a test can put one of its own in its place.

use std::sync::Arc;

use web_time::Instant;

#[cfg(any(windows, test))]
use crate::WindowsData;
use crate::{ClipboardError, Format, Item};

/// What a client of a system clipboard can do, for a report and for a program that decides what to offer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Capabilities {
    /// The system and protocol, for a log.
    pub name: &'static str,
    /// Whether a promised format is made when it is asked for. `false`: every format is made when the item is written.
    pub late_render: bool,
    /// What happens to the data when the program ends.
    pub persistence: Persistence,
}

/// What happens to clipboard data when the program that wrote it ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Persistence {
    /// The system keeps it.
    AfterExit,
    /// It is kept when a clipboard manager takes it over at exit; otherwise it is gone.
    IfAManagerTakesIt,
    /// It is gone with the program.
    WhileRunning,
}

/// What a write put on the clipboard.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Written {
    /// The formats offered, in the item's order.
    pub offered: Vec<Format>,
    /// The formats that could not be made or written, with why: the item is on the clipboard without them.
    pub left_out: Vec<(Format, ClipboardError)>,
}

/// A client of one system clipboard. It runs on the service's own thread, never on a window's.
///
/// Every operation takes a `deadline`: what cannot be done by then is [`ClipboardError::Timeout`]. Pasted data is another program's and is treated as hostile: a
/// read takes the most bytes it may give, and refuses more.
///
/// | System | Client | Several formats | Made on request | Kept after the program ends |
/// |---|---|---|---|---|
/// | Windows | `clipboard-win` (safe calls) | yes | no: made at the write | yes |
/// | macOS | the pasteboard through `objc2-app-kit` (safe calls) | yes | no | yes |
/// | X11 | our own selection owner over `x11rb`, with `INCR` | yes | yes | only if a clipboard manager takes it |
/// | Wayland with data-control | `wl-clipboard-rs` | yes | no | no |
/// | Wayland without it (GNOME) | none: [`ClipboardError::Unavailable`] | | | |
///
/// Late rendering on Windows needs a null `SetClipboardData` and a window that answers `WM_RENDERFORMAT`, and macOS promises need a class that
/// implements a data provider: both need `unsafe` code or a change to a dependency, which this crate does not do. GNOME's compositor has no
/// data-control protocol: several formats there need the window's own connection, which is the window toolkit's.
pub trait Backend: Send {
    /// What this client can do.
    fn capabilities(&self) -> Capabilities;

    /// Puts `item` on the clipboard, replacing what it holds.
    fn write(&mut self, item: Item, deadline: Instant) -> Result<Written, ClipboardError>;

    /// The names of the formats the clipboard holds, as the system lists them, at most [`crate::MAX_LISTED_FORMATS`].
    fn formats(&mut self, deadline: Instant) -> Result<Vec<String>, ClipboardError>;

    /// The data of `format`, at most `cap` bytes; `None` when the clipboard does not hold it.
    fn read(&mut self, format: &Format, cap: usize, deadline: Instant) -> Result<Option<Vec<u8>>, ClipboardError>;

    /// Whether what this client wrote last is still on the clipboard.
    fn owns(&mut self, deadline: Instant) -> Result<bool, ClipboardError>;

    /// A count the system moves at each change of its clipboard (Windows' sequence number, the macOS pasteboard's change count), so that a reader can tell
    /// whether what it read was replaced while it read; `None` where the system keeps none (X11, Wayland): there a reader compares the formats listed.
    fn change_count(&mut self) -> Option<u64> {
        None
    }

    /// Whether the client must keep running [`Backend::serve`] to answer requests for what it holds.
    fn needs_serving(&self) -> bool {
        false
    }

    /// Answers requests for what this client holds until `until`, or until its [`Waker`] is called.
    fn serve(&mut self, until: Instant) -> Result<(), ClipboardError> {
        // A client with nothing to serve is never asked to: waiting keeps a mistake from spinning.
        std::thread::sleep(until.saturating_duration_since(Instant::now()));
        Ok(())
    }

    /// What wakes [`Backend::serve`] early.
    fn waker(&self) -> Option<Waker> {
        None
    }

    /// Hands over what it can before the program ends.
    fn close(&mut self, deadline: Instant) -> Result<(), ClipboardError> {
        let _ = deadline;
        Ok(())
    }
}

/// A clipboard that puts one format at a time, as Windows' does.
#[cfg(any(windows, test))]
pub(crate) trait Board {
    /// Makes what `format` needs (its memory block, or its metafile handle), empties the clipboard when `empty` says so, and puts it. A format that
    /// cannot be made leaves the clipboard as it was.
    fn put(&mut self, format: &Format, bytes: &[u8], empty: bool) -> Result<(), ClipboardError>;
}

/// Wakes a client that is waiting for requests in [`Backend::serve`].
pub type Waker = Arc<dyn Fn() + Send + Sync>;

/// The formats of an item, made: for a client that cannot make them on request.
#[cfg_attr(not(any(windows, unix)), expect(dead_code, reason = "the browser has no client that makes every format at once"))]
pub(crate) type Made = (Vec<(Format, Arc<[u8]>)>, Vec<(Format, ClipboardError)>);

/// Puts the formats `made` on `board`, with `left_out` the ones that could not be made. The clipboard is emptied by the first format that can be put
/// and by no other, so a write of which nothing can be written leaves what it held. A block of no bytes cannot be put: the system would leave it out
/// and keep the old data.
#[cfg(any(windows, test))]
pub(crate) fn put_formats(
    board: &mut impl Board,
    made: Vec<(Format, Arc<[u8]>)>,
    mut left_out: Vec<(Format, ClipboardError)>,
) -> Result<Written, ClipboardError> {
    let mut offered = Vec::new();
    for (format, bytes) in made {
        let written = if bytes.is_empty() && format.windows_data() == WindowsData::Memory {
            Err(ClipboardError::Failed("data of no bytes cannot be put on the clipboard".to_owned()))
        } else {
            board.put(&format, &bytes, offered.is_empty())
        };
        match written {
            Ok(()) => offered.push(format),
            Err(why) => left_out.push((format, why)),
        }
    }
    match left_out.first() {
        Some((_, why)) if offered.is_empty() => Err(why.clone()),
        _ => Ok(Written { offered, left_out }),
    }
}

/// The formats of `made` that `named` has a name for, and the others added to `left_out`: a format with no name on this system cannot be claimed.
#[cfg_attr(not(unix), expect(dead_code, reason = "Windows names every format by its number or its registered name"))]
pub(crate) fn only_named(made: Made, named: impl Fn(&Format) -> bool) -> Result<Made, ClipboardError> {
    let (made, mut left_out) = made;
    let (kept, nameless): (Vec<_>, Vec<_>) = made.into_iter().partition(|(format, _)| named(format));
    left_out.extend(nameless.into_iter().map(|(format, _)| (format, nameless_here())));
    match left_out.first() {
        Some((_, why)) if kept.is_empty() => Err(why.clone()),
        _ => Ok((kept, left_out)),
    }
}

/// Why a format with no name on this system is left out.
pub(crate) fn nameless_here() -> ClipboardError {
    ClipboardError::Unsupported("the format has no name on this system".to_owned())
}

/// Makes every format of `item` by `deadline`. The formats that fail are listed apart; an item none of whose formats can be made is the first of the failures.
#[cfg_attr(not(any(windows, unix)), expect(dead_code, reason = "unused in the browser, as `Made` is"))]
pub(crate) fn make_all(mut item: Item, deadline: Instant) -> Result<Made, ClipboardError> {
    let mut made = Vec::new();
    let mut left_out = Vec::new();
    for format in item.formats() {
        match item.fetch(&format, deadline) {
            Ok(Some(bytes)) => made.push((format, bytes)),
            Ok(None) => {}
            Err(why) => left_out.push((format, why)),
        }
    }
    match left_out.first() {
        Some((_, why)) if made.is_empty() => Err(why.clone()),
        _ => Ok((made, left_out)),
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/clipboard/src/backend/tests.rs"]
mod tests;
