//! The head of one item read from the masked code: its attributes, visibility, keyword, name and where it ends.

use std::ops::Range;

use super::Kind;
use crate::code::i18n::source::tokens;
use crate::layout::gate;

const UNBALANCED: &str = "the delimiters do not balance";
const UNKNOWN: &str = "an item this scan does not know";
const UNENDED: &str = "an item does not end";

/// What the head of an item says.
#[derive(Debug, Default)]
pub(super) struct Head {
    pub kind: Kind,
    /// The bytes of the item's name.
    pub name: Range<usize>,
    /// The bytes of the type an `impl` block is for.
    pub self_type: Option<Range<usize>>,
    pub trait_impl: bool,
    pub public: bool,
    pub test: bool,
    pub gated: bool,
    pub macro_use: bool,
    /// Past the item's last byte of code.
    pub end: usize,
    /// The byte of the item's keyword.
    pub keyword: usize,
}

/// Why the head of an item does not read, and where.
#[derive(Debug)]
pub(super) struct Fault {
    pub at: usize,
    pub why: &'static str,
}

/// One word or one punctuation byte of the code.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Tok {
    Word(usize, usize),
    Punct(u8, usize),
    End,
}

/// A walk over the masked code.
#[derive(Clone, Copy)]
struct Reader<'a> {
    mask: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn next(&mut self) -> Tok {
        let rest = self.mask.get(self.at..).unwrap_or_default();
        let Some(skip) = rest.iter().position(|b| !b.is_ascii_whitespace()) else {
            self.at = self.mask.len();
            return Tok::End;
        };
        let start = self.at + skip;
        let first = self.mask.get(start).copied().unwrap_or(0);
        if !word_byte(first) {
            self.at = start + 1;
            return Tok::Punct(first, start);
        }
        let len = self.mask.get(start..).unwrap_or_default().iter().take_while(|&&b| word_byte(b)).count();
        self.at = start + len;
        Tok::Word(start, self.at)
    }

    fn peek(&self) -> Tok {
        let mut copy = *self;
        copy.next()
    }

    fn bytes(&self, tok: Tok) -> &'a [u8] {
        match tok {
            Tok::Word(a, b) => self.mask.get(a..b).unwrap_or_default(),
            _ => &[],
        }
    }

    fn peek_is(&self, word: &str) -> bool {
        self.bytes(self.peek()) == word.as_bytes()
    }

    fn peek_punct(&self) -> Option<u8> {
        match self.peek() {
            Tok::Punct(b, _) => Some(b),
            _ => None,
        }
    }

    fn fault(&self, why: &'static str) -> Fault {
        Fault { at: self.at.min(self.mask.len().saturating_sub(1)), why }
    }

    /// Reads a word, or fails.
    fn word(&mut self) -> Result<Range<usize>, Fault> {
        match self.next() {
            Tok::Word(a, b) => Ok(a..b),
            _ => Err(self.fault(UNKNOWN)),
        }
    }

    /// Moves past the group that the next byte opens.
    fn group(&mut self) -> Result<(), Fault> {
        match self.next() {
            Tok::Punct(b'(' | b'[' | b'{', at) => {
                self.at = group_end(self.mask, at)?;
                Ok(())
            }
            _ => Err(self.fault(UNKNOWN)),
        }
    }
}

fn word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b >= 0x80
}

/// Past the delimiter that closes the one at `open`.
fn group_end(mask: &[u8], open: usize) -> Result<usize, Fault> {
    let mut expected = Vec::new();
    for (i, &b) in mask.iter().enumerate().skip(open) {
        match b {
            b'(' => expected.push(b')'),
            b'[' => expected.push(b']'),
            b'{' => expected.push(b'}'),
            b')' | b']' | b'}' => {
                if expected.pop() != Some(b) {
                    return Err(Fault { at: i, why: UNBALANCED });
                }
                if expected.is_empty() {
                    return Ok(i + 1);
                }
            }
            _ => {}
        }
    }
    Err(Fault { at: open, why: UNBALANCED })
}

