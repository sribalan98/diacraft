//! A format of a program's own: the name it has on Windows (a registered clipboard format), on macOS (a pasteboard type) and as a MIME type (X11, Wayland and the browser's custom formats).

use thiserror::Error;

use super::{FILE_LIST_MAC_NAME, FILE_LIST_MIME_NAME, PNG_MAC_NAME, PNG_MIME_NAME, PNG_WINDOWS_NAME, TEXT_MAC_NAME, TEXT_MIME_NAMES};

/// The most bytes a name of a format of a program's own may have, on every system.
pub const MAX_NAME_BYTES: usize = 127;

/// Names the protocols use for their own ends: a format of a program's own may not take one.
const PROTOCOL_NAMES: [&str; 9] = ["TARGETS", "TIMESTAMP", "MULTIPLE", "SAVE_TARGETS", "INCR", "DELETE", "CLIPBOARD", "PRIMARY", "ATOM_PAIR"];

/// A format of a program's own: the name it has on Windows (a registered clipboard format), on macOS (a pasteboard type) and as a MIME type (X11, Wayland
/// and the browser's custom formats). The names are checked when it is made.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CustomFormat {
    pub(super) windows: String,
    pub(super) mac: String,
    pub(super) mime: String,
}

/// Why a name of a format of a program's own is refused.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum NameError {
    #[error("a clipboard format name is empty")]
    Empty,
    #[error("a clipboard format name is longer than {MAX_NAME_BYTES} bytes")]
    TooLong,
    #[error("a clipboard format name holds the character {0:?}")]
    Character(char),
    #[error("a clipboard MIME name is not `type/subtype`")]
    NotMime,
    #[error("a clipboard format name belongs to the system or to a common format")]
    Reserved,
}

impl CustomFormat {
    /// A format with the names `windows` (printable ASCII; spaces inside are allowed, as in a registered format's name), `mac` (a uniform type
    /// identifier: ASCII letters, digits, `.`, `-` and `_`) and `mime` (`type/subtype`, printable ASCII with no space).
    pub fn new(windows: &str, mac: &str, mime: &str) -> Result<CustomFormat, NameError> {
        check(windows, |c| c == ' ' || c.is_ascii_graphic())?;
        check(mac, |c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))?;
        check(mime, |c| c.is_ascii_graphic())?;
        if windows.starts_with(' ') || windows.ends_with(' ') {
            return Err(NameError::Character(' '));
        }
        let essence = mime.split(';').next().unwrap_or_default();
        let mut parts = essence.split('/');
        match (parts.next(), parts.next(), parts.next()) {
            (Some(kind), Some(subtype), None) if !kind.is_empty() && !subtype.is_empty() => {}
            _ => return Err(NameError::NotMime),
        }
        // Windows registers names without regard to case.
        let windows_taken = windows.eq_ignore_ascii_case(PNG_WINDOWS_NAME);
        let mac_taken = mac == TEXT_MAC_NAME || mac == PNG_MAC_NAME || mac == FILE_LIST_MAC_NAME;
        let mime_taken = mime == PNG_MIME_NAME || mime == FILE_LIST_MIME_NAME || TEXT_MIME_NAMES.contains(&mime);
        let protocol = [windows, mac, mime].iter().any(|name| PROTOCOL_NAMES.contains(name));
        if windows_taken || mac_taken || mime_taken || protocol {
            return Err(NameError::Reserved);
        }
        Ok(CustomFormat { windows: windows.to_owned(), mac: mac.to_owned(), mime: mime.to_owned() })
    }

    /// The registered Windows format's name.
    pub fn windows(&self) -> &str {
        &self.windows
    }

    /// The macOS pasteboard type.
    pub fn mac(&self) -> &str {
        &self.mac
    }

    /// The MIME type.
    pub fn mime(&self) -> &str {
        &self.mime
    }
}

/// Checks the length and each character of a name against `allowed`.
fn check(name: &str, allowed: impl Fn(char) -> bool) -> Result<(), NameError> {
    if name.is_empty() {
        return Err(NameError::Empty);
    }
    if name.len() > MAX_NAME_BYTES {
        return Err(NameError::TooLong);
    }
    match name.chars().find(|c| !allowed(*c)) {
        Some(c) => Err(NameError::Character(c)),
        None => Ok(()),
    }
}
