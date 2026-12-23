//! The lexer of a C source that the language tables are read from: comments and strings left out, directives followed.

use super::State;

pub(super) struct Lexer<'a> {
    pub(super) chars: std::iter::Peekable<std::str::Chars<'a>>,
    pub(super) out: String,
    pub(super) state: State,
    pub(super) line: usize,
    /// Only white space so far on this line of code: a `#` here begins a directive.
    pub(super) at_start: bool,
    /// The directive's last non-space character was a backslash, so it goes on to the next line.
    pub(super) continued: bool,
}

impl Lexer<'_> {
    fn push_blank(&mut self, c: char) {
        self.out.push(if c == '\n' { '\n' } else { ' ' });
    }

    fn code(&mut self, c: char) {
        match (c, self.chars.peek().copied()) {
            ('/', Some('/')) | ('/', Some('*')) => {
                self.state = if self.chars.next() == Some('/') { State::Line } else { State::Block };
                self.out.push_str("  ");
            }
            ('#', _) if self.at_start => {
                self.out.push(' ');
                self.state = State::Directive;
                self.continued = false;
            }
            ('"', _) => {
                self.out.push(c);
                self.state = State::Text;
            }
            ('\'', _) => {
                self.out.push(' ');
                self.state = State::Char;
            }
            _ => {
                self.out.push(c);
                self.at_start = c == '\n' || (self.at_start && c.is_whitespace());
            }
        }
    }

    fn line_comment(&mut self, c: char) {
        self.push_blank(c);
        if c == '\n' {
            self.state = State::Code;
            self.at_start = true;
        }
    }

    fn block_comment(&mut self, c: char) {
        if c == '*' && self.chars.peek() == Some(&'/') {
            self.chars.next();
            self.out.push_str("  ");
            self.state = State::Code;
            self.at_start = false;
        } else {
            self.push_blank(c);
        }
    }

    fn text(&mut self, c: char) -> Result<(), String> {
        if c == '\n' {
            return Err(format!("locmap.cpp: line {}: a string is not closed on its line", self.line));
        }
        self.out.push(c);
        if c == '\\' {
            self.out.extend(self.chars.next());
        } else if c == '"' {
            self.state = State::Code;
            self.at_start = false;
        }
        Ok(())
    }

    fn character(&mut self, c: char) -> Result<(), String> {
        if c == '\n' {
            return Err(format!("locmap.cpp: line {}: a character literal is not closed on its line", self.line));
        }
        self.out.push(' ');
        if c == '\\' {
            if self.chars.next().is_some() {
                self.out.push(' ');
            }
        } else if c == '\'' {
            self.state = State::Code;
            self.at_start = false;
        }
        Ok(())
    }

    fn directive(&mut self, c: char) {
        self.push_blank(c);
        if c == '\n' {
            if !self.continued {
                self.state = State::Code;
                self.at_start = true;
            }
            self.continued = false;
        } else if c == '\\' {
            self.continued = true;
        } else if !c.is_whitespace() {
            self.continued = false;
        }
    }

    pub(super) fn step(&mut self, c: char) -> Result<(), String> {
        match self.state {
            State::Code => self.code(c),
            State::Line => self.line_comment(c),
            State::Block => self.block_comment(c),
            State::Text => self.text(c)?,
            State::Char => self.character(c)?,
            State::Directive => self.directive(c),
        }
        if c == '\n' {
            self.line += 1;
        }
        Ok(())
    }
}
