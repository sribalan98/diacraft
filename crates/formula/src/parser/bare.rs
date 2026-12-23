//! A name before `!` that holds spaces or the other characters lists, read when the text does not parse without them.
//!
//! A text is read twice at most. The first reading is the plain grammar's, so a text that parses is never read another way. Only a text that does not parse
//! is read again, with this addition: the longest run of the characters R69 lists that has a `!` right after it (blanks before the `!` count as part of the run and are dropped
//! from the name) is one name, split at its points into the segments of a path. So `Big disc.8!Width` is the name "Big disc.8" and the cell `Width`, and `a@b!Width` the name "a@b".
//!
//! **One pass.** A run is scanned once: a later name that begins inside a run already scanned has the same end and the same answer, so the scan is kept and not made again, and
//! the bytes looked at stay about the length of the text however many words it holds (`Parser::looked`). The scan also finds where the name ends (without the blanks before the `!`)
//! and the last part of the run that no name may hold (empty, or longer than `MAX_NAME_BYTES`), so a name that begins before that part is refused at once and only a name that is
//! taken is cut at its points, once.

use std::ops::Range;
use std::sync::Arc;

use super::{MAX_NAME_BYTES, Node, Parser, Res};
use crate::{ParseErrorKind, Segment, SegmentSpan};

/// What an error value is spelled, in capitals: a run that begins with one of these is the error value and no name.
const ERROR_SPELLINGS: [&str; 11] = ["#DIV/0!", "#DIV/0", "#VALUE!", "#REF!", "#NUM!", "#NUM", "#N/A!", "#N/A", "#NA!", "#DIM!", "#NAME?"];

/// A run of the characters of a bare name, found once: where it begins and ends, whether a `!` stands right after it, where its name ends and which part of it no name may hold.
#[derive(Clone, Copy, Debug)]
pub(super) struct Run {
    pub(super) start: usize,
    pub(super) end: usize,
    pub(super) bang: bool,
    /// Where the name ends: `end` less the blanks before the `!`.
    name_end: usize,
    /// The last part between points (its first byte and the place after its last) that is empty or longer than `MAX_NAME_BYTES`, when the run holds one. Only the last matters: a
    /// name that begins before it holds it, and one that begins after it holds none.
    bad: Option<(usize, usize)>,
}

impl Run {
    /// Whether the name that begins at `start` has parts that are all there and no longer than `MAX_NAME_BYTES`. A name that begins inside a part that is too long holds only the
    /// rest of it, which may fit.
    fn cuts_clean(&self) -> bool {
        match self.bad {
            None => true,
            Some((from, to)) => self.start >= from && to.saturating_sub(self.start) <= MAX_NAME_BYTES,
        }
    }
}