/// Past the inner attribute `#![...]` at `at`.
pub(super) fn inner_attribute(mask: &[u8], at: usize) -> Result<usize, Fault> {
    let mut r = Reader { mask, at };
    let (hash, bang) = (r.next(), r.next());
    match (hash, bang, r.next()) {
        (Tok::Punct(b'#', _), Tok::Punct(b'!', _), Tok::Punct(b'[', open)) => group_end(mask, open),
        _ => Err(r.fault(UNKNOWN)),
    }
}

/// What the outer attributes say.
fn attributes(r: &mut Reader, text: &str, head: &mut Head) -> Result<(), Fault> {
    while r.peek_punct() == Some(b'#') {
        r.next();
        let Tok::Punct(b'[', open) = r.next() else { return Err(r.fault("an inner attribute after an item")) };
        let end = group_end(r.mask, open)?;
        let inside = r.mask.get(open + 1..end - 1).unwrap_or_default();
        let source = text.get(open + 1..end - 1).unwrap_or_default();
        attribute(inside, source, head);
        r.at = end;
    }
    Ok(())
}

/// Reads the text between the brackets of one attribute.
fn attribute(inside: &[u8], source: &str, head: &mut Head) {
    let mut r = Reader { mask: inside, at: 0 };
    let first = r.peek();
    if r.bytes(first) == b"cfg" {
        head.gated = true;
        head.test |= gate::of(&tokens(source).0).is_some();
    }
    loop {
        match r.next() {
            Tok::End => break,
            tok => head.macro_use |= r.bytes(tok) == b"macro_use",
        }
    }
}

/// Reads the qualifiers before the keyword; the keyword's bytes, or `None` for an `extern` block.
fn keyword(r: &mut Reader, first: Range<usize>) -> Result<Option<Range<usize>>, Fault> {
    let mut word = first;
    loop {
        let text = r.mask.get(word.clone()).unwrap_or_default();
        let follows = |words: &[&str]| words.iter().any(|w| r.peek_is(w));
        let qualifier = match text {
            b"const" => follows(&["fn", "unsafe", "extern", "async"]),
            b"async" | b"unsafe" | b"safe" => true,
            b"default" => follows(&["fn", "unsafe", "async", "impl", "const"]),
            b"auto" => follows(&["trait"]),
            b"extern" => {
                while r.peek_punct() == Some(b'"') {
                    r.next();
                }
                if r.peek_punct() == Some(b'{') {
                    return Ok(None);
                }
                !r.peek_is("crate")
            }
            _ => false,
        };
        if !qualifier {
            return Ok(Some(word));
        }
        word = r.word()?;
    }
}

/// The item whose attributes or keyword start at `at`.
pub(super) fn item(text: &str, mask: &[u8], at: usize) -> Result<Head, Fault> {
    let mut r = Reader { mask, at };
    let mut head = Head::default();
    attributes(&mut r, text, &mut head)?;
    head.keyword = match r.peek() {
        Tok::Word(a, _) | Tok::Punct(_, a) => a,
        Tok::End => return Err(r.fault(UNENDED)),
    };
    let mut word = match r.next() {
        Tok::Word(a, b) => a..b,
        // A macro call whose path starts with `::`.
        Tok::Punct(b':', _) => return macro_call(&mut r, head, false),
        _ => return Err(r.fault(UNKNOWN)),
    };
    if mask.get(word.clone()) == Some(b"pub".as_slice()) {
        head.public = r.peek_punct() != Some(b'(');
        if !head.public {
            r.group()?;
        }
        word = r.word()?;
    }
    let Some(word) = keyword(&mut r, word)? else {
        head.kind = Kind::Foreign;
        r.group()?;
        head.end = r.at;
        return Ok(head);
    };
    body(&mut r, head, word)
}

