//! The base64 text of a picture or an icon (RFC 4648 section 4), with the line breaks writers put in it and the padding optional.

use diacraft_container::base64::sextet;

/// Why a text does not decode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Refused {
    /// A character of another alphabet, padding before the end, or a last group of one character.
    Invalid,
    /// More bytes than the caller takes.
    TooLong,
}

/// A decoder fed one character at a time: it holds the bits of at most one group.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Decoder {
    bits: u32,
    /// The characters of the group so far: 0 to 3.
    held: u8,
    /// The padding characters so far: 0 to 2.
    padding: u8,
}

impl Decoder {
    /// Takes one character: up to one byte comes out.
    pub(crate) fn take(&mut self, byte: u8) -> Result<Option<u8>, Refused> {
        if matches!(byte, b' ' | b'\t' | b'\r' | b'\n') {
            return Ok(None);
        }
        if byte == b'=' {
            // Padding fills a group that has two or three characters, and no more than that.
            if self.held < 2 || self.held + self.padding >= 4 {
                return Err(Refused::Invalid);
            }
            self.padding += 1;
            return Ok(None);
        }
        let Some(value) = sextet(byte) else { return Err(Refused::Invalid) };
        if self.padding > 0 {
            return Err(Refused::Invalid);
        }
        self.bits = (self.bits << 6) | value as u32;
        let out = match self.held {
            0 => None,
            1 => Some((self.bits >> 4) as u8),
            2 => Some((self.bits >> 2) as u8),
            _ => Some(self.bits as u8),
        };
        self.held = (self.held + 1) % 4;
        if self.held == 0 {
            self.bits = 0;
        }
        Ok(out)
    }

    /// The end of the text: a group of one character holds no byte, and padding that was begun fills its group.
    pub(crate) fn end(self) -> Result<(), Refused> {
        if self.held == 1 || (self.padding > 0 && self.held + self.padding != 4) { Err(Refused::Invalid) } else { Ok(()) }
    }
}

/// The bytes `pieces` stand for, which are one text. At most `most`, and no more memory than the text is long.
pub(crate) fn decode<'t>(pieces: impl Iterator<Item = &'t str> + Clone, most: usize) -> Result<Vec<u8>, Refused> {
    let written = pieces.clone().fold(0usize, |sum, piece| sum.saturating_add(piece.len()));
    let mut out = Vec::with_capacity((written / 4).saturating_mul(3).saturating_add(3).min(most));
    let mut decoder = Decoder::default();
    for byte in pieces.flat_map(str::bytes) {
        if let Some(byte) = decoder.take(byte)? {
            if out.len() >= most {
                return Err(Refused::TooLong);
            }
            out.push(byte);
        }
    }
    decoder.end()?;
    Ok(out)
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/vdx/src/base64/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/vdx/src/base64/kani_proofs.rs"]
mod kani_proofs;
