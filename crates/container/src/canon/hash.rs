//! A 64-bit hash that only aligns children: FNV-1a over bytes and lengths, mixed once at the end.

/// A 64-bit hash that only aligns children: FNV-1a over bytes and lengths, mixed once at the end. Never evidence that two things are the same:
/// every pair it matches is compared in full, so a collision cannot make two contents the same. It can only name a difference otherwise (an
/// `Order` for what is two changes), which the tests check by cutting the hash to no bits.
#[derive(Clone, Copy)]
pub(crate) struct Hash(u64);

impl Hash {
    pub(crate) fn new(tag: u8) -> Hash {
        let mut h = Hash(0xcbf2_9ce4_8422_2325);
        h.byte(tag);
        h
    }

    pub(super) fn byte(&mut self, b: u8) {
        self.0 = (self.0 ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3);
    }

    pub(super) fn u64(&mut self, v: u64) {
        for b in v.to_le_bytes() {
            self.byte(b);
        }
    }

    pub(super) fn str(&mut self, s: &str) {
        self.u64(s.len() as u64);
        for &b in s.as_bytes() {
            self.byte(b);
        }
    }

    pub(crate) fn finish(self) -> u64 {
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (z ^ (z >> 31)) & crate::test_support::hash_mask::mask()
    }
}
