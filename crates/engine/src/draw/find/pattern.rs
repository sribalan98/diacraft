//! What Find looks for: the typed text read into a [`Pattern`], and the search of one string for it (the inventory's
//!). The special characters, their spelling, which is ours, and what Match case and Whole words do are in `docs/commands/text.md`, "Find
//! and Replace".
//!
//! A search is charged to a [`Work`] before it is done, a step for each character it passes and each character it compares, and refused in words past
//! the limit. The pattern is at most [`MAX_PATTERN_CHARS`] characters, and the worst text for the plain loop (a long run of the pattern's first
//! character) is charged for what it costs, so a hostile pattern and text cannot take long. A pattern that is plain text and matches case is found by
//! `str::find`, which is linear.

mod work;

pub use work::Work;

/// The most characters of a pattern.
pub const MAX_PATTERN_CHARS: usize = 1_024;

/// A search that would pass its [`Work`]'s limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Refused;

/// A character of a pattern.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tok {
    /// This character (folded to lower case when the pattern does not match case).
    Lit(char),
    /// Any one character.
    Any,
}

/// A pattern, with the options that decide what matches it.
#[derive(Clone, Debug)]
pub struct Pattern {
    toks: Vec<Tok>,
    /// The text of the pattern when it is plain characters and matches case: the search is `str::find`.
    literal: Option<String>,
    match_case: bool,
    whole_words: bool,
}

impl Pattern {
    /// The pattern `what` names. Refused in words when it is empty or longer than [`MAX_PATTERN_CHARS`] characters.
    pub fn parse(what: &str, match_case: bool, whole_words: bool) -> Result<Pattern, String> {
        let mut toks: Vec<Tok> = Vec::new();
        let mut chars = what.chars().peekable();
        while let Some(c) = chars.next() {
            if toks.len() >= MAX_PATTERN_CHARS {
                return Err(format!("`what` must be at most {MAX_PATTERN_CHARS} characters"));
            }
            let tok = if c == '^' {
                match chars.peek().copied() {
                    Some('t') => Tok::Lit('\t'),
                    Some('l') => Tok::Lit('\u{2028}'),
                    Some('-') => Tok::Lit('\u{ad}'),
                    Some('?') => Tok::Any,
                    Some('^') => Tok::Lit('^'),
                    _ => Tok::Lit('^'),
                }
            } else {
                Tok::Lit(c)
            };
            // A caret that starts a special takes the character after it.
            if c == '^' && matches!(chars.peek().copied(), Some('t' | 'l' | '-' | '?' | '^')) {
                chars.next();
            }
            toks.push(match tok {
                Tok::Lit(l) if !match_case => Tok::Lit(fold(l)),
                other => other,
            });
        }
        if toks.is_empty() {
            return Err("`what` must hold something to find".to_owned());
        }
        let literal = (match_case && toks.iter().all(|t| matches!(t, Tok::Lit(_)))).then(|| {
            toks.iter()
                .filter_map(|t| match t {
                    Tok::Lit(c) => Some(*c),
                    Tok::Any => None,
                })
                .collect::<String>()
        });
        Ok(Pattern { toks, literal, match_case, whole_words })
    }

    /// How many characters a match has.
    pub fn len(&self) -> usize {
        self.toks.len()
    }

    /// A pattern is never empty (see [`Pattern::parse`]).
    pub fn is_empty(&self) -> bool {
        self.toks.is_empty()
    }

    fn tok_matches(&self, tok: Tok, c: char) -> bool {
        match tok {
            Tok::Any => true,
            Tok::Lit(l) if self.match_case => l == c,
            Tok::Lit(l) => l == fold(c),
        }
    }

    /// Whether a run of the text that starts after `prev` and ends before `next` is a match as far as whole words go.
    fn bounded(&self, prev: Option<char>, next: Option<char>) -> bool {
        !self.whole_words || (!prev.is_some_and(is_word) && !next.is_some_and(is_word))
    }

