//! The source text of a block and where each of its characters starts, for a target that writes letters as text.

/// The source text of a block and where each of its characters starts, for a target that writes letters as text.
#[derive(Clone, Copy, Debug)]
pub struct TextSource<'a> {
    /// The characters of the block's runs, in order, line feeds included: what [`PlacedGlyph::chars`](crate::PlacedGlyph::chars) counts.
    pub text: &'a str,
    /// The byte offset in `text` of each character, and at the end `text.len()`: `chars + 1` numbers.
    pub byte_at: &'a [usize],
}

impl<'a> TextSource<'a> {
    /// The text of the characters `range` counts, or `None` when the range is not inside the block.
    pub fn slice(&self, range: &std::ops::Range<usize>) -> Option<&'a str> {
        let bytes = self.bytes(range)?;
        self.text.get(bytes)
    }

    /// The bytes of `text` the characters `range` count.
    pub fn bytes(&self, range: &std::ops::Range<usize>) -> Option<std::ops::Range<usize>> {
        if range.start > range.end {
            return None;
        }
        Some(*self.byte_at.get(range.start)?..*self.byte_at.get(range.end)?)
    }
}
