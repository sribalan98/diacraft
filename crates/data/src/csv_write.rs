//! Write delimited text: the one CSV writer of the workspace, beside the reader (`delimited.rs`), which shape reports and Compare's Save Results use.
//!
//! The file's form: UTF-8 after a byte order mark, every record ended by CR LF
//! and as wide as the header (RFC 4180, section 2), a field in double quotes only where it needs them, and a single quote before a field a
//! spreadsheet would run as a formula ([`Written::guarded`] counts them).
//!
//! A field keeps at most [`MAX_FIELD_CHARS`] characters, the guard's quote counted, and a longer one ends in [`ELLIPSIS`] ([`Written::cut`]). The
//! byte cap is the caller's: a record that would pass it is refused with [`Error::Limit`] and changes nothing, so a caller can stop there and keep
//! the records before it.

mod separator;
mod writer;

pub use separator::Separator;
pub use writer::{BYTE_ORDER_MARK, ELLIPSIS, MAX_FIELD_CHARS, Writer};

use crate::Error;

/// What a writer made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Written {
    /// The file: the byte order mark and every record, each ended by CR LF.
    pub bytes: Vec<u8>,
    /// The records written, the header included.
    pub records: usize,
    /// How many fields got a quote before them because a spreadsheet would run them.
    pub guarded: usize,
    /// How many fields were cut at [`MAX_FIELD_CHARS`].
    pub cut: usize,
}

/// Writes `header` and then `rows` as one file with the byte cap `cap`: the whole file, or [`Error::Limit`] and no bytes when it would be longer (a
/// record of another width than the header is [`Error::Invalid`]).
pub fn write_table<H: AsRef<str>, F: AsRef<str>>(header: &[H], rows: &[Vec<F>], separator: Separator, cap: usize) -> Result<Written, Error> {
    let mut writer = Writer::new(separator, cap)?;
    writer.record(header)?;
    for row in rows {
        writer.record(row)?;
    }
    Ok(writer.finish())
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/data/src/csv_write/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/data/src/csv_write/kani_proofs.rs"]
mod kani_proofs;