    /// Every match in `hay` that starts at the character `from` or after it, in order, as `(start, end)` in characters, `each` being called with it: it answers whether to
    /// go on. The characters before `from` are passed over and counted. A search that would pass the budget is refused, and what `each` was given stands.
    pub fn find_in(&self, hay: &str, from: usize, work: &mut Work, mut each: impl FnMut(usize, usize) -> bool) -> Result<(), Refused> {
        // The byte and the character the search is at, and the character before it.
        let (mut byte, mut index) = (0_usize, 0_usize);
        let mut prev: Option<char> = None;
        if from > 0 {
            match hay.char_indices().nth(from) {
                Some((b, _)) => {
                    work.charge(u64::try_from(from).unwrap_or(u64::MAX))?;
                    byte = b;
                    index = from;
                    prev = hay.get(..b).and_then(|h| h.chars().next_back());
                }
                None => {
                    work.charge(u64::try_from(hay.len()).unwrap_or(u64::MAX))?;
                    return Ok(());
                }
            }
        }
        match &self.literal {
            Some(literal) => self.find_literal(literal, hay, (byte, index, prev), work, &mut each),
            None => self.find_general(hay, (byte, index, prev), work, &mut each),
        }
    }

    /// The plain-text case, by `str::find`.
    fn find_literal(
        &self,
        literal: &str,
        hay: &str,
        (mut byte, mut index, mut prev): (usize, usize, Option<char>),
        work: &mut Work,
        each: &mut dyn FnMut(usize, usize) -> bool,
    ) -> Result<(), Refused> {
        let m = self.toks.len();
        loop {
            let Some(rest) = hay.get(byte..) else { return Ok(()) };
            let Some(found) = rest.find(literal) else {
                work.charge(u64::try_from(rest.len()).unwrap_or(u64::MAX))?;
                return Ok(());
            };
            // `str::find` scans bytes; what is charged is the bytes it passed and the characters counted after.
            work.charge(u64::try_from(found).unwrap_or(u64::MAX).saturating_add(u64::try_from(literal.len()).unwrap_or(u64::MAX)))?;
            let before = rest.get(..found).unwrap_or("");
            let start = index.saturating_add(before.chars().count());
            let prev_here = before.chars().next_back().or(prev);
            let after_at = found.saturating_add(literal.len());
            let next = rest.get(after_at..).and_then(|r| r.chars().next());
            if self.bounded(prev_here, next) {
                let end = start.saturating_add(m);
                if !each(start, end) {
                    return Ok(());
                }
                byte = byte.saturating_add(after_at);
                index = end;
                prev = literal.chars().next_back();
            } else {
                // Not a match here: go on from the second character of the run found.
                let first = rest.get(found..).and_then(|r| r.chars().next()).map_or(1, char::len_utf8);
                byte = byte.saturating_add(found).saturating_add(first);
                index = start.saturating_add(1);
                prev = rest.get(found..).and_then(|r| r.chars().next());
            }
        }
    }

    /// Every other case: a loop over the characters.
    fn find_general(
        &self,
        hay: &str,
        (mut byte, mut index, mut prev): (usize, usize, Option<char>),
        work: &mut Work,
        each: &mut dyn FnMut(usize, usize) -> bool,
    ) -> Result<(), Refused> {
        let Some(&first) = self.toks.first() else { return Ok(()) };
        let m = self.toks.len();
        loop {
            let Some(rest) = hay.get(byte..) else { return Ok(()) };
            let Some(c0) = rest.chars().next() else { return Ok(()) };
            work.charge(1)?;
            if self.tok_matches(first, c0) {
                let mut it = rest.chars();
                let mut used_bytes = 0_usize;
                let mut last = c0;
                let mut whole_run = true;
                for tok in &self.toks {
                    work.charge(1)?;
                    match it.next() {
                        Some(c) if self.tok_matches(*tok, c) => {
                            used_bytes = used_bytes.saturating_add(c.len_utf8());
                            last = c;
                        }
                        _ => {
                            whole_run = false;
                            break;
                        }
                    }
                }
                if whole_run && self.bounded(prev, it.next()) {
                    let end = index.saturating_add(m);
                    if !each(index, end) {
                        return Ok(());
                    }
                    byte = byte.saturating_add(used_bytes);
                    index = end;
                    prev = Some(last);
                    continue;
                }
            }
            byte = byte.saturating_add(c0.len_utf8());
            index = index.saturating_add(1);
            prev = Some(c0);
        }
    }
}

/// Whether `c` is a word character for Find whole words only: a letter, a digit or `_`.
pub(crate) fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// `c` in lower case when that is one character (so a match is character for character), else `c`.
fn fold(c: char) -> char {
    if c.is_ascii() {
        return c.to_ascii_lowercase();
    }
    let mut lower = c.to_lowercase();
    match (lower.next(), lower.next()) {
        (Some(one), None) => one,
        _ => c,
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/find/pattern/tests.rs"]
mod tests;
