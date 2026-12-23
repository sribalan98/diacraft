//! The clipboard while it is open.

use clipboard_win::options::NoClear;
use clipboard_win::raw;

use crate::backend::Board;
use crate::text::to_windows;
use crate::{ClipboardError, Format, WindowsData};

use super::{failed, number};

/// The clipboard while it is open. Each of `clipboard-win`'s setters makes its memory block or its metafile handle first and empties the clipboard
/// only then, when it is the setter that empties.
pub(super) struct Open;

impl Board for Open {
    fn put(&mut self, format: &Format, bytes: &[u8], empty: bool) -> Result<(), ClipboardError> {
        match format.windows_data() {
            WindowsData::Text => {
                let text = to_windows(std::str::from_utf8(bytes).map_err(|_| ClipboardError::NotText)?);
                if empty { raw::set_string(&text) } else { raw::set_string_with(&text, NoClear) }.map_err(failed)
            }
            // A handle the system makes from the bytes, and owns once it holds it: a refusal leaves the EMF out.
            WindowsData::EnhancedMetafile => {
                // Checked before either call, so that bytes that are no EMF never empty the clipboard.
                let metafile = raw::EnhMetafileInput::new(bytes).map_err(failed)?;
                if empty { raw::set_enh_metafile(metafile) } else { raw::set_enh_metafile_with(metafile, NoClear) }.map_err(failed)
            }
            WindowsData::Memory => {
                let id = number(format)?;
                if empty { raw::set(id, bytes) } else { raw::set_without_clear(id, bytes) }.map_err(failed)
            }
        }
    }
}
