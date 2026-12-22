//! The text still to read, and the line it starts on.

/// The text still to read, and the line it starts on.
pub(super) struct Reader<'a> {
    pub(super) rest: &'a str,
    pub(super) line: usize,
}

impl<'a> Reader<'a> {
    pub(super) fn peek(&self) -> Option<char> {
        self.rest.chars().next()
    }

    pub(super) fn advance(&mut self) -> Option<char> {
        let next = self.rest.chars().next()?;
        self.rest = self.rest.get(next.len_utf8()..).unwrap_or_default();
        if next == '\n' {
            self.line += 1;
        }
        Some(next)
    }

    /// Reads while `keep` says so, and gives what was read.
    pub(super) fn take_while(&mut self, keep: impl Fn(char) -> bool) -> &'a str {
        let start = self.rest;
        while self.peek().is_some_and(&keep) {
            self.advance();
        }
        start.get(..start.len() - self.rest.len()).unwrap_or_default()
    }

    pub(super) fn block_comment(&mut self) {
        let mut depth = 0usize;
        while self.peek().is_some() {
            if self.rest.starts_with("/*") {
                depth += 1;
                self.advance();
                self.advance();
            } else if self.rest.starts_with("*/") {
                depth = depth.saturating_sub(1);
                self.advance();
                self.advance();
                if depth == 0 {
                    break;
                }
            } else {
                self.advance();
            }
        }
    }

    /// The body of a `"…"` literal, with its escapes read; the opening quote is next.
    pub(super) fn string(&mut self) -> String {
        self.advance();
        let mut text = String::new();
        while let Some(c) = self.advance() {
            match c {
                '"' => break,
                '\\' => self.escape(&mut text),
                other => text.push(other),
            }
        }
        text
    }

    /// One escape after its `\`.
    fn escape(&mut self, text: &mut String) {
        match self.advance() {
            Some('n') => text.push('\n'),
            Some('t') => text.push('\t'),
            Some('r') => text.push('\r'),
            Some('0') => text.push('\0'),
            Some('x') => {
                let digits: String = [self.advance(), self.advance()].into_iter().flatten().collect();
                text.extend(u32::from_str_radix(&digits, 16).ok().and_then(char::from_u32));
            }
            Some('u') => {
                self.advance();
                let digits = self.take_while(|c| c != '}' && c != '"').replace('_', "");
                if self.peek() == Some('}') {
                    self.advance();
                }
                text.extend(u32::from_str_radix(&digits, 16).ok().and_then(char::from_u32));
            }
            // A line continuation: the line break and the blanks that start the next line are not part of the text.
            Some('\n') => {
                self.take_while(char::is_whitespace);
            }
            Some(other) => text.push(other),
            None => {}
        }
    }

    /// The body of a raw literal when `name` is its prefix (`r`, `br`, `cr`) and its hashes and quote follow.
    pub(super) fn raw_string(&mut self, name: &str) -> Option<String> {
        if !matches!(name, "r" | "br" | "cr") {
            return None;
        }
        let hashes = self.rest.chars().take_while(|&c| c == '#').count();
        if !self.rest.get(hashes..)?.starts_with('"') {
            return None;
        }
        for _ in 0..=hashes {
            self.advance();
        }
        let close = format!("\"{}", "#".repeat(hashes));
        let start = self.rest;
        while self.peek().is_some() && !self.rest.starts_with(&close) {
            self.advance();
        }
        let text = start.get(..start.len() - self.rest.len()).unwrap_or_default().to_owned();
        for _ in 0..=hashes {
            self.advance();
        }
        Some(text)
    }

    /// A character literal (`'x'`, `'\n'`, `'\u{…}'`), or just the quote of a lifetime or a label.
    pub(super) fn character_or_lifetime(&mut self) {
        self.advance();
        let mut ahead = self.rest.chars();
        match (ahead.next(), ahead.next()) {
            (Some('\\'), _) => {
                self.advance();
                self.advance();
                self.take_while(|c| c != '\'' && c != '\n');
                if self.peek() == Some('\'') {
                    self.advance();
                }
            }
            (Some(_), Some('\'')) => {
                self.advance();
                self.advance();
            }
            _ => {}
        }
    }
}
