use super::*;

const STR: TokenKind = TokenKind::Str { raw: false };
const RAW: TokenKind = TokenKind::Str { raw: true };

/// Each token of `text` as its kind and the text it names.
fn tokens(text: &str) -> Vec<(TokenKind, &str)> {
    Lexer::new(text.as_bytes()).map(|t| (t.kind, text.get(t.start..t.end).unwrap_or_default())).collect()
}

#[test]
fn a_comment_is_one_token_and_block_comments_nest() {
    let text = "a // \"x\" { r\"\nb /* c /* d */ '}' */ e / f";
    assert_eq!(tokens(text), [(TokenKind::Comment, "// \"x\" { r\""), (TokenKind::Comment, "/* c /* d */ '}' */")]);
    // an open comment ends with the text
    assert_eq!(tokens("x /* /* */ {"), [(TokenKind::Comment, "/* /* */ {")]);
}

#[test]
fn a_string_is_the_body_between_its_quotes() {
    assert_eq!(tokens(r#"x("a\"{//", b"b", c"c")"#).iter().filter(|t| t.0 == STR).map(|t| t.1).collect::<Vec<_>>(), [r#"a\"{//"#, "b", "c"]);
    assert_eq!(tokens(r###"r"a\" br#"b"{"# cr##"c"#"##"###), [(RAW, r"a\"), (RAW, r#"b"{"#), (RAW, r##"c"#"##)]);
    // an open string ends with the text
    assert_eq!(tokens(r#""a \"#), [(STR, r"a \")]);
    assert_eq!(tokens(r##"r#"a" }"##), [(RAW, r#"a" }"#)]);
    assert_eq!(tokens(r##"r#"##), []);
}

#[test]
fn the_letters_of_a_name_begin_no_raw_string() {
    assert_eq!(tokens(r#"bar"x\"" br_"y" r#type"#), [(STR, r#"x\""#), (STR, "y")]);
}

#[test]
fn a_quote_opens_a_char_literal_or_a_lifetime() {
    let chars = [r"'a'", r"'\''", r"'\\'", r"'\n'", r"'\x7f'", r"'\u{10FFFF}'", "'é'", "'\"'", "'{'"];
    let text = chars.join(" ");
    assert_eq!(tokens(&text), chars.map(|c| (TokenKind::Char, c)));
    // a lifetime and a label are no token, and what follows them is read
    assert_eq!(tokens("&'a str; 'l: loop"), [(TokenKind::Semicolon, ";")]);
    assert_eq!(tokens("'\\"), []);
}

#[test]
fn an_escape_with_underscores_is_one_char_literal() {
    let text = r#"'\u{1_0_0_0_0_0}',"{""#;
    assert_eq!(tokens(text), [(TokenKind::Char, r"'\u{1_0_0_0_0_0}'"), (TokenKind::Comma, ","), (STR, "{")]);
}

#[test]
fn the_test_attribute_and_the_delimiters_are_tokens() {
    let kinds = |text: &str| tokens(text).into_iter().map(|t| t.0).collect::<Vec<_>>();
    assert_eq!(tokens("#[cfg(test)]\nmod t;"), [(TokenKind::CfgTest, "#[cfg(test)]"), (TokenKind::Semicolon, ";")]);
    use TokenKind::{Close, Comma, Open};
    assert_eq!(kinds("#[cfg(x)]"), [Open(b'['), Open(b'('), Close(b')'), Close(b']')]);
    assert_eq!(kinds("{f(a, [b]) }"), [Open(b'{'), Open(b'('), Comma, Open(b'['), Close(b']'), Close(b')'), Close(b'}')]);
    // the attribute in a string or a comment is none
    assert_eq!(kinds("\"#[cfg(test)]\" // #[cfg(test)]"), [STR, TokenKind::Comment]);
}
