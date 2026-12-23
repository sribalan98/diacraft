//! A place in the text the parser reads.

#[derive(Clone, Copy, Debug)]
pub(crate) struct Cursor<'a> {
    text: &'a str,
    pub(crate) at: usize,
}

impl<'a> Cursor<'a> {
    pub(crate) fn new(text: &'a str, at: usize) -> Cursor<'a> {
        Cursor { text, at }
    }

    /// The text from the place on.
    pub(crate) fn rest(&self) -> &'a str {
        self.text.get(self.at..).unwrap_or_default()
    }

    /// The text from byte `from` to byte `to`.
    pub(crate) fn between(&self, from: usize, to: usize) -> &'a str {
        self.text.get(from..to).unwrap_or_default()
    }

    pub(crate) fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }

    /// Whether the statement is over: at a line end, at a `;` or at the end of the text.
    pub(crate) fn is_at_end(&self) -> bool {
        matches!(self.peek(), None | Some('\n' | ';'))
    }

    pub(crate) fn is_done(&self) -> bool {
        self.rest().is_empty()
    }

    /// Takes the next `bytes` bytes. → them.
    pub(crate) fn take(&mut self, bytes: usize) -> &'a str {
        let taken = self.rest().get(..bytes).unwrap_or_else(|| self.rest());
        self.at = self.at.saturating_add(taken.len());
        taken
    }

    /// Takes the characters that `is_one` holds for. → them.
    pub(crate) fn take_while(&mut self, is_one: impl Fn(char) -> bool) -> &'a str {
        let rest = self.rest();
        self.take(rest.find(|c| !is_one(c)).unwrap_or(rest.len()))
    }

    /// Takes `word` where it stands next.
    pub(crate) fn eat(&mut self, word: &str) -> bool {
        let is_next = self.rest().starts_with(word);
        if is_next {
            self.at = self.at.saturating_add(word.len());
        }
        is_next
    }

    /// Passes the blanks of the line.
    pub(crate) fn skip_blanks(&mut self) {
        self.take_while(is_blank);
    }

    /// Passes blanks and line ends.
    pub(crate) fn skip_space(&mut self) {
        self.take_while(|c| is_blank(c) || c == '\n');
    }
}

/// The characters between the words of a line.
pub(crate) fn is_blank(c: char) -> bool {
    c == ' ' || c == '\t' || (c.is_whitespace() && c != '\n')
}
