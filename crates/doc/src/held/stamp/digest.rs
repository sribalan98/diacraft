//! FNV-1a over 64 bits, fed whole fields.

use super::Stamp;

const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;

const PRIME: u64 = 0x0000_0100_0000_01b3;

/// FNV-1a over 64 bits, fed whole fields.
#[derive(Clone, Debug)]
pub struct Digest(u64);

impl Digest {
    /// A digest of the thing called `domain`: the name is the first field.
    pub fn new(domain: &str) -> Digest {
        let mut digest = Digest(OFFSET);
        digest.text(domain);
        digest
    }

    fn byte(&mut self, b: u8) {
        self.0 ^= u64::from(b);
        self.0 = self.0.wrapping_mul(PRIME);
    }

    /// A field: its length as 8 little-endian bytes, then its bytes.
    pub fn bytes(&mut self, bytes: &[u8]) -> &mut Digest {
        for b in u64::try_from(bytes.len()).unwrap_or(u64::MAX).to_le_bytes() {
            self.byte(b);
        }
        for b in bytes {
            self.byte(*b);
        }
        self
    }

    /// Bytes with no length before them: pieces of one text, which the caller writes out in order (`stamp_text_row`).
    pub(super) fn raw(&mut self, bytes: &[u8]) -> &mut Digest {
        for b in bytes {
            self.byte(*b);
        }
        self
    }

    /// A field of text.
    pub fn text(&mut self, text: &str) -> &mut Digest {
        self.bytes(text.as_bytes())
    }

    /// The stamp of what was fed so far.
    pub fn finish(&self) -> Stamp {
        Stamp(self.0)
    }
}
