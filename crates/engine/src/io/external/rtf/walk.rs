//! The walk of a document: where it is, the groups open, and what the document has said of its code page.

use super::super::{Read, text};
use super::Out;
use std::collections::HashSet;

/// The most groups inside one another.
const MAX_DEPTH: usize = 256;

/// The longest control word read: RTF's own limit is 32 letters.
const MAX_WORD: usize = 32;

/// The most digits of a control word's number.
const MAX_DIGITS: usize = 10;

/// The most fonts of another character set that are noted.
const MAX_FONTS: usize = 4_096;

/// The destinations whose text is not the document's.
const DESTINATIONS: [&str; 31] = [
    "annotation",
    "atnauthor",
    "atnid",
    "author",
    "bkmkend",
    "bkmkstart",
    "colortbl",
    "comment",
    "datastore",
    "falt",
    "fldinst",
    "fonttbl",
    "footer",
    "footerf",
    "footerl",
    "footerr",
    "footnote",
    "header",
    "headerf",
    "headerl",
    "headerr",
    "info",
    "listoverridetable",
    "listtable",
    "object",
    "objdata",
    "pict",
    "revtbl",
    "stylesheet",
    "themedata",
    "xmlnstbl",
];

/// What a group carries to the groups inside it.
#[derive(Clone, Copy)]
struct Group {
    skip: bool,
    /// `\ucN`: how many characters after a `\uN` stand in for it.
    fallback: usize,
    /// The font chosen (`\fN`), if any.
    font: Option<i64>,
    /// Inside the font table, where `\fN` names a font and `\fcharsetN` says its character set.
    fonts: bool,
}

/// A control word: its letters and its number.
struct Word<'a> {
    name: &'a str,
    number: Option<i64>,
}

/// The walk of a document: where it is, the groups open, and what the document has said of its code page.
struct Walk<'a> {
    bytes: &'a [u8],
    at: usize,
    out: Out,
    stack: Vec<Group>,
    group: Group,
    /// The characters of a `\uN` fallback still to be passed over.
    passing: usize,
    /// Whether the document's code page is Western European, and the fonts whose character set is not.
    western_page: bool,
    other_fonts: HashSet<i64>,
}

