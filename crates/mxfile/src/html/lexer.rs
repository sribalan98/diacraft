//! The tokenizer of an HTML label: tags, ends of tags and text (S-R25).
//!
//! Adapted from WordCraft's `lexer.rs`; `docs/provenance.md` says what was kept and what changed. A token **borrows** the label: text, names and values are
//! slices of it, and a value's references are decoded only when a reader asks. Nothing is indexed: `.get()` is used on positions that are always on an ASCII byte.
//!
//! **Linear.** Every method moves `pos` forward, and each byte is passed over once: a search for a byte that is not there moves `pos` to the end of the label,
//! never back to try again. So a tag with no `>` before the end is dropped with the rest of the label (HTML's end of file in a tag), and a hundred thousand
//! unclosed `<script` cost one walk to the end.

mod tag;

pub(super) use tag::Tag;

/// A token of the label.
#[derive(Debug)]
pub(super) enum Tok<'a> {
    /// Text up to the next `<`, as written (its references are not decoded).
    Text(&'a str),
    /// A start tag, which [`Lexer::tag`] gives.
    Start,
    /// An end tag's name, as written.
    End(&'a str),
    /// A comment, a declaration, an instruction, an end tag with no name, or a tag with no `>`: nothing.
    Skip,
}

/// The tokenizer: the label, how far it has been read, and the start tag it last gave.
pub(super) struct Lexer<'a> {
    s: &'a str,
    pos: usize,
    tag: Tag<'a>,
}

impl<'a> Lexer<'a> {
    pub(super) fn new(s: &'a str) -> Lexer<'a> {
        Lexer { s, pos: 0, tag: Tag::empty() }
    }

    /// What has not been read yet.
    pub(super) fn rest(&self) -> &'a str {
        self.s.get(self.pos..).unwrap_or("")
    }

    /// The start tag that the last [`Tok::Start`] was.
    pub(super) fn tag(&self) -> &Tag<'a> {
        &self.tag
    }

    fn bytes(&self) -> &'a [u8] {
        self.s.as_bytes()
    }

    /// The text from `a` to `b`: both are always on an ASCII byte or at an end, so this is never `None`; empty if it were.
    fn slice(&self, a: usize, b: usize) -> &'a str {
        self.s.get(a..b).unwrap_or("")
    }

    /// The first `needle` at or after `from`.
    fn find_byte(&self, from: usize, needle: u8) -> Option<usize> {
        let k = self.bytes().get(from..)?.iter().position(|b| *b == needle)?;
        from.checked_add(k)
    }

    /// Moves past the next `needle`, or to the end when there is none.
    fn skip_past_byte(&mut self, needle: u8) {
        self.pos = match self.find_byte(self.pos, needle) {
            Some(k) => k.saturating_add(1),
            None => self.bytes().len(),
        };
    }

    /// Moves to the end of the label: what a tag, a quote or a comment with no end takes.
    fn drop_rest(&mut self) -> Tok<'a> {
        self.pos = self.bytes().len();
        Tok::Skip
    }

    /// The next token, or `None` at the end of the label.
    pub(super) fn next(&mut self) -> Option<Tok<'a>> {
        let bytes = self.bytes();
        let first = *bytes.get(self.pos)?;
        if first != b'<' {
            let end = self.find_byte(self.pos, b'<').unwrap_or(bytes.len());
            let text = self.slice(self.pos, end);
            self.pos = end;
            return Some(Tok::Text(text));
        }
        let after = self.pos.saturating_add(1);
        Some(match bytes.get(after) {
            Some(b'!') => self.declaration(),
            Some(b'?') => {
                self.skip_past_byte(b'>');
                Tok::Skip
            }
            Some(b'/') => self.end_tag(),
            Some(c) if c.is_ascii_alphabetic() => self.start_tag(),
            // A `<` that starts nothing is a character.
            _ => {
                let text = self.slice(self.pos, after);
                self.pos = after;
                Tok::Text(text)
            }
        })
    }

    /// `<!--` up to `-->`, or `<!` up to `>`; with no end, up to the end of the label.
    fn declaration(&mut self) -> Tok<'a> {
        let bytes = self.bytes();
        let open = self.pos.saturating_add(4);
        if bytes.get(self.pos..open) != Some(b"<!--") {
            self.skip_past_byte(b'>');
            return Tok::Skip;
        }
        // `<!-->` and `<!--->` are comments with nothing in them.
        if bytes.get(open) == Some(&b'>') {
            self.pos = open.saturating_add(1);
            return Tok::Skip;
        }
        if bytes.get(open..open.saturating_add(2)) == Some(b"->") {
            self.pos = open.saturating_add(2);
            return Tok::Skip;
        }
        let mut from = open;
        while let Some(dash) = self.find_byte(from, b'-') {
            if bytes.get(dash..dash.saturating_add(3)) == Some(b"-->") {
                self.pos = dash.saturating_add(3);
                return Tok::Skip;
            }
            from = dash.saturating_add(1);
        }
        self.drop_rest()
    }

    /// `</name ...>`. A `</` with no name is skipped to the next `>`, a bogus comment as HTML has it.
    fn end_tag(&mut self) -> Tok<'a> {
        let start = self.pos.saturating_add(2);
        let end = run_end(self.bytes(), start, is_name_byte);
        let name = self.slice(start, end);
        match self.find_byte(end, b'>') {
            Some(gt) => {
                self.pos = gt.saturating_add(1);
                if name.is_empty() { Tok::Skip } else { Tok::End(name) }
            }
            None => self.drop_rest(),
        }
    }

    /// `<name attr=value ...>`.
    fn start_tag(&mut self) -> Tok<'a> {
        let bytes = self.bytes();
        let start = self.pos.saturating_add(1);
        let mut i = run_end(bytes, start, is_name_byte);
        self.tag.reset(self.slice(start, i));
        loop {
            i = run_end(bytes, i, is_ws);
            match bytes.get(i) {
                None => return self.drop_rest(),
                Some(b'>') => {
                    i = i.saturating_add(1);
                    break;
                }
                Some(b'/') => {
                    i = i.saturating_add(1);
                    if bytes.get(i) == Some(&b'>') {
                        self.tag.self_close = true;
                        i = i.saturating_add(1);
                        break;
                    }
                    continue;
                }
                _ => {}
            }
            let Some(next) = attribute(self.s, i, &mut self.tag) else { return self.drop_rest() };
            i = next;
        }
        self.pos = i;
        Tok::Start
    }

    /// Moves past the end tag of the raw-text element `name` (`script`, `style`, `iframe`), the content before it taken with it: the first `</name` that ends the name (white
    /// space, `>`, `/` or the end of the label), and then the `>`. With no such end tag, to the end of the label. The search builds no string for the name.
    pub(super) fn skip_raw_text(&mut self, name: &str) {
        let bytes = self.bytes();
        let mut from = self.pos;
        while let Some(lt) = self.find_byte(from, b'<') {
            let name_at = lt.saturating_add(2);
            let name_end = name_at.saturating_add(name.len());
            let is_end = bytes.get(lt.saturating_add(1)) == Some(&b'/')
                && bytes.get(name_at..name_end).is_some_and(|w| w.eq_ignore_ascii_case(name.as_bytes()))
                && bytes.get(name_end).is_none_or(|c| is_ws(*c) || *c == b'>' || *c == b'/');
            if is_end {
                self.pos = name_end;
                self.skip_past_byte(b'>');
                return;
            }
            from = lt.saturating_add(1);
        }
        self.pos = bytes.len();
    }
}

