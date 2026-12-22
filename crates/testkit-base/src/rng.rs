//! Seeded streams for tests: the same seed gives the same values on every run, on every machine.

/// SplitMix64: a 64-bit state, and a mixed 64-bit word out for each step. For making test cases only.
#[derive(Clone, Debug)]
pub struct SplitMix(pub u64);

impl SplitMix {
    /// The next 64 bits.
    #[expect(clippy::should_implement_trait, reason = "a stream with the name its callers use; it never ends, so it is no iterator")]
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number below `n`; 0 when `n` is 0. The stream takes a step either way.
    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
}

/// `count` bytes that follow from `seed` alone: xorshift64, one byte from each step.
pub fn xorshift_bytes(seed: u64, count: usize) -> Vec<u8> {
    let mut state = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    (0..count)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 32) as u8
        })
        .collect()
}

/// `len` bytes of 0 to 15 that follow from `seed`, so that they deflate to a part of their size. All are 0 for the seed 0.
pub fn nibble_bytes(len: usize, mut seed: u64) -> Vec<u8> {
    let mut out = Vec::with_capacity(len);
    while out.len() < len {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        out.extend(seed.to_le_bytes().iter().map(|b| b & 0x0F));
    }
    out.truncate(len);
    out
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/testkit-base/src/rng/tests.rs"]
mod tests;
