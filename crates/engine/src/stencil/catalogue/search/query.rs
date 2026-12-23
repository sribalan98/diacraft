//! What is looked for: the different words of a query, and whether all of them or any one decides.

use std::ops::ControlFlow;

use super::{MAX_QUERY_CHARS, QueryProblem};

/// The most different words a query holds.
pub const MAX_QUERY_WORDS: usize = 16;
/// The longest word of a query, in characters. A longer word of a master is not compared (no query word can equal it).
pub const MAX_WORD_CHARS: usize = 64;

/// What is looked for: the different words of a query, and whether all of them or any one decides.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Query {
    pub(super) words: Vec<String>,
    all: bool,
}

/// A word of a text.
enum Word<'a> {
    /// The word, in lower case.
    Fits(&'a str),
    /// A word of more than [`MAX_WORD_CHARS`] characters, which is not given.
    TooLong,
}

impl Query {
    /// The query `text` makes; `all` is AND, and `false` is OR.
    pub(crate) fn parse(text: &str, all: bool) -> Result<Query, QueryProblem> {
        // A text of more than the longest query is refused after a look at its first characters only.
        if text.chars().nth(MAX_QUERY_CHARS).is_some() {
            return Err(QueryProblem::TooLong);
        }
        let mut words: Vec<String> = Vec::new();
        let mut problem = None;
        let _ = each_word(text, |word| match word {
            Word::TooLong => {
                problem = Some(QueryProblem::WordTooLong);
                ControlFlow::Break(())
            }
            Word::Fits(w) => {
                if !words.iter().any(|known| known == w) {
                    if words.len() >= MAX_QUERY_WORDS {
                        problem = Some(QueryProblem::TooManyWords);
                        return ControlFlow::Break(());
                    }
                    words.push(w.to_owned());
                }
                ControlFlow::Continue(())
            }
        });
        if let Some(problem) = problem {
            return Err(problem);
        }
        if words.is_empty() {
            return Err(QueryProblem::NoWords);
        }
        Ok(Query { words, all })
    }

    /// The different words, in lower case, in the order they were given.
    pub(crate) fn words(&self) -> &[String] {
        &self.words
    }

    /// Whether every word must be found (AND), and not any one (OR).
    pub(crate) fn is_all(&self) -> bool {
        self.all
    }

    /// The bits of the query's words that `text` holds, added to `mask`; stops at once when `mask` decides the master. Returns whether it is decided.
    pub(super) fn read(&self, text: &str, mask: &mut u32, tokens: &mut u64) -> bool {
        let flow = each_word(text, |word| {
            if let Word::Fits(w) = word {
                *tokens = tokens.saturating_add(1);
                for (i, known) in self.words.iter().enumerate() {
                    if known == w {
                        *mask |= 1_u32 << i;
                    }
                }
                if self.decided(*mask) {
                    return ControlFlow::Break(());
                }
            }
            ControlFlow::Continue(())
        });
        flow.is_break()
    }

    /// Whether the words found decide that the master matches.
    pub(super) fn decided(&self, mask: u32) -> bool {
        if self.all {
            // `words.len() <= MAX_QUERY_WORDS`, so the shift cannot overflow.
            mask == (1_u32 << self.words.len()) - 1
        } else {
            mask != 0
        }
    }
}

/// Calls `f` with each word of `text`, in order, until it says [`ControlFlow::Break`]. **One pass over the text, and one buffer** that holds at most one word
/// ([`MAX_WORD_CHARS`] characters): no allocation for a word, and a word of a million letters costs a pass over its letters and no more memory.
fn each_word<B>(text: &str, mut f: impl FnMut(Word<'_>) -> ControlFlow<B>) -> ControlFlow<B> {
    let mut buffer = String::with_capacity(MAX_WORD_CHARS * 2);
    let (mut chars, mut over) = (0_usize, false);
    for c in text.chars().chain(std::iter::once(' ')) {
        if c.is_alphanumeric() {
            if chars < MAX_WORD_CHARS {
                buffer.extend(c.to_lowercase());
                chars += 1;
            } else {
                over = true;
            }
            continue;
        }
        if over {
            f(Word::TooLong)?;
        } else if chars > 0 {
            f(Word::Fits(&buffer))?;
        }
        buffer.clear();
        (chars, over) = (0, false);
    }
    ControlFlow::Continue(())
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/catalogue/search/query/tests.rs"]
mod tests;
