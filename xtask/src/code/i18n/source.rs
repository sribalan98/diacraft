//! The string literals of a Rust source, each with the brackets it sits in, outside comments and test code.
//!
//! The scanner knows just enough of Rust to say where a literal is: the call or macro it is an argument of, which argument it is,
//! and the field it is the value of. It never panics on a text that is not Rust.

mod literal;
mod reader;
mod test_items;

pub use literal::Literal;

use crate::code::kani::find;
use reader::Reader;
use test_items::TestItems;

/// A bracket the literal is inside: who it belongs to and which argument of it the literal is in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    /// `name` for `name(`, `.name` for a method, `name!` for a macro, the type's name for a struct literal; `None` for a bare bracket.
    pub callee: Option<String>,
    /// The argument the literal is in, from 0.
    pub arg: usize,
    /// A number of its own, the same for every literal of the same bracket.
    pub frame: usize,
}

/// What the scanner sees of the text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Token {
    Ident(String),
    Punct(char),
    Text { text: String, line: usize },
}

/// A file that a module behind `#[cfg(test)]` or `#[cfg(kani)]` may load.
pub struct TestModule {
    /// From the root, with `/` separators.
    pub file: String,
    /// Whether a `#[path]` names it.
    pub by_path: bool,
}

/// The literals of `source`.
pub fn literals(source: &str) -> Vec<Literal> {
    let (tokens, notes) = tokens(source);
    let mut found = Vec::new();
    let mut calls: Vec<Call> = Vec::new();
    let mut frames = 0usize;
    let mut test = TestItems::default();
    for (at, token) in tokens.iter().enumerate() {
        if test.skips(&tokens, at) {
            continue;
        }
        match token {
            Token::Punct('(' | '[' | '{') => {
                frames += 1;
                calls.push(Call { callee: callee_before(&tokens, at), arg: 0, frame: frames });
            }
            Token::Punct(')' | ']' | '}') => {
                calls.pop();
            }
            Token::Punct(',') => {
                if let Some(call) = calls.last_mut() {
                    call.arg += 1;
                }
            }
            Token::Text { text, line } => found.push(Literal {
                text: text.clone(),
                line: *line,
                calls: calls.clone(),
                field: field_before(&tokens, at),
                note: notes.iter().find(|(l, _)| l + 1 == *line).map(|(_, n)| n.clone()),
            }),
            Token::Punct(_) | Token::Ident(_) => {}
        }
    }
    found
}

/// The token `back` places before `at`.
fn before(tokens: &[Token], at: usize, back: usize) -> Option<&Token> {
    at.checked_sub(back).and_then(|i| tokens.get(i))
}

/// The name the bracket at `at` belongs to.
fn callee_before(tokens: &[Token], at: usize) -> Option<String> {
    match before(tokens, at, 1)? {
        Token::Ident(name) => match before(tokens, at, 2) {
            Some(Token::Punct('.')) => Some(format!(".{name}")),
            _ => Some(name.clone()),
        },
        Token::Punct('!') => match before(tokens, at, 2) {
            Some(Token::Ident(name)) => Some(format!("{name}!")),
            _ => None,
        },
        _ => None,
    }
}

/// The field the literal at `at` is the value of: `name: "…"`, not a path's `::`.
fn field_before(tokens: &[Token], at: usize) -> Option<String> {
    let (Some(Token::Punct(':')), Some(Token::Ident(name))) = (before(tokens, at, 1), before(tokens, at, 2)) else { return None };
    (!matches!(before(tokens, at, 3), Some(Token::Punct(':')))).then(|| name.clone())
}

/// The files of the modules that `source`, the file at `file`, declares behind `#[cfg(test)]` or `#[cfg(kani)]`, with or without a `#[path]`, or
/// inside an inline module behind them: they are test code. A module with no `#[path]` may be in either of the two files rustc looks for.
pub fn test_modules(file: &str, source: &str) -> Vec<TestModule> {
    find::parse(source)
        .modules
        .iter()
        .filter(|module| (module.cfg_test || module.cfg_kani) && !module.inline)
        .flat_map(|module| {
            let by_path = module.path.is_some();
            find::targets(file, module).into_iter().flatten().map(move |file| TestModule { file, by_path })
        })
        .collect()
}

/// The tokens of `source` with its comments left out, and the `// i18n:` notes with the line each is on.
pub(crate) fn tokens(source: &str) -> (Vec<Token>, Vec<(usize, String)>) {
    let mut reader = Reader { rest: source, line: 1 };
    let mut tokens = Vec::new();
    let mut notes = Vec::new();
    while let Some(next) = reader.peek() {
        if reader.rest.starts_with("//") {
            let line = reader.line;
            let comment = reader.take_while(|c| c != '\n');
            if let Some(note) = comment.strip_prefix("// i18n:") {
                notes.push((line, note.trim().to_owned()));
            }
        } else if reader.rest.starts_with("/*") {
            reader.block_comment();
        } else if next == '"' {
            let line = reader.line;
            tokens.push(Token::Text { text: reader.string(), line });
        } else if next == '\'' {
            reader.character_or_lifetime();
        } else if next.is_alphabetic() || next == '_' {
            let line = reader.line;
            let name = reader.take_while(|c| c.is_alphanumeric() || c == '_');
            match reader.raw_string(name) {
                Some(text) => tokens.push(Token::Text { text, line }),
                None => tokens.push(Token::Ident(name.to_owned())),
            }
        } else {
            reader.advance();
            if !next.is_whitespace() {
                tokens.push(Token::Punct(next));
            }
        }
    }
    (tokens, notes)
}