/// HTML's white space: space, tab, line feed, form feed and carriage return.
fn is_ws(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | 0x0C | b'\r')
}

/// A byte of a tag's name: ASCII letters and digits, `:` and `-`.
fn is_name_byte(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b':' || c == b'-'
}

/// The position after the run of bytes from `at` that `keep` accepts.
fn run_end(bytes: &[u8], at: usize, keep: impl Fn(u8) -> bool) -> usize {
    let mut i = at;
    while bytes.get(i).is_some_and(|c| keep(*c)) {
        i = i.saturating_add(1);
    }
    i
}

/// One attribute whose name starts at `at` in `s`, added to `tag`; the position after it, or `None` when a quote is never closed (the tag has no end).
fn attribute<'a>(s: &'a str, at: usize, tag: &mut Tag<'a>) -> Option<usize> {
    let bytes = s.as_bytes();
    let slice = |a: usize, b: usize| s.get(a..b).unwrap_or("");
    let mut i = run_end(bytes, at, |c| !is_ws(c) && !matches!(c, b'=' | b'>' | b'/'));
    let name = slice(at, i);
    if name.is_empty() {
        // A `=` with no name: passed over.
        return Some(i.saturating_add(1));
    }
    i = run_end(bytes, i, is_ws);
    let mut value = "";
    if bytes.get(i) == Some(&b'=') {
        i = run_end(bytes, i.saturating_add(1), is_ws);
        match bytes.get(i) {
            Some(&quote) if quote == b'"' || quote == b'\'' => {
                let from = i.saturating_add(1);
                let end = from.checked_add(bytes.get(from..)?.iter().position(|b| *b == quote)?)?;
                value = slice(from, end);
                i = end.saturating_add(1);
            }
            _ => {
                let end = run_end(bytes, i, |c| !is_ws(c) && c != b'>');
                value = slice(i, end);
                i = end;
            }
        }
    }
    tag.push(name, value);
    Some(i)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/mxfile/src/html/lexer/tests.rs"]
mod tests;
