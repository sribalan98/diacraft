//! A path pattern of `_headers`.

/// The most pieces a pattern has, and the longest path it is matched against: the matcher's work is the pieces times the square of the path.
const MAX_TOKENS: usize = 64;

const MAX_PATH: usize = 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Token {
    Literal(Vec<char>),
    /// `:name`: one or more characters but `/`.
    Placeholder,
    /// `*`: any characters.
    Splat,
}

/// A path pattern of `_headers`: a path with at most one splat (`*`, which matches any characters, `/` too) and any number of placeholders (`:name`,
/// which match one or more characters but not `/`, and may be in the middle of a segment).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::site) struct Pattern {
    tokens: Vec<Token>,
    /// The names a value may refer to with a colon: the placeholders', and `splat` when there is a splat.
    pub(super) names: Vec<String>,
}

impl Pattern {
    pub(in crate::site) fn compile(text: &str) -> Result<Pattern, String> {
        if text.starts_with("https://") || text.starts_with("http://") {
            return Err(format!("`{text}` is a rule for a host: this check reads rules for paths only"));
        }
        if !text.starts_with('/') {
            return Err(format!("`{text}` must start with /"));
        }
        let mut names = Vec::new();
        let mut tokens = Vec::new();
        match text.split_once('*') {
            Some((_, after)) if after.contains('*') => return Err(format!("`{text}` has more than one splat, and Pages accepts one")),
            Some((before, after)) => {
                scan(before, &mut names, &mut tokens)?;
                tokens.push(Token::Splat);
                names.push("splat".to_owned());
                scan(after, &mut names, &mut tokens)?;
            }
            None => scan(text, &mut names, &mut tokens)?,
        }
        if tokens.len() > MAX_TOKENS {
            return Err(format!("`{text}` has more than {MAX_TOKENS} pieces"));
        }
        Ok(Pattern { tokens, names })
    }

    /// Whether the whole of `path` is matched. Reachable positions are carried from piece to piece, so the work is bounded by the pieces and the square of the path.
    pub(in crate::site) fn matches(&self, path: &str) -> bool {
        let chars: Vec<char> = path.chars().collect();
        if chars.len() > MAX_PATH {
            return false;
        }
        let end = chars.len();
        let mut reach = vec![false; end + 1];
        if let Some(first) = reach.first_mut() {
            *first = true;
        }
        for token in &self.tokens {
            let mut next = vec![false; end + 1];
            for from in (0..=end).filter(|p| reach.get(*p).copied().unwrap_or(false)) {
                match token {
                    Token::Literal(text) => {
                        let to = from + text.len();
                        if chars.get(from..to) == Some(text.as_slice())
                            && let Some(slot) = next.get_mut(to)
                        {
                            *slot = true;
                        }
                    }
                    Token::Placeholder => {
                        for to in from + 1..=end {
                            if chars.get(to - 1) == Some(&'/') {
                                break;
                            }
                            if let Some(slot) = next.get_mut(to) {
                                *slot = true;
                            }
                        }
                    }
                    Token::Splat => {
                        for slot in next.iter_mut().skip(from) {
                            *slot = true;
                        }
                    }
                }
            }
            reach = next;
        }
        reach.get(end).copied().unwrap_or(false)
    }
}

/// The pieces of `part` (a pattern with no splat in it): text and placeholders. `names` collects the placeholders' names.
fn scan(part: &str, names: &mut Vec<String>, tokens: &mut Vec<Token>) -> Result<(), String> {
    let chars: Vec<char> = part.chars().collect();
    let mut literal: Vec<char> = Vec::new();
    let mut at = 0;
    while let Some(&c) = chars.get(at) {
        let starts_name = c == ':' && chars.get(at + 1).is_some_and(char::is_ascii_alphabetic);
        if !starts_name {
            literal.push(c);
            at += 1;
            continue;
        }
        if !literal.is_empty() {
            tokens.push(Token::Literal(std::mem::take(&mut literal)));
        }
        let name: String = chars.iter().skip(at + 1).take_while(|c| c.is_ascii_alphanumeric() || **c == '_').collect();
        at += 1 + name.chars().count();
        if name == "splat" {
            return Err("`:splat` is the name of the splat, not of a placeholder".into());
        }
        if names.contains(&name) {
            return Err(format!("the placeholder `:{name}` is used twice, and Pages takes each name once"));
        }
        names.push(name);
        tokens.push(Token::Placeholder);
    }
    if !literal.is_empty() {
        tokens.push(Token::Literal(literal));
    }
    Ok(())
}
