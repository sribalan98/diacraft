//! The carry-over of an offset of the old text of a block to the new text of it (R10 item 3): the longest common prefix, of length `p`, then the longest common suffix of what is left, of length `s`.

/// The carry-over of an offset of the old text of a block to the new text of it (R10 item 3): the longest common prefix, of length `p`, then the longest common
/// suffix of what is left, of length `s`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Mapping {
    pub p: usize,
    pub s: usize,
    pub old_len: usize,
    pub new_len: usize,
}

impl Mapping {
    /// The mapping of the text `old` to the text `new`, each the paragraphs joined by U+000A.
    pub(crate) fn of(old: &[&str], new: &[&str]) -> Mapping {
        let length = |parts: &[&str]| parts.iter().map(|s| s.chars().count()).fold(parts.len().saturating_sub(1), usize::saturating_add);
        let (old_len, new_len) = (length(old), length(new));
        let p = joined(old).zip(joined(new)).take_while(|(a, b)| a == b).count();
        let room = old_len.min(new_len).saturating_sub(p);
        let s = joined_back(old).zip(joined_back(new)).take(room).take_while(|(a, b)| a == b).count();
        Mapping { p, s, old_len, new_len }
    }

    /// Where the offset `x` of the old text is in the new: an offset up to `p` stays, one from `old_len - s` on moves by the change of length, any other is `p`.
    pub(crate) fn map(&self, x: usize) -> usize {
        if x <= self.p {
            x
        } else if x >= self.old_len.saturating_sub(self.s) {
            // x + new_len - old_len, which is at least new_len - s, never under 0.
            x.saturating_add(self.new_len).saturating_sub(self.old_len).min(self.new_len)
        } else {
            self.p
        }
    }

    /// Whether the characters from `x` for `len` lie wholly in the common prefix, or wholly in the common suffix: where each moves (a field is kept only then).
    pub(crate) fn kept(&self, x: usize, len: usize) -> Option<usize> {
        if x.saturating_add(len) <= self.p {
            Some(x)
        } else if x >= self.old_len.saturating_sub(self.s) {
            // By the change of length, even at the one offset where the prefix and the suffix meet (which [`Mapping::map`] leaves to the prefix): the field's
            // characters are the suffix's.
            Some(x.saturating_add(self.new_len).saturating_sub(self.old_len))
        } else {
            None
        }
    }
}

/// The characters of the paragraphs joined by U+000A, in order.
fn joined<'a>(parts: &'a [&'a str]) -> impl Iterator<Item = char> + 'a {
    // A line feed before each paragraph, the first of them left out.
    parts.iter().flat_map(|s| std::iter::once('\n').chain(s.chars())).skip(1)
}

/// The same, from the last character back.
fn joined_back<'a>(parts: &'a [&'a str]) -> impl Iterator<Item = char> + 'a {
    // A line feed after each paragraph's characters, the last of them (the one before the text's first character) one more than the text holds: the walk
    // of [`Mapping::of`] is bounded by the length of the shorter text, so it never reaches it.
    parts.iter().rev().flat_map(|s| s.chars().rev().chain(std::iter::once('\n')))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/paragraphs/zero/mapping/tests.rs"]
mod tests;
