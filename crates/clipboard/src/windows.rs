//! The Windows clipboard, through `clipboard-win`'s safe calls.
//!
//! Every format is made when the item is written, since delayed rendering (a null `SetClipboardData` and a window that answers
//! `WM_RENDERFORMAT`) cannot be done safely, and the system keeps the data after the program ends. Text goes as `CF_UNICODETEXT` with CR LF
//! lines, a bitmap as `CF_DIBV5` and an EMF as an enhanced metafile handle, `CF_ENHMETAFILE`, and the system makes `CF_TEXT`,
//! `CF_OEMTEXT`, `CF_DIB`, `CF_BITMAP` and `CF_METAFILEPICT` from them; any other format goes under its registered name. The fork's safe `raw`
//! calls make the handle from checked bytes (deleting one the clipboard does not take) and read one within the cap (`metafile`). The clipboard
//! is emptied by the first format that can be put (`backend::put_formats`), so a copy of which nothing can be written leaves what was there.
//! A registered format's block may be longer than its data: a reader of a program's own format finds the end itself. Other standard formats
//! read (`CF_DIB`, `CF_HDROP`) are blocks of memory, read as their bytes are. The change count is the clipboard's sequence number.

mod open;

use open::Open;
use std::num::NonZeroU32;
use std::time::{Duration, Instant};

use clipboard_win::{formats, raw};

use crate::backend::{make_all, put_formats};
use crate::text::from_system;
use crate::{Backend, Capabilities, ClipboardError, Format, Item, MAX_LISTED_FORMATS, Persistence, WindowsData, Written};

/// How long between two tries to open a clipboard another program holds open.
const HELD_OPEN_PAUSE: Duration = Duration::from_millis(10);

/// A client of the Windows clipboard.
#[derive(Default)]
pub struct Windows {
    /// The clipboard's sequence number after our last write.
    written: Option<NonZeroU32>,
}

impl Backend for Windows {
    fn capabilities(&self) -> Capabilities {
        Capabilities { name: "Windows", late_render: false, persistence: Persistence::AfterExit }
    }

    fn write(&mut self, item: Item, deadline: Instant) -> Result<Written, ClipboardError> {
        // Made before the clipboard is opened, so that no program is kept waiting meanwhile.
        let (made, left_out) = make_all(item, deadline)?;
        let _open = opened(deadline)?;
        let written = put_formats(&mut Open, made, left_out);
        // Read while the clipboard is still open, so that another program's write cannot come between and be taken for ours. A write that put nothing
        // leaves what was there, and whose it was.
        if written.as_ref().is_ok_and(|written| !written.offered.is_empty()) {
            self.written = raw::seq_num();
        }
        written
    }

    fn formats(&mut self, deadline: Instant) -> Result<Vec<String>, ClipboardError> {
        let _open = opened(deadline)?;
        Ok(raw::EnumFormats::new().take(MAX_LISTED_FORMATS).map(listed_name).collect())
    }

    fn read(&mut self, format: &Format, cap: usize, deadline: Instant) -> Result<Option<Vec<u8>>, ClipboardError> {
        let id = number(format)?;
        let _open = opened(deadline)?;
        if !raw::is_format_avail(id) {
            return Ok(None);
        }
        if format.windows_data() == WindowsData::EnhancedMetafile {
            return metafile(cap).map(Some);
        }
        let size = raw::size(id).map_or(0, std::num::NonZeroUsize::get);
        // UTF-16 text is at most twice the bytes of its UTF-8, and has CR before each LF and a NUL: what is larger cannot fit.
        let most = if *format == Format::Text { cap.saturating_mul(4).saturating_add(4) } else { cap };
        if size > most {
            return Err(ClipboardError::TooLarge { limit: cap });
        }
        if size == 0 {
            return Ok(Some(Vec::new()));
        }
        let mut data = Vec::new();
        if *format == Format::Text {
            raw::get_string(&mut data).map_err(failed)?;
            data = from_system(&String::from_utf8_lossy(&data)).into_bytes();
        } else {
            raw::get_vec(id, &mut data).map_err(failed)?;
        }
        if data.len() > cap { Err(ClipboardError::TooLarge { limit: cap }) } else { Ok(Some(data)) }
    }

    fn owns(&mut self, _deadline: Instant) -> Result<bool, ClipboardError> {
        Ok(self.written.is_some() && raw::seq_num() == self.written)
    }

    fn change_count(&mut self) -> Option<u64> {
        raw::seq_num().map(|n| u64::from(n.get()))
    }
}

fn failed(why: clipboard_win::ErrorCode) -> ClipboardError {
    ClipboardError::Failed(format!("{why}"))
}

/// The clipboard opened, tried again while another program holds it open and until `deadline`: never without end. Dropping the guard closes it.
fn opened(deadline: Instant) -> Result<clipboard_win::Clipboard, ClipboardError> {
    loop {
        match clipboard_win::Clipboard::new() {
            Ok(guard) => return Ok(guard),
            Err(why) if Instant::now() >= deadline => {
                log::debug!("another program holds the clipboard open: {why}");
                return Err(ClipboardError::Timeout);
            }
            Err(_) => std::thread::sleep(HELD_OPEN_PAUSE),
        }
    }
}

/// The number of `format`: a standard format's own (`CF_UNICODETEXT`, `CF_DIBV5`), else the one registered under its name.
fn number(format: &Format) -> Result<u32, ClipboardError> {
    if let Some(standard) = format.windows_standard() {
        return Ok(standard);
    }
    match format.windows_name() {
        Some(name) => raw::register_format(name).map(NonZeroU32::get).ok_or_else(|| ClipboardError::Failed(format!("`{name}` cannot be registered"))),
        None => Err(ClipboardError::Unsupported("the format has no name on Windows".to_owned())),
    }
}

/// A name for a listed format: the registered name, or the number.
fn listed_name(id: u32) -> String {
    match id {
        formats::CF_UNICODETEXT => "CF_UNICODETEXT".to_owned(),
        formats::CF_TEXT => "CF_TEXT".to_owned(),
        formats::CF_BITMAP => "CF_BITMAP".to_owned(),
        formats::CF_DIB => "CF_DIB".to_owned(),
        formats::CF_DIBV5 => "CF_DIBV5".to_owned(),
        formats::CF_ENHMETAFILE => "CF_ENHMETAFILE".to_owned(),
        formats::CF_HDROP => "CF_HDROP".to_owned(),
        id => raw::format_name_big(id).unwrap_or_else(|| format!("format {id}")),
    }
}

/// The bytes of the enhanced metafile the open clipboard holds a handle to, at most `cap`: its size is asked first, then the bytes are copied out of the
/// handle, which stays the system's. A metafile whose size cannot be told is not read, so that nothing is read without the cap.
fn metafile(cap: usize) -> Result<Vec<u8>, ClipboardError> {
    let Some(size) = raw::size_enh_metafile() else {
        return Err(failed(clipboard_win::ErrorCode::last_system()));
    };
    if size.get() > cap {
        return Err(ClipboardError::TooLarge { limit: cap });
    }
    let mut data = Vec::new();
    raw::get_enh_metafile(&mut data).map_err(failed)?;
    // No other program can change the clipboard while it is open; what was read is held to the cap all the same.
    if data.len() > cap { Err(ClipboardError::TooLarge { limit: cap }) } else { Ok(data) }
}
