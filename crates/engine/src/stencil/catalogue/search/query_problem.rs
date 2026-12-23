//! Why a query is not one.

use super::{MAX_QUERY_CHARS, MAX_QUERY_WORDS, MAX_WORD_CHARS};

/// Why a query is not one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum QueryProblem {
    /// No word in it: blank, or only punctuation.
    NoWords,
    /// More than [`MAX_QUERY_CHARS`] characters.
    TooLong,
    /// More than [`MAX_QUERY_WORDS`] different words.
    TooManyWords,
    /// A word of more than [`MAX_WORD_CHARS`] characters.
    WordTooLong,
}

impl QueryProblem {
    /// The refusal, in words.
    pub(crate) fn words(self) -> String {
        match self {
            QueryProblem::NoWords => "`text` has no words in it: give letters or digits to look for".to_owned(),
            QueryProblem::TooLong => {
                format!("`text` is longer than {MAX_QUERY_CHARS} characters: a search takes at most {MAX_QUERY_CHARS} characters")
            }
            QueryProblem::TooManyWords => {
                format!("`text` has more than {MAX_QUERY_WORDS} different words: a search takes at most {MAX_QUERY_WORDS} different words")
            }
            QueryProblem::WordTooLong => {
                format!("`text` has a word of more than {MAX_WORD_CHARS} characters: a word of a search is at most {MAX_WORD_CHARS} characters")
            }
        }
    }
}