/// Reads what follows the keyword `word`.
fn body(r: &mut Reader, mut head: Head, word: Range<usize>) -> Result<Head, Fault> {
    let next_is_word = matches!(r.peek(), Tok::Word(..));
    match r.mask.get(word.clone()).unwrap_or_default() {
        b"mod" => module(r, &mut head)?,
        b"use" => {
            head.kind = Kind::Use;
            let start = r.at;
            head.end = to_semi(r)?;
            head.name = start..head.end - 1;
        }
        b"extern" => {
            head.kind = Kind::Use;
            r.word()?;
            head.name = r.word()?;
            head.end = to_semi(r)?;
        }
        b"const" => named(r, &mut head, Kind::Const, false)?,
        b"static" => {
            if r.peek_is("mut") {
                r.next();
            }
            named(r, &mut head, Kind::Const, false)?;
        }
        b"type" => named(r, &mut head, Kind::Alias, false)?,
        b"struct" | b"enum" | b"trait" => named(r, &mut head, Kind::Type, true)?,
        b"union" if next_is_word => named(r, &mut head, Kind::Type, true)?,
        b"fn" => named(r, &mut head, Kind::Fn, true)?,
        b"impl" => implementation(r, &mut head)?,
        b"macro_rules" if r.peek_punct() == Some(b'!') => {
            head.kind = Kind::MacroRules;
            r.next();
            head.name = r.word()?;
            r.group()?;
            head.end = optional_semi(r);
        }
        _ => {
            r.at = word.start;
            r.next();
            head.keyword = word.start;
            return macro_call(r, head, true);
        }
    }
    Ok(head)
}

fn module(r: &mut Reader, head: &mut Head) -> Result<(), Fault> {
    head.name = r.word()?;
    match r.next() {
        Tok::Punct(b';', at) => {
            head.kind = if head.test { Kind::TestMod } else { Kind::Mod };
            head.end = at + 1;
        }
        Tok::Punct(b'{', at) => {
            head.kind = Kind::InlineMod;
            head.end = group_end(r.mask, at)?;
        }
        _ => return Err(r.fault(UNKNOWN)),
    }
    Ok(())
}

/// Reads the name, then the rest of the item: up to the block when `block`, else up to the semicolon.
fn named(r: &mut Reader, head: &mut Head, kind: Kind, block: bool) -> Result<(), Fault> {
    head.kind = kind;
    head.name = r.word()?;
    head.end = if block { to_block(r)? } else { to_semi(r)? };
    Ok(())
}

/// Past the semicolon that ends the item, with the groups before it skipped.
fn to_semi(r: &mut Reader) -> Result<usize, Fault> {
    loop {
        match r.next() {
            Tok::Punct(b';', at) => return Ok(at + 1),
            Tok::Punct(b'(' | b'[' | b'{', at) => r.at = group_end(r.mask, at)?,
            Tok::Punct(b')' | b']' | b'}', _) => return Err(r.fault(UNBALANCED)),
            Tok::End => return Err(r.fault(UNENDED)),
            _ => {}
        }
    }
}

/// Past the block that ends the item, or past its semicolon when it has none. A brace between angle brackets is a const argument.
fn to_block(r: &mut Reader) -> Result<usize, Fault> {
    let mut angle = 0usize;
    loop {
        match r.next() {
            Tok::Punct(b'{', at) if angle == 0 => return group_end(r.mask, at),
            Tok::Punct(b';', at) if angle == 0 => return Ok(at + 1),
            Tok::Punct(b'(' | b'[' | b'{', at) => r.at = group_end(r.mask, at)?,
            Tok::Punct(b'<', _) => angle += 1,
            // The `>` of `->` and `=>` closes nothing.
            Tok::Punct(b'>', at) if !matches!(at.checked_sub(1).and_then(|i| r.mask.get(i)), Some(b'-' | b'=')) => {
                angle = angle.saturating_sub(1);
            }
            Tok::Punct(b')' | b']' | b'}', _) => return Err(r.fault(UNBALANCED)),
            Tok::End => return Err(r.fault(UNENDED)),
            _ => {}
        }
    }
}

