//! The tokens of a paragraph's content, read one token kind at a time.

use diacraft_container::xml_scan::{AttrSpan, tag_attributes};

use super::space::Space;
use super::{Token, drawing_object, element_end, end_tag_after, tag_end, text_chars, zero};
use crate::read::kept::readback::MOST_SPACES;

/// Where the reading of a paragraph's content stands, and the tokens it has made.
pub(super) struct Tokens<'a> {
    content: &'a [u8],
    from: usize,
    text_ns: &'a dyn Fn(&str) -> Option<&'static str>,
    tokens: Vec<Token>,
    structure: bool,
    at: usize,
}

impl<'a> Tokens<'a> {
    pub(super) fn new(bytes: &'a [u8], from: usize, to: usize, text_ns: &'a dyn Fn(&str) -> Option<&'static str>) -> Option<Tokens<'a>> {
        let content = bytes.get(from..to)?;
        Some(Tokens { content, from, text_ns, tokens: Vec::new(), structure: false, at: 0 })
    }

    pub(super) fn run(mut self) -> Option<(Vec<Token>, bool)> {
        while self.at < self.content.len() {
            if self.content.get(self.at) == Some(&b'<') {
                self.tag()?;
            } else {
                self.text()?;
            }
        }
        Some((self.tokens, self.structure))
    }

    /// One start, end or empty tag, dispatched by the token kind its name has in the text namespace.
    fn tag(&mut self) -> Option<()> {
        let at = self.at;
        let close = tag_end(self.content, at)?;
        let tag = std::str::from_utf8(self.content.get(at + 1..close - 1)?).ok()?;
        let closing = tag.starts_with('/');
        let name = tag.trim_start_matches('/').split(|c: char| c.is_whitespace() || c == '/').next().unwrap_or_default();
        let kind = (self.text_ns)(name)?;
        let empty = tag.ends_with('/');
        let next = match (kind, closing) {
            ("span", closing) => self.span(at, close, closing, empty, name),
            (kind, false) if zero::mark_name(kind).is_some() => self.mark(at, close, empty, name),
            (kind, false) if zero::field_name(kind).is_some() => self.field(at, close, empty, name, kind),
            ("tab", false) if empty => self.tab(close),
            ("line-break", false) if empty => self.line_break(close),
            ("", false) if drawing_object(name) => self.drawing(at, close, empty, name),
            ("s", false) if empty => self.spaces(at, close, name),
            _ => None,
        }?;
        self.at = next;
        Some(())
    }

    /// A `text:span` start or end tag, with the style its start names and the end of one written empty.
    fn span(&mut self, at: usize, close: usize, closing: bool, empty: bool, name: &str) -> Option<usize> {
        self.structure = true;
        if closing {
            self.tokens.push(Token::SpanClose { end: self.from + close });
        } else {
            let prefix = name.split_once(':').map_or("", |(p, _)| p);
            let wanted = format!("{prefix}:style-name");
            let mut spans: Vec<AttrSpan> = Vec::new();
            let style = tag_attributes(self.content, at, close, &mut spans).and_then(|_| {
                let found = spans.iter().find(|a| self.content.get(a.name.0..a.name.1) == Some(wanted.as_bytes()))?;
                Some(crate::package::unescape(self.content.get(found.value.0..found.value.1)?))
            });
            self.tokens.push(Token::SpanOpen { style, at: self.from + at });
            if empty {
                self.tokens.push(Token::SpanClose { end: self.from + close });
            }
        }
        Some(close)
    }

    /// A zero-width element, written empty or as the start tag with its end tag at once.
    fn mark(&mut self, at: usize, close: usize, empty: bool, name: &str) -> Option<usize> {
        // No content: written empty, or as the start tag with its end tag at once.
        let end = if empty { close } else { end_tag_after(self.content, close, name)? };
        self.structure = true;
        self.tokens.push(Token::Mark { bytes: (self.from + at, self.from + end) });
        Some(end)
    }

    /// A field, with the characters it shows and no element inside it.
    fn field(&mut self, at: usize, close: usize, empty: bool, name: &str, kind: &'static str) -> Option<usize> {
        // The characters it shows, and no element inside it.
        let (chars, end) = if empty {
            (Vec::new(), close)
        } else {
            let lt = self.content.get(close..)?.iter().position(|b| *b == b'<')? + close;
            let end = end_tag_after(self.content, lt, name)?;
            (text_chars(self.content.get(close..lt)?)?.0, end)
        };
        self.structure = true;
        self.tokens.push(Token::Field { bytes: (self.from + at, self.from + end), chars, kind });
        Some(end)
    }

    /// A tab written empty.
    fn tab(&mut self, close: usize) -> Option<usize> {
        self.tokens.push(Token::Element(Space::Tab));
        Some(close)
    }

    /// A line break written empty.
    fn line_break(&mut self, close: usize) -> Option<usize> {
        self.tokens.push(Token::Element(Space::LineBreak));
        Some(close)
    }

    /// A drawing object: zero-width, as a mark is, and whole, its own content and all.
    fn drawing(&mut self, at: usize, close: usize, empty: bool, name: &str) -> Option<usize> {
        let end = if empty { close } else { element_end(self.content, close, name)? };
        self.structure = true;
        self.tokens.push(Token::Mark { bytes: (self.from + at, self.from + end) });
        Some(end)
    }

    /// A counted run of spaces, its count clamped to 1 to the reader's bound, as the reader clamps it; no string is made of it here.
    fn spaces(&mut self, at: usize, close: usize, name: &str) -> Option<usize> {
        // The count is clamped to 1 to the reader's bound, as the reader clamps it; no string is made of it here.
        // The attribute is found by the parser of start tags, in either quote and with the references of its value resolved.
        let prefix = name.split_once(':').map_or("", |(p, _)| p);
        let wanted = format!("{prefix}:c");
        let mut spans: Vec<AttrSpan> = Vec::new();
        let count = tag_attributes(self.content, at, close, &mut spans)
            .and_then(|_| {
                let found = spans.iter().find(|a| self.content.get(a.name.0..a.name.1) == Some(wanted.as_bytes()))?;
                let value = crate::package::unescape(self.content.get(found.value.0..found.value.1)?);
                crate::read::values::units::integer(&value)
            })
            .unwrap_or(1);
        self.tokens.push(Token::Element(Space::Spaces(usize::try_from(count.clamp(1, MOST_SPACES)).unwrap_or(1))));
        Some(close)
    }

    /// Raw text up to the next tag.
    fn text(&mut self) -> Option<()> {
        let at = self.at;
        let end = self.content.get(at..)?.iter().position(|b| *b == b'<').map_or(self.content.len(), |p| at + p);
        let (chars, reference) = text_chars(self.content.get(at..end)?)?;
        self.tokens.push(Token::Text { span: (self.from + at, self.from + end), chars, reference });
        self.at = end;
        Some(())
    }
}