impl<'a> Walk<'a> {
    fn new(bytes: &'a [u8], at: usize) -> Walk<'a> {
        Walk {
            bytes,
            at,
            out: Out { text: String::new(), chars: 0, high: None, unreadable: false },
            stack: Vec::new(),
            group: Group { skip: false, fallback: 1, font: None, fonts: false },
            passing: 0,
            western_page: true,
            other_fonts: HashSet::new(),
        }
    }

    /// Walks to the end of the first group, which is the document: what follows it is not part of it.
    fn run(mut self) -> Result<Option<String>, String> {
        while let Some(&byte) = self.bytes.get(self.at) {
            match byte {
                b'{' => self.open()?,
                b'}' => {
                    if self.close()? {
                        return Ok((!self.out.unreadable).then_some(self.out.text));
                    }
                }
                b'\\' => self.control()?,
                b'\r' | b'\n' | 0 => self.at = self.at.saturating_add(1),
                _ => {
                    self.at = self.at.saturating_add(1);
                    self.byte(byte)?;
                }
            }
        }
        Err(broken())
    }

    fn open(&mut self) -> Result<(), String> {
        if self.stack.len() >= MAX_DEPTH {
            return Err(format!("the rich text nests more than {MAX_DEPTH} groups deep"));
        }
        self.stack.push(self.group);
        self.passing = 0;
        self.at = self.at.saturating_add(1);
        Ok(())
    }

    /// Ends a group → whether it was the document's.
    fn close(&mut self) -> Result<bool, String> {
        self.group = self.stack.pop().ok_or_else(broken)?;
        self.passing = 0;
        self.at = self.at.saturating_add(1);
        Ok(self.stack.is_empty())
    }

    /// Whether one more character of a `\uN` fallback was passed over.
    fn passed(&mut self) -> bool {
        let passing = self.passing > 0;
        self.passing = self.passing.saturating_sub(1);
        passing
    }

    /// A byte of the document's text.
    fn byte(&mut self, byte: u8) -> Result<(), String> {
        if self.passed() || self.group.skip {
            return Ok(());
        }
        if byte.is_ascii() {
            return self.out.character(char::from(byte));
        }
        let other_font = self.group.font.is_some_and(|f| self.other_fonts.contains(&f));
        if self.western_page && !other_font {
            self.out.character(text::windows_1252(byte))
        } else {
            self.out.unreadable = true;
            Ok(())
        }
    }

    /// A control word or a control symbol, from its backslash.
    fn control(&mut self) -> Result<(), String> {
        let next = *self.bytes.get(self.at.saturating_add(1)).ok_or_else(broken)?;
        if next.is_ascii_alphabetic() {
            let (word, end) = word_at(self.bytes, self.at.saturating_add(1));
            self.at = end;
            return self.word(&word);
        }
        self.at = self.at.saturating_add(2);
        self.symbol(next)
    }

    fn word(&mut self, word: &Word<'_>) -> Result<(), String> {
        if word.name == "bin" {
            // Raw bytes follow: passed over, whatever they hold.
            let n = usize::try_from(word.number.unwrap_or(0).max(0)).unwrap_or(usize::MAX);
            self.at = self.at.saturating_add(n).min(self.bytes.len());
            return Ok(());
        }
        if self.passed() {
            return Ok(());
        }
        self.note(word);
        if self.group.skip {
            return Ok(());
        }
        if word.name == "u" {
            let value = word.number.unwrap_or(0);
            let value = if value < 0 { value.saturating_add(65_536) } else { value };
            self.out.unit(u16::try_from(value).unwrap_or(0xFFFD))?;
            self.passing = self.group.fallback;
            return Ok(());
        }
        match symbol(word.name) {
            Some(c) => self.out.character(c),
            None => Ok(()),
        }
    }

    /// Takes in what a word says of destinations, fallbacks, code pages and fonts.
    fn note(&mut self, word: &Word<'_>) {
        if DESTINATIONS.contains(&word.name) {
            self.group.skip = true;
        }
        match word.name {
            "uc" => self.group.fallback = usize::try_from(word.number.unwrap_or(1).clamp(0, 16)).unwrap_or(1),
            "ansicpg" => self.western_page = word.number == Some(1252),
            "fonttbl" => self.group.fonts = true,
            "f" => self.group.font = word.number,
            // The character sets 0 (ANSI) and 1 (the default) are the document's code page.
            "fcharset" if self.group.fonts && !matches!(word.number, Some(0 | 1)) && self.other_fonts.len() < MAX_FONTS => {
                self.other_fonts.extend(self.group.font);
            }
            _ => {}
        }
    }

    fn symbol(&mut self, symbol: u8) -> Result<(), String> {
        if symbol == b'*' {
            self.group.skip = true;
            return Ok(());
        }
        if symbol == b'\'' {
            let value = hex(self.bytes.get(self.at)).zip(hex(self.bytes.get(self.at.saturating_add(1))));
            let (high, low) = value.ok_or_else(broken)?;
            self.at = self.at.saturating_add(2);
            return self.byte(high << 4 | low);
        }
        if self.passed() || self.group.skip {
            return Ok(());
        }
        match symbol {
            b'\\' | b'{' | b'}' => self.out.character(char::from(symbol)),
            b'~' => self.out.character('\u{00A0}'),
            b'_' => self.out.character('\u{2011}'),
            b'\r' | b'\n' => self.out.character('\n'),
            _ => Ok(()),
        }
    }
}

/// The characters a control word stands for.
fn symbol(word: &str) -> Option<char> {
    Some(match word {
        "par" | "line" | "sect" | "page" | "row" => '\n',
        "tab" | "cell" => '\t',
        "emdash" => '\u{2014}',
        "endash" => '\u{2013}',
        "lquote" => '\u{2018}',
        "rquote" => '\u{2019}',
        "ldblquote" => '\u{201C}',
        "rdblquote" => '\u{201D}',
        "bullet" => '\u{2022}',
        "emspace" => '\u{2003}',
        "enspace" => '\u{2002}',
        "qmspace" => '\u{2005}',
        _ => return None,
    })
}

/// The word that starts at `from` (the byte after the backslash) and the byte after it and its space.
fn word_at(bytes: &[u8], from: usize) -> (Word<'_>, usize) {
    let len = bytes.get(from..).unwrap_or_default().iter().take(MAX_WORD).take_while(|b| b.is_ascii_alphabetic()).count();
    let name = std::str::from_utf8(bytes.get(from..from.saturating_add(len)).unwrap_or_default()).unwrap_or_default();
    let mut end = from.saturating_add(len);
    let negative = bytes.get(end) == Some(&b'-');
    let digits_from = end.saturating_add(usize::from(negative));
    let digits = bytes.get(digits_from..).unwrap_or_default().iter().take(MAX_DIGITS).take_while(|b| b.is_ascii_digit()).count();
    let number = (digits > 0).then(|| {
        let digits = bytes.get(digits_from..digits_from.saturating_add(digits)).unwrap_or_default();
        let value = std::str::from_utf8(digits).ok().and_then(|d| d.parse::<i64>().ok()).unwrap_or(0);
        if negative { -value } else { value }
    });
    if digits > 0 {
        end = digits_from.saturating_add(digits);
    }
    if bytes.get(end) == Some(&b' ') {
        end = end.saturating_add(1);
    }
    (Word { name, number }, end)
}

fn hex(byte: Option<&u8>) -> Option<u8> {
    byte.and_then(|b| char::from(*b).to_digit(16)).and_then(|d| u8::try_from(d).ok())
}

fn broken() -> String {
    "the rich text on the clipboard is broken".to_owned()
}

pub(in crate::io::external) fn read(bytes: &[u8]) -> Result<Read, String> {
    match plain(bytes)? {
        Some(words) => text::pasted(&words),
        None => Ok(Read::Nothing(Some("the rich text is in a code page this build does not read".to_owned()))),
    }
}

/// The text of the RTF document in `bytes`; `None` when a part of it is in a code page this does not read.
fn plain(bytes: &[u8]) -> Result<Option<String>, String> {
    let start = bytes.iter().position(|b| !b.is_ascii_whitespace() && !matches!(b, 0xEF | 0xBB | 0xBF)).ok_or_else(broken)?;
    if !bytes.get(start..).is_some_and(|b| b.starts_with(b"{\\rtf")) {
        return Err(broken());
    }
    Walk::new(bytes, start).run()
}
