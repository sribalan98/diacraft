//! A small deterministic random stream (SplitMix64): the same seed gives the same cases on every run, on every machine.

use diacraft_testkit_base::rng::SplitMix;

/// SplitMix64: a 64-bit state, and a mixed 64-bit word out for each step. Not for anything but making test cases.
#[derive(Clone, Debug)]
pub struct Rng(SplitMix, bool);

impl Rng {
    /// A stream from `seed`.
    pub fn new(seed: u64) -> Rng {
        Rng(SplitMix(seed), false)
    }

    /// The stream, asked for the heavy sizes as well (`DIACRAFT_DOOR_BIG`): [`Rng::size`] then picks among them too.
    #[must_use]
    pub fn big(mut self, on: bool) -> Rng {
        self.1 = on;
        self
    }

    /// A stream for one case: the base seed, the name of what is swept and the case's number, mixed, so that each case has a stream of its own and a case can be replayed alone.
    pub fn for_case(base: u64, what: &str, case: usize) -> Rng {
        let mut h = base ^ 0xCBF2_9CE4_8422_2325;
        for b in what.bytes() {
            h = (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01B3);
        }
        let mut rng = Rng(SplitMix(h ^ (case as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)), false);
        // Two steps to spread a small case number through the state.
        rng.word();
        rng.word();
        rng
    }

    /// The next 64 bits.
    pub fn word(&mut self) -> u64 {
        self.0.next()
    }

    /// A number below `n` (0 when `n` is 0).
    pub fn below(&mut self, n: usize) -> usize {
        if n == 0 { 0 } else { usize::try_from(self.word() % (n as u64)).unwrap_or(0) }
    }

    /// A number in `lo..=hi` (`lo` when `hi` is not above it).
    pub fn between(&mut self, lo: usize, hi: usize) -> usize {
        if hi <= lo { lo } else { lo + self.below(hi - lo + 1) }
    }

    /// True once in `n`.
    pub fn one_in(&mut self, n: usize) -> bool {
        self.below(n) == 0
    }

    /// One of `items`, or `None` for an empty list.
    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> Option<&'a T> {
        items.get(self.below(items.len()))
    }

    /// One of `modest` sizes, or, when the stream is asked for the heavy ones, of `modest` and `heavy` together.
    pub fn size(&mut self, modest: &[usize], heavy: &[usize]) -> usize {
        let pool = if self.1 { [modest, heavy].concat() } else { modest.to_vec() };
        pool.get(self.below(pool.len())).copied().unwrap_or(0)
    }

    /// A byte.
    pub fn byte(&mut self) -> u8 {
        u8::try_from(self.word() & 0xFF).unwrap_or(0)
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/testkit/src/door/rng/tests.rs"]
mod tests;