impl Parser<'_> {
    /// The run that begins at the position, with a `!` right after it: its end, blanks before the `!` included. `None` in the first reading, for a position that does not begin a
    /// name, and for a run with no `!` after it.
    pub(super) fn bare_run(&mut self) -> Option<Run> {
        if !self.bare || !self.peek().is_some_and(begins_bare) {
            return None;
        }
        let start = self.pos;
        let run = match self.run {
            Some(known) if known.start <= start && start < known.end => Run { start, ..known },
            _ => self.scan_run(start)?,
        };
        run.bang.then_some(run)
    }

    /// Looks for the end of the run that begins at `start`, keeps what it finds and counts the bytes it looked at: the run, once, and one more for the byte after it.
    fn scan_run(&mut self, start: usize) -> Option<Run> {
        let rest = self.src.get(start..)?;
        let mut part_from = start;
        let mut name_end = start;
        let mut bad = None;
        let mut len = rest.len();
        for (at, c) in rest.char_indices() {
            if !holds_bare(c) {
                len = at;
                break;
            }
            let place = start.saturating_add(at);
            if c == '.' {
                bad = Self::judge(part_from, place).or(bad);
                part_from = place.saturating_add(1);
            }
            if c != ' ' {
                name_end = place.saturating_add(c.len_utf8());
            }
        }
        self.looked = self.looked.saturating_add(len).saturating_add(1);
        let end = start.saturating_add(len);
        bad = Self::judge(part_from, name_end).or(bad);
        let run = Run { start, end, bang: rest.get(len..).is_some_and(|after| after.starts_with('!')), name_end, bad };
        self.run = Some(run);
        Some(run)
    }

    /// The part of a name from `from` to `to`, when it is empty or too long.
    fn judge(from: usize, to: usize) -> Option<(usize, usize)> {
        let len = to.saturating_sub(from);
        (len == 0 || len > MAX_NAME_BYTES).then_some((from, to))
    }

    /// The segments of the bare name at the position, when there is one: the run, without the blanks before its `!`, cut at its points; the position is left after the name. `None`
    /// leaves the position and reads nothing, so the path is read as it always was, and fails as it always did. A name with a part that is empty or too long is refused from the scan
    /// of its run, with nothing cut; a name that is taken is cut once, and each part is counted as a node, as a name is.
    pub(super) fn bare_segments(&mut self) -> Res<Option<Vec<Segment>>> {
        let Some(run) = self.bare_run() else { return Ok(None) };
        if !run.cuts_clean() || run.start >= run.name_end {
            return Ok(None);
        }
        let Some(text) = self.src.get(run.start..run.name_end) else { return Ok(None) };
        self.looked = self.looked.saturating_add(text.len());
        let mut segments = Vec::new();
        let mut at = run.start;
        for part in text.split('.') {
            self.count(1)?;
            self.note_segment(at..at + part.len());
            segments.push(Segment { name: Arc::from(part), index: None });
            at += part.len() + 1;
        }
        self.pos = run.name_end;
        Ok(Some(segments))
    }

    fn note_segment(&mut self, name: Range<usize>) {
        if let Some(rec) = self.rec.as_mut() {
            rec.segments.push(SegmentSpan { name, index: None });
        }
    }

    /// A `#` that does not begin a colour or an error value, in the second reading: a bare name that begins with it, when a `!` follows its run.
    pub(super) fn hash_name(&mut self) -> Option<Res<Node>> {
        if spells_error(self.rest()) || self.bare_run().is_none() {
            return None;
        }
        Some(self.reference())
    }

    /// What a name that begins outside the first reading's letters is: the reference the run makes, or the same refusal an operand has always had.
    pub(super) fn bare_operand(&mut self) -> Res<Node> {
        if self.bare_run().is_some() { self.reference() } else { self.fail(ParseErrorKind::ExpectedOperand) }
    }
}

/// Whether `c` may begin a bare name: a letter, a character outside ASCII that is no blank, and `?`, `~`, `@`, `#` and `_`.
pub(super) fn begins_bare(c: char) -> bool {
    c.is_ascii_alphabetic() || matches!(c, '?' | '~' | '@' | '#' | '_') || (!c.is_ascii() && !c.is_whitespace())
}

/// Whether `c` may stand in a bare name after its first character: those, digits, `$`, the point and the space.
fn holds_bare(c: char) -> bool {
    begins_bare(c) || c.is_ascii_digit() || matches!(c, '$' | '.' | ' ')
}

/// Whether `text` begins with an error value's spelling, in any letter case, and does not go on as one name (`#NUMBER` is a name, `#NUM` is not).
pub(super) fn spells_error(text: &str) -> bool {
    ERROR_SPELLINGS.iter().any(|spelling| {
        let head = text.get(..spelling.len()).filter(|head| head.eq_ignore_ascii_case(spelling));
        match head {
            None => false,
            Some(_) if spelling.ends_with(['!', '?']) => true,
            Some(_) => !text.get(spelling.len()..).and_then(|rest| rest.chars().next()).is_some_and(|c| c.is_alphanumeric() || c == '_'),
        }
    })
}
