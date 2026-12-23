//! A network share or a device path, told by the text of a path before the file system is asked anything.

/// What a path that leaves this machine's disks leads to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Prefix<'a> {
    /// A share (`\\server\share`, `//server/share`, `\\?\UNC\server\share`), by its server and share names as written.
    Share { server: &'a str, share: &'a str },
    /// A path of the device space (`\\.\pipe\...`, `\\.\...`, and `\\?\...` that names no drive).
    Device,
}

impl Prefix<'_> {
    /// Whether two prefixes are the same share: server and share names compared without regard to ASCII case, as Windows reads them.
    pub(super) fn same_share(self, other: Prefix<'_>) -> bool {
        matches!(
            (self, other),
            (Prefix::Share { server: a, share: b }, Prefix::Share { server: c, share: d })
                if a.eq_ignore_ascii_case(c) && b.eq_ignore_ascii_case(d)
        )
    }
}

/// Whether `byte` is a separator in either slash form.
fn is_separator(byte: u8) -> bool {
    matches!(byte, b'\\' | b'/')
}

/// `text` without its first separator.
fn strip_separator(text: &str) -> Option<&str> {
    match text.as_bytes().first() {
        Some(byte) if is_separator(*byte) => text.get(1..),
        _ => None,
    }
}

/// `text` without `UNC` and a separator at its start, in any ASCII case of `UNC` as Windows reads it.
fn strip_unc(text: &str) -> Option<&str> {
    let prefix = text.as_bytes().get(..4)?;
    if prefix[..3].eq_ignore_ascii_case(b"UNC") && is_separator(prefix[3]) { text.get(4..) } else { None }
}

/// The byte index of `text`'s first separator, or its length when it has none.
fn first_separator(text: &str) -> usize {
    text.bytes().position(is_separator).unwrap_or(text.len())
}

/// The server and share names at the start of `text` (`server\share...`), when both are there.
fn share_names(text: &str) -> Option<(&str, &str)> {
    let server_end = first_separator(text);
    let server = text.get(..server_end)?;
    if server.is_empty() {
        return None;
    }
    let after_server = strip_separator(text.get(server_end..)?)?;
    let share_end = first_separator(after_server);
    let share = after_server.get(..share_end)?;
    (!share.is_empty()).then_some((server, share))
}

/// What a verbatim (`\\?\`) or NT (`\??\`) prefix leads to: a share by `UNC`, a drive (a local path, `None`), or the device space.
fn after_verbatim_prefix(rest: &str) -> Option<Prefix<'_>> {
    if let Some(after_unc) = strip_unc(rest) {
        return Some(share_names(after_unc).map_or(Prefix::Device, |(server, share)| Prefix::Share { server, share }));
    }
    let drive = matches!(rest.as_bytes(), [drive, b':', ..] if drive.is_ascii_alphabetic());
    if drive { None } else { Some(Prefix::Device) }
}

/// A network share or a device-space path, told by the text as Windows reads it (both separators, and `UNC` in any case), or `None` for every other path.
pub(super) fn network_or_device(path: &str) -> Option<Prefix<'_>> {
    if let Some(rest) = strip_separator(path).and_then(|r| r.strip_prefix("??")).and_then(strip_separator) {
        return after_verbatim_prefix(rest);
    }
    let bytes = path.as_bytes();
    if bytes.len() < 2 || !is_separator(bytes[0]) || !is_separator(bytes[1]) {
        return None;
    }
    let rest = path.get(2..)?;
    if let Some(after_question) = rest.strip_prefix('?').and_then(strip_separator) {
        return after_verbatim_prefix(after_question);
    }
    if rest.strip_prefix('.').and_then(strip_separator).is_some() {
        return Some(Prefix::Device);
    }
    Some(share_names(rest).map_or(Prefix::Device, |(server, share)| Prefix::Share { server, share }))
}
