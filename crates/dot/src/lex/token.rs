//! A word of the DOT language: a name of one of its forms, an edge operator or a bracket.

/// The keywords, which a bare name never is.
const KEYWORDS: [&str; 6] = ["node", "edge", "graph", "digraph", "subgraph", "strict"];

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Token {
    /// A bare name or a numeral.
    Bare(String),
    Quoted(String),
    Html(String),
    /// `->` when true, `--` when false.
    Edge(bool),
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    Equals,
    Colon,
    Semicolon,
    Comma,
    Plus,
    Eof,
}

impl Token {
    pub(crate) fn is(&self, keyword: &str) -> bool {
        matches!(self, Token::Bare(name) if name.eq_ignore_ascii_case(keyword))
    }

    pub(crate) fn is_keyword(&self) -> bool {
        KEYWORDS.iter().any(|keyword| self.is(keyword))
    }

    /// Whether the token is a name of any of the four forms.
    pub(crate) fn is_id(&self) -> bool {
        matches!(self, Token::Bare(_) | Token::Quoted(_) | Token::Html(_)) && !self.is_keyword()
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/dot/src/lex/token/tests.rs"]
mod tests;