/// Moves past the generics that open with the next `<`.
fn angles(r: &mut Reader) -> Result<(), Fault> {
    let mut angle = 0usize;
    loop {
        match r.next() {
            Tok::Punct(b'<', _) => angle += 1,
            Tok::Punct(b'>', at) if !matches!(at.checked_sub(1).and_then(|i| r.mask.get(i)), Some(b'-' | b'=')) => {
                angle = angle.saturating_sub(1);
                if angle == 0 {
                    return Ok(());
                }
            }
            Tok::Punct(b'(' | b'[' | b'{', at) => r.at = group_end(r.mask, at)?,
            Tok::End => return Err(r.fault(UNENDED)),
            _ => {}
        }
    }
}

/// The reader after the `for` of a trait implementation, when the head that `r` starts has one.
fn after_for<'a>(mut r: Reader<'a>) -> Option<Reader<'a>> {
    let mut angle = 0usize;
    loop {
        match r.next() {
            Tok::End | Tok::Punct(b';', _) => return None,
            Tok::Punct(b'{', _) if angle == 0 => return None,
            Tok::Punct(b'(' | b'[' | b'{', at) => r.at = group_end(r.mask, at).ok()?,
            Tok::Punct(b'<', _) => angle += 1,
            Tok::Punct(b'>', at) if !matches!(at.checked_sub(1).and_then(|i| r.mask.get(i)), Some(b'-' | b'=')) => {
                angle = angle.saturating_sub(1);
            }
            tok => match r.bytes(tok) {
                b"where" if angle == 0 => return None,
                // `for<'a>` is a bound over lifetimes, not the `for` of the implementation.
                b"for" if angle == 0 && r.peek_punct() != Some(b'<') => return Some(r),
                _ => {}
            },
        }
    }
}

/// The last name of the path of a type, past its references and qualifiers.
fn type_name(mut r: Reader) -> Option<Range<usize>> {
    let mut name = loop {
        match r.next() {
            Tok::Punct(b'&' | b'*', _) => {}
            Tok::Punct(b'\'', _) => {
                r.next();
            }
            tok @ Tok::Word(a, b) => match r.bytes(tok) {
                b"mut" | b"dyn" | b"const" => {}
                _ => break a..b,
            },
            _ => return None,
        }
    };
    while r.peek_punct() == Some(b':') {
        r.next();
        r.next();
        match r.next() {
            Tok::Word(a, b) => name = a..b,
            _ => break,
        }
    }
    Some(name)
}

fn implementation(r: &mut Reader, head: &mut Head) -> Result<(), Fault> {
    head.kind = Kind::Impl;
    if r.peek_punct() == Some(b'<') {
        angles(r)?;
    }
    let target = after_for(*r);
    head.trait_impl = target.is_some();
    head.self_type = type_name(target.unwrap_or(*r));
    head.end = to_block(r)?;
    Ok(())
}

/// Past a `;` that may follow a braced macro, else where the group ended.
fn optional_semi(r: &mut Reader) -> usize {
    if r.peek_punct() == Some(b';') {
        r.next();
    }
    r.at
}

/// A macro call: its path, `!`, a name when it has one, and its group.
fn macro_call(r: &mut Reader, mut head: Head, path_read: bool) -> Result<Head, Fault> {
    let start = head.keyword;
    let mut last = start..r.at;
    if !path_read {
        r.next();
        last = r.word()?;
    }
    while r.peek_punct() == Some(b':') {
        r.next();
        r.next();
        last = r.word()?;
    }
    head.name = start..r.at;
    if !matches!(r.next(), Tok::Punct(b'!', _)) {
        return Err(r.fault(UNKNOWN));
    }
    if matches!(r.peek(), Tok::Word(..)) {
        r.next();
    }
    let braced = r.peek_punct() == Some(b'{');
    r.group()?;
    if !braced && r.peek_punct() != Some(b';') {
        return Err(r.fault("a macro call without its semicolon"));
    }
    head.end = optional_semi(r);
    head.kind = if r.mask.get(last) == Some(b"thread_local".as_slice()) { Kind::Const } else { Kind::MacroCall };
    Ok(head)
}
