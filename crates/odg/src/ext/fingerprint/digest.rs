//! FNV-1a over 64 bits, fed whole fields.

use crate::ext::fingerprint::Fp;

pub(super) const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;

const PRIME: u64 = 0x0000_0100_0000_01b3;

/// FNV-1a over 64 bits, fed whole fields (`docs/diacraft-format.md` 3.17), written by hand so that a file's fingerprints mean the same in every
/// build: `std`'s hashers promise no algorithm, and a toolchain that changed one would make every file read as stale.
#[derive(Clone, Debug)]
pub(crate) struct Digest(pub(super) u64);

impl Digest {
    /// A digest of the thing called `domain`: the name is the first field.
    pub(crate) fn new(domain: &str) -> Digest {
        let mut d = Digest(OFFSET);
        d.text(domain);
        d
    }

    pub(super) fn byte(&mut self, b: u8) {
        self.0 ^= u64::from(b);
        self.0 = self.0.wrapping_mul(PRIME);
    }

    /// A field: its length as eight bytes, then its bytes.
    pub(crate) fn field(&mut self, bytes: &[u8]) -> &mut Digest {
        for b in u64::try_from(bytes.len()).unwrap_or(u64::MAX).to_le_bytes() {
            self.byte(b);
        }
        for b in bytes {
            self.byte(*b);
        }
        self
    }

    pub(crate) fn text(&mut self, text: &str) -> &mut Digest {
        self.field(text.as_bytes())
    }

    pub(crate) fn finish(&self) -> Fp {
        Fp(self.0)
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/ext/fingerprint/digest/tests.rs"]
mod tests;
