//! The `#[cfg(test)]` and `#[cfg(kani)]` items, which the scanner reads past.

use super::Token;

/// The `#[cfg(test)]` and `#[cfg(kani)]` items, which the scanner reads past.
#[derive(Default)]
pub(super) struct TestItems {
    /// Whether an item is being skipped, from its attribute to its end.
    skipping: bool,
    /// The braces opened inside the skipped item.
    braces: usize,
    /// The brackets and parentheses opened inside it, so that a `;` inside one does not end it.
    others: usize,
}

impl TestItems {
    /// Whether the token at `at` belongs to a skipped item.
    pub(super) fn skips(&mut self, tokens: &[Token], at: usize) -> bool {
        if !self.skipping {
            if is_test_attribute(tokens, at) {
                self.skipping = true;
                self.braces = 0;
                self.others = 0;
                return true;
            }
            return false;
        }
        match tokens.get(at) {
            Some(Token::Punct('{')) => self.braces += 1,
            Some(Token::Punct('}')) => {
                self.braces = self.braces.saturating_sub(1);
                if self.braces == 0 {
                    self.skipping = false;
                }
            }
            Some(Token::Punct('(' | '[')) => self.others += 1,
            Some(Token::Punct(')' | ']')) => self.others = self.others.saturating_sub(1),
            Some(Token::Punct(';')) if self.braces == 0 && self.others == 0 => self.skipping = false,
            _ => {}
        }
        true
    }
}

/// Whether the tokens from `at` are `#[cfg(test)]` or `#[cfg(kani)]`.
fn is_test_attribute(tokens: &[Token], at: usize) -> bool {
    let word = |i: usize| match tokens.get(at + i) {
        Some(Token::Ident(name)) => name.as_str(),
        _ => "",
    };
    let punct = |i: usize, c: char| tokens.get(at + i) == Some(&Token::Punct(c));
    punct(0, '#') && punct(1, '[') && word(2) == "cfg" && punct(3, '(') && matches!(word(4), "test" | "kani") && punct(5, ')') && punct(6, ']')
}
