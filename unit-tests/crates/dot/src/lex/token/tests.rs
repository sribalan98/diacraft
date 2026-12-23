use super::Token;
use crate::lex::{Charset, Lexer};

fn words(text: &str) -> Vec<Token> {
    let mut lexer = Lexer::new(text.as_bytes(), Charset::Utf8);
    let mut found = Vec::new();
    loop {
        match lexer.next().unwrap().0 {
            Token::Eof => return found,
            word => found.push(word),
        }
    }
}

fn bare(text: &str) -> Token {
    Token::Bare(text.to_owned())
}

#[test]
fn operators_and_numerals_are_told_apart() {
    assert_eq!(words("a--b->-1"), [bare("a"), Token::Edge(false), bare("b"), Token::Edge(true), bare("-1")]);
    assert_eq!(
        words("{[=:;,+]}"),
        [Token::LBrace, Token::LBracket, Token::Equals, Token::Colon, Token::Semicolon, Token::Comma, Token::Plus, Token::RBracket, Token::RBrace,]
    );
}

#[test]
fn a_string_keeps_every_backslash_the_language_does_not_read() {
    assert_eq!(words(r#""a\"b\\" "\n\x""#), [Token::Quoted(r#"a"b\\"#.to_owned()), Token::Quoted(r"\n\x".to_owned())]);
    assert_eq!(words("\"a\\\r\nb\\\rc\\\nd\ne\""), [Token::Quoted("abcd\ne".to_owned())], "a raw line end stays");
}
