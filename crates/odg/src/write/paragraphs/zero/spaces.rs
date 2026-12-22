//! The writer of the characters of a paragraph that holds elements, in one pass over its characters in pieces: [`Spaces::text`] for each piece of characters and [`Spaces::field`] for the characters a field element stands for.

use crate::read::kept::readback::MOST_SPACES;

/// What stands just before the next character as the writer writes a paragraph's content (the reader's white space state).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Last {
    /// Nothing that holds a character: white space here is the paragraph's leading space.
    Start,
    /// A character, a tab, a line break.
    Char,
    /// A space, written plain or as `text:s`: a plain one after it would collapse into it.
    Space,
    /// A field's element.
    Field,
}

/// The writer of the characters of a paragraph that holds elements, in one pass over its characters in pieces: [`Spaces::text`] for each piece of characters and
/// [`Spaces::field`] for the characters a field element stands for. A first space is written as itself, a space is written as `text:s` where a plain one would not
/// read back as the one space (R10 item 6), and a row of spaces is written as one `text:s` with `text:c` when it starts with one.
pub(crate) struct Spaces<'a> {
    prefix: &'a str,
    declare: &'a str,
    last: Last,
    /// How many characters were written, and where the spaces at the paragraph's end start.
    at: usize,
    trailing_from: usize,
}

impl<'a> Spaces<'a> {
    /// A writer of the paragraph whose characters are `chars`, its elements under the prefix `prefix` and each carrying `declare`.
    pub(crate) fn new(chars: &str, prefix: &'a str, declare: &'a str) -> Spaces<'a> {
        let (mut total, mut spaces) = (0usize, 0usize);
        for c in chars.chars().rev() {
            total += 1;
            if c == ' ' && total == spaces + 1 {
                spaces += 1;
            }
        }
        Spaces { prefix, declare, last: Last::Start, at: 0, trailing_from: total - spaces }
    }

    fn spaces(&self, n: usize, out: &mut String) {
        let (p, declare) = (self.prefix, self.declare);
        let mut left = n;
        while left > 0 {
            let now = left.min(usize::try_from(MOST_SPACES).unwrap_or(65_536));
            left -= now;
            if now == 1 {
                out.push_str(&format!("<{p}:s{declare}/>"));
            } else {
                out.push_str(&format!("<{p}:s{declare} {p}:c=\"{now}\"/>"));
            }
        }
    }

    /// Writes a piece of characters.
    pub(crate) fn text(&mut self, piece: &str, out: &mut String) {
        let (p, declare) = (self.prefix, self.declare);
        let mut plain = String::new();
        let flush = |plain: &mut String, out: &mut String| {
            out.push_str(&diacraft_container::xml::escape::minimal_text(plain));
            plain.clear();
        };
        let mut it = piece.chars().peekable();
        while let Some(c) = it.next() {
            match c {
                ' ' => {
                    let mut n = 1usize;
                    while it.peek() == Some(&' ') {
                        it.next();
                        n += 1;
                    }
                    let literal = self.at >= self.trailing_from || self.last != Last::Char;
                    self.at += n;
                    self.last = Last::Space;
                    if literal {
                        flush(&mut plain, out);
                        self.spaces(n, out);
                    } else {
                        plain.push(' ');
                        flush(&mut plain, out);
                        self.spaces(n - 1, out);
                    }
                }
                '\t' => {
                    flush(&mut plain, out);
                    out.push_str(&format!("<{p}:tab{declare}/>"));
                    self.at += 1;
                    self.last = Last::Char;
                }
                '\u{2028}' => {
                    flush(&mut plain, out);
                    out.push_str(&format!("<{p}:line-break{declare}/>"));
                    self.at += 1;
                    self.last = Last::Char;
                }
                other => {
                    plain.push(other);
                    self.at += 1;
                    self.last = Last::Char;
                }
            }
        }
        flush(&mut plain, out);
    }

    /// Notes that a field's element was written, standing for `len` characters of the paragraph.
    pub(crate) fn field(&mut self, len: usize) {
        self.at = self.at.saturating_add(len);
        self.last = Last::Field;
    }

    /// Notes that an element was written that shows `len` characters **the last of which is no white space** (the model writer's fields, [`crate::write::model::text_model`]): a space after it
    /// is a space the reader reads, as after a character, and is written plain.
    pub(crate) fn shown(&mut self, len: usize) {
        self.at = self.at.saturating_add(len);
        self.last = Last::Char;
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/paragraphs/zero/spaces/tests.rs"]
mod tests;
