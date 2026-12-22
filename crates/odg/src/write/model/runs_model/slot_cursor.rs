//! The script type of the letters of the stretches of one paragraph, asked **in order**: one walk of the paragraph's characters serves all of them (a stretch starts where the one before it ended or later), so that the cost of the whole is the paragraph's length and not its length for each stretch.

use diacraft_fonts::script::FontSlot;

/// The script type of the letters of the stretches of one paragraph, asked **in order**: one walk of the paragraph's characters serves all of them (a stretch starts where the one before it
/// ended or later), so that the cost of the whole is the paragraph's length and not its length for each stretch. `start` and `end` are places in characters. A stretch asked for out of order
/// walks again from the start of the paragraph, and the caller counts what the cursor walked ([`SlotCursor::walked`]).
pub(crate) struct SlotCursor<'a> {
    chars: &'a str,
    at_char: usize,
    at_byte: usize,
    walked: usize,
}

impl<'a> SlotCursor<'a> {
    pub(crate) fn new(chars: &'a str) -> SlotCursor<'a> {
        SlotCursor { chars, at_char: 0, at_byte: 0, walked: 0 }
    }

    /// How many characters the cursor has walked so far.
    pub(crate) fn walked(&self) -> usize {
        self.walked
    }

    /// The script type most of the letters of the characters `start..end` belong to (a tie goes to the Latin type, then the Asian one).
    pub(crate) fn slot(&mut self, start: usize, end: usize) -> FontSlot {
        if start < self.at_char {
            self.at_char = 0;
            self.at_byte = 0;
        }
        // On to the start of the stretch: the cursor stays there.
        while self.at_char < start {
            let Some(c) = self.chars.get(self.at_byte..).and_then(|rest| rest.chars().next()) else { break };
            self.at_char = self.at_char.saturating_add(1);
            self.at_byte = self.at_byte.saturating_add(c.len_utf8());
            self.walked = self.walked.saturating_add(1);
        }
        let mut letters = crate::lang::Letters::default();
        for c in self.chars.get(self.at_byte..).unwrap_or_default().chars().take(end.saturating_sub(start)) {
            letters.add_char(c);
            self.walked = self.walked.saturating_add(1);
        }
        letters.slot()
    }
}
