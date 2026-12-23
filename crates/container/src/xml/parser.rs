//! The XML parser of one document: its limits and options, the depth and the items counted so far.

mod events;

use std::borrow::Cow;

use quick_xml::events::{BytesStart, Event};

use crate::limits::{XML_DEPTH_CEILING, XmlLimits};

use super::{El, Encoding, Node, ParseOptions, XmlError, malformed};

/// The longest entity or character reference this reader looks for the end of: `&#x10FFFF;` is 11 bytes. A `&` with no `;` within
/// this many bytes is not a reference, and the search never runs on.
const MAX_REFERENCE_BYTES: usize = 64;

pub(super) struct Parser<'t> {
    pub(super) limits: XmlLimits,
    options: ParseOptions,
    /// An accepted DOCTYPE was read: a second one is refused.
    doctype_seen: bool,
    max_depth: usize,
    /// The items of the tree being made (of the child being made, in a stream), against `limits.max_nodes`.
    pub(super) nodes: usize,
    /// The items of the whole document so far, against `max_total`: a tree's own count, and the sum of the children of a stream.
    total: usize,
    pub(super) max_total: usize,
    stack: Vec<El>,
    root: Option<El>,
    /// The events read: added to the caller's [`Work`] when the parse is done, whether it read or was refused.
    pub(super) events: u64,
    text: &'t str,
    encoding: Encoding,
    /// The bytes of a byte order mark that stand before the text, counted in the place of the part.
    mark: usize,
    pub(super) reader: quick_xml::Reader<&'t [u8]>,
    /// True once anything but blanks has been seen before the root: an XML declaration may only come first.
    prolog_content: bool,
    /// A stream: the children of the root are given one at a time ([`Pull`]) and are not kept in it.
    pub(super) stream: bool,
    /// A child of the root that is complete, and has not been given yet.
    ready: Option<El>,
    /// The items of the child of a stream that was last given.
    pub(super) last_child_nodes: usize,
    /// The last node under the root of a stream was a run of text: the text that follows it is the same run, and is not another item.
    root_text: bool,
}

impl<'t> Parser<'t> {
    pub(super) fn new(text: &'t str, encoding: Encoding, mark: usize, limits: &XmlLimits, options: ParseOptions) -> Parser<'t> {
        let mut reader = quick_xml::Reader::from_str(text);
        let config = reader.config_mut();
        config.trim_text(false);
        config.expand_empty_elements = false;
        config.check_end_names = true;
        config.allow_unmatched_ends = false;
        config.allow_dangling_amp = false;
        // XML 1.0 section 2.5: `--` may not appear inside a comment, and a comment may not end in `-`.
        config.check_comments = true;
        Parser {
            limits: limits.clone(),
            options,
            doctype_seen: false,
            max_depth: limits.max_depth.min(XML_DEPTH_CEILING),
            nodes: 0,
            total: 0,
            max_total: usize::MAX,
            stack: Vec::new(),
            root: None,
            events: 0,
            text,
            encoding,
            mark,
            reader,
            prolog_content: false,
            stream: false,
            ready: None,
            last_child_nodes: 0,
            root_text: false,
        }
    }

    /// Counts `n` more items against the limit of the tree and the limit of the document.
    fn count(&mut self, n: usize) -> Result<(), XmlError> {
        self.nodes = self.nodes.saturating_add(n);
        if self.nodes > self.limits.max_nodes {
            return Err(XmlError::TooManyNodes { limit: self.limits.max_nodes });
        }
        self.total = self.total.saturating_add(n);
        if self.total > self.max_total { Err(XmlError::TooManyNodes { limit: self.max_total }) } else { Ok(()) }
    }

    /// Counts `n` items of the document that a stream reads and does not keep (a text, a comment or an instruction of the root): they count toward the document's
    /// limit and not toward the child that follows.
    fn count_dropped(&mut self, n: usize) -> Result<(), XmlError> {
        self.total = self.total.saturating_add(n);
        if self.total > self.max_total { Err(XmlError::TooManyNodes { limit: self.max_total }) } else { Ok(()) }
    }

    /// Whether a declaration of `declared` is `US-ASCII` that the caller asked to have read ([`ParseOptions::allow_us_ascii`]) and that the text is: UTF-8 with no byte at or
    /// above 0x80. The scan is one pass over the text, and is made only for a declaration of that name.
    fn read_as_us_ascii(&self, declared: &str) -> bool {
        self.options.allow_us_ascii && self.encoding == Encoding::Utf8 && declared.trim().eq_ignore_ascii_case("us-ascii") && self.text.is_ascii()
    }

    /// Whether the node being read is directly under the root of a stream, where nothing is kept.
    fn under_stream_root(&self) -> bool {
        self.stream && self.stack.len() == 1
    }

    /// Reads the whole document into a tree.
    pub(super) fn run(&mut self) -> Result<El, XmlError> {
        while !self.step()? {}
        self.close()
    }

    /// The end of the part: the text and the byte order mark before it.
    fn end(&self) -> usize {
        self.text.len().saturating_add(self.mark)
    }

    /// The end of the document: nothing is open, and there was a root.
    fn close(&mut self) -> Result<El, XmlError> {
        if let Some(open) = self.stack.last() {
            return Err(malformed(self.end(), format!("the element <{}> is never closed", open.name)));
        }
        self.root.take().ok_or_else(|| malformed(self.end(), "no root element"))
    }

    /// Reads one event, its error with its place in the part.
    fn step(&mut self) -> Result<bool, XmlError> {
        let mark = self.mark;
        self.read_one().map_err(|e| e.moved(mark))
    }

    /// Reads one event. Gives `true` at the end of the document.
    fn read_one(&mut self) -> Result<bool, XmlError> {
        let text = self.text;
        let offset = usize::try_from(self.reader.buffer_position()).unwrap_or(usize::MAX);
        self.events = self.events.saturating_add(1);
        let event = match self.reader.read_event() {
            Ok(event) => event,
            Err(e) => return Err(self.read_error(text, offset, &e)),
        };
        let in_prolog = self.stack.is_empty() && self.root.is_none();
        match event {
            Event::Decl(decl) => self.declaration(decl, offset, in_prolog)?,
            Event::DocType(doctype) => self.doctype(doctype, offset, in_prolog)?,
            Event::Start(tag) => {
                self.open(&tag, offset)?;
            }
            Event::Empty(tag) => {
                let el = self.element(&tag, offset)?;
                self.attach(el);
            }
            Event::End(_) => match self.stack.pop() {
                Some(el) => self.attach(el),
                None => return Err(malformed(offset, "an end tag with nothing open")),
            },
            event @ (Event::Text(_) | Event::GeneralRef(_) | Event::CData(_)) => self.character_data(event, offset)?,
            event @ (Event::Comment(_) | Event::PI(_)) => self.comment_or_instruction(event, offset, in_prolog)?,
            Event::Eof => return Ok(true),
        }
        Ok(false)
    }

    // ------------------------------------------------------------------------------------------------------------ a stream

    /// The root's start tag of a stream, read: its name and attributes, with no children. A root that is empty (`<a/>`) is the whole document up to its end.
    pub(super) fn root_head(&mut self) -> Result<El, XmlError> {
        loop {
            if let Some(head) = self.stack.first().or(self.root.as_ref()) {
                let head = El { name: head.name.clone(), attrs: head.attrs.clone(), children: Vec::new() };
                // What the root itself cost is the document's, and the first child starts its own count.
                self.nodes = 0;
                return Ok(head);
            }
            if self.step()? {
                return Err(malformed(self.end(), "no root element"));
            }
        }
    }

    /// The next child element of the root of a stream, whole, or `None` when the root ends. A text, a comment or an instruction directly under the root is read and
    /// let go. The child is counted against the limit of one tree; every item against the limit of the document.
    pub(super) fn next_child(&mut self) -> Result<Option<El>, XmlError> {
        loop {
            if let Some(child) = self.ready.take() {
                self.last_child_nodes = self.nodes;
                self.nodes = 0;
                return Ok(Some(child));
            }
            if self.stack.is_empty() && self.root.is_some() {
                return Ok(None);
            }
            if self.step()? {
                return match self.stack.last() {
                    Some(open) => Err(malformed(self.end(), format!("the element <{}> is never closed", open.name))),
                    None => Ok(None),
                };
            }
        }
    }

    /// Reads to the end of the document, and refuses what follows the root as a tree would: a second root, text, an end tag. The children not yet given are read and
    /// let go.
    pub(super) fn finish(&mut self) -> Result<(), XmlError> {
        while self.next_child()?.is_some() {}
        while !self.step()? {}
        self.close().map(drop)
    }

    // ------------------------------------------------------------------------------------------------------------ what a parse of a tree and a stream share

    /// What a failed read was. A DTD that is itself broken is still a DTD: the refusal is named, not the breakage.
    fn read_error(&self, text: &str, offset: usize, error: &quick_xml::errors::Error) -> XmlError {
        let at = text.get(offset..).unwrap_or("").trim_start();
        if self.root.is_none() && self.stack.is_empty() && (at.starts_with("<!DOCTYPE") || at.starts_with("<!ENTITY")) {
            return XmlError::EntityRefused { offset, what: "a DTD".to_owned() };
        }
        malformed(offset, error.to_string())
    }

    /// Text, or a reference's text, in the document. Blanks are all that may stand outside the root.
    ///
    /// The text arrives as it will be kept when it is the first of its run (`Cow::Owned` is moved into the tree, and only a borrowed one is copied, once).
    fn text(&mut self, s: Cow<'_, str>, offset: usize, from_reference: bool) -> Result<(), XmlError> {
        if self.stack.is_empty() {
            return if !from_reference && is_blank(&s) { Ok(()) } else { Err(malformed(offset, "text outside the root element")) };
        }
        if s.is_empty() {
            return Ok(());
        }
        if self.under_stream_root() {
            if !self.root_text {
                self.count_dropped(1)?;
            }
            self.root_text = true;
            return Ok(());
        }
        let extend = matches!(self.stack.last().and_then(|el| el.children.last()), Some(Node::Text(_)));
        if !extend {
            self.count(1)?;
        }
        if let Some(parent) = self.stack.last_mut() {
            match parent.children.last_mut() {
                Some(Node::Text(t)) => t.push_str(&s),
                _ => push_tight(&mut parent.children, Node::Text(s.into_owned())),
            }
        }
        Ok(())
    }

    /// A child that is not an element or text: CDATA, a comment, an instruction. Only inside the root.
    fn leaf(&mut self, node: Node, offset: usize) -> Result<(), XmlError> {
        if self.stack.is_empty() {
            return if matches!(node, Node::CData(_)) { Err(malformed(offset, "CDATA outside the root element")) } else { Ok(()) };
        }
        if self.under_stream_root() {
            self.root_text = false;
            return self.count_dropped(1);
        }
        self.count(1)?;
        if let Some(parent) = self.stack.last_mut() {
            push_tight(&mut parent.children, node);
        }
        Ok(())
    }

    fn open(&mut self, tag: &BytesStart<'_>, offset: usize) -> Result<(), XmlError> {
        let el = self.element(tag, offset)?;
        self.stack.push(el);
        Ok(())
    }

    /// A finished element goes to its parent, or is the root. In a stream a child of the root is held to be given, and is not put in the root.
    fn attach(&mut self, mut el: El) {
        // The children grow from room for four by an eighth ([`push_tight`]), so an element with one child holds room for three more of 80 bytes each: what it
        // holds beyond what it needs is given back when the element is done (when it is two or more entries, which is nearly all of the waste).
        if el.children.capacity() >= el.children.len().saturating_add(2) {
            el.children.shrink_to_fit();
        }
        if self.under_stream_root() {
            self.root_text = false;
            self.ready = Some(el);
            return;
        }
        match self.stack.last_mut() {
            Some(parent) => push_tight(&mut parent.children, Node::El(el)),
            None => self.root = Some(el),
        }
    }

    /// An element from its tag: refused if it is too deep, a second root, or too much; its attributes read.
    fn element(&mut self, tag: &BytesStart<'_>, offset: usize) -> Result<El, XmlError> {
        if self.stack.is_empty() && self.root.is_some() {
            return Err(malformed(offset, "more than one root element"));
        }
        if self.stack.len() >= self.max_depth {
            return Err(XmlError::TooDeep { limit: self.max_depth });
        }
        self.count(1)?;
        let name = tag.name().into_inner().to_owned();
        if !is_name(&name) {
            return Err(malformed(offset, "an element name that is not an XML name"));
        }
        if !attributes_are_separated(tag.attributes_raw().as_bytes()) {
            return Err(malformed(offset, "attributes that are not separated by white space"));
        }
        // The room the attributes need, counted before they are read (the list is made once, to its size: a list that grows holds the old and the new at the
        // moment it moves, and an element of a million attributes was 195 bytes an item at the peak), and no more than the items the tree may still take.
        let room = self.limits.max_nodes.saturating_sub(self.nodes);
        let mut attrs = Vec::with_capacity(attribute_count(tag.attributes_raw().as_bytes()).min(room));
        for attribute in tag.attributes() {
            let attribute = attribute.map_err(|e| malformed(offset, e.to_string()))?;
            let key = attribute.key.into_inner();
            let raw = attribute.value.as_ref();
            if key.len() > self.limits.max_attr_bytes || raw.len() > self.limits.max_attr_bytes {
                return Err(XmlError::AttributeTooLarge { limit: self.limits.max_attr_bytes });
            }
            self.count(1)?;
            if !is_name(key) {
                return Err(malformed(offset, "an attribute name that is not an XML name"));
            }
            attrs.push((key.to_owned(), attribute_value(raw, offset)?));
        }
        Ok(El { name, attrs, children: Vec::new() })
    }
}

/// Whether the content of a DOCTYPE (what stands between `<!DOCTYPE` and its `>`) is a name and an external id and nothing else (XML 1.0,
/// productions 28 and 75): `name SYSTEM "literal"` or `name PUBLIC "pubid" "literal"`, either quote, white space between, and no internal
/// subset. Anything else, a bare name included, is not.
pub(crate) fn external_id_only(content: &str) -> bool {
    let is_space = |c: char| matches!(c, ' ' | '\t' | '\r' | '\n');
    // A literal in either quote, with no such quote inside it; gives its text and what follows it.
    fn literal(s: &str) -> Option<(&str, &str)> {
        let quote = s.chars().next().filter(|q| *q == '"' || *q == '\'')?;
        let body = s.get(1..)?;
        let end = body.find(quote)?;
        Some((body.get(..end)?, body.get(end + 1..)?))
    }
    let pubid_char = |c: char| c.is_ascii_alphanumeric() || matches!(c, ' ' | '\r' | '\n') || "-'()+,./:=?;!*#@$_%".contains(c);
    let rest = content.trim_start_matches(is_space);
    let Some(name_end) = rest.find(is_space) else { return false };
    let (name, rest) = rest.split_at(name_end);
    let rest = rest.trim_start_matches(is_space);
    let after = if let Some(system) = rest.strip_prefix("SYSTEM") {
        if !system.starts_with(is_space) {
            return false;
        }
        literal(system.trim_start_matches(is_space)).map(|(_, after)| after)
    } else if let Some(public) = rest.strip_prefix("PUBLIC") {
        if !public.starts_with(is_space) {
            return false;
        }
        match literal(public.trim_start_matches(is_space)) {
            Some((pubid, after)) if pubid.chars().all(pubid_char) && after.starts_with(is_space) => {
                literal(after.trim_start_matches(is_space)).map(|(_, after)| after)
            }
            _ => None,
        }
    } else {
        None
    };
    is_name(name) && after.is_some_and(|after| after.chars().all(is_space))
}

/// Whether a declared encoding is the one the bytes were in.
fn encoding_matches(declared: &str, actual: Encoding) -> bool {
    let declared = declared.trim().to_ascii_lowercase();
    match actual {
        Encoding::Utf8 => declared == "utf-8",
        Encoding::Utf16 => matches!(declared.as_str(), "utf-16" | "utf-16le" | "utf-16be"),
    }
}

/// XML 1.0 `Char`: what may appear in a document at all.
pub fn xml_char(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\r' | ' '..='\u{D7FF}' | '\u{E000}'..='\u{FFFD}' | '\u{10000}'..='\u{10FFFF}')
}

fn name_start_char(c: char) -> bool {
    matches!(c, ':' | 'A'..='Z' | '_' | 'a'..='z' | '\u{C0}'..='\u{D6}' | '\u{D8}'..='\u{F6}' | '\u{F8}'..='\u{2FF}' | '\u{370}'..='\u{37D}'
        | '\u{37F}'..='\u{1FFF}' | '\u{200C}'..='\u{200D}' | '\u{2070}'..='\u{218F}' | '\u{2C00}'..='\u{2FEF}' | '\u{3001}'..='\u{D7FF}'
        | '\u{F900}'..='\u{FDCF}' | '\u{FDF0}'..='\u{FFFD}' | '\u{10000}'..='\u{EFFFF}')
}

fn name_char(c: char) -> bool {
    name_start_char(c) || matches!(c, '-' | '.' | '0'..='9' | '\u{B7}' | '\u{300}'..='\u{36F}' | '\u{203F}'..='\u{2040}')
}

/// XML 1.0 `Name`: an element or attribute name, and the target of a processing instruction. What the writer takes as one: a caller that keeps a name it was
/// given (a processing instruction's target) asks it before it keeps one that no writer could write.
pub fn is_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(name_start_char) && chars.all(name_char)
}

/// A literal CR LF or lone CR in a document reads as LF (XML 1.0 section 2.11). A reference to CR is not literal and is not
/// passed through here.
///
/// **One pass, into a string of the size it ends with**: `str::replace` twice made two strings, each grown from nothing by doubling, so that the text of
/// a large part, which has line breaks as a rule, was held two or three times for a moment and the memory was counted by nobody. A text with no CR is not copied.
fn line_ends(s: &str) -> Cow<'_, str> {
    if !s.contains('\r') {
        return Cow::Borrowed(s);
    }
    // A CR LF is one byte less in the result, a lone CR as many bytes as it was.
    let mut out = String::with_capacity(s.len().saturating_sub(s.matches("\r\n").count()));
    let mut rest = s;
    while let Some((head, tail)) = rest.split_once('\r') {
        out.push_str(head);
        out.push('\n');
        rest = tail.strip_prefix('\n').unwrap_or(tail);
    }
    out.push_str(rest);
    Cow::Owned(out)
}

/// XML 1.0 section 2.2: every character of the document must be a `Char`. A literal control character, NUL, or U+FFFE is not
/// well-formed, in text, in CDATA, in a comment, in an instruction, or in an attribute value.
fn check_chars(s: &str, offset: usize) -> Result<(), XmlError> {
    match super::first_bad_char(s) {
        Some((_, c)) => Err(malformed(offset, format!("the character U+{:04X} is not allowed in XML", u32::from(c)))),
        None => Ok(()),
    }
}

/// Whether the attributes of a start tag, as written after the element name, are each followed by white space or the end of the tag
/// (XML 1.0 section 3.1: `b="1"c="2"` is not well-formed, though a lenient reader takes it). The tag's names and quotes have already
/// been read by the parser, so this looks only at what follows a closing quote, and anything it cannot follow is the parser's to say.
fn attributes_are_separated(raw: &[u8]) -> bool {
    let is_space = |b: u8| matches!(b, b' ' | b'\t' | b'\r' | b'\n');
    let mut i = 0;
    loop {
        while raw.get(i).copied().is_some_and(is_space) {
            i += 1;
        }
        if i >= raw.len() || raw.get(i) == Some(&b'/') {
            return true;
        }
        while raw.get(i).is_some_and(|&b| !is_space(b) && b != b'=') {
            i += 1;
        }
        while raw.get(i).copied().is_some_and(is_space) {
            i += 1;
        }
        if raw.get(i) != Some(&b'=') {
            return true;
        }
        i += 1;
        while raw.get(i).copied().is_some_and(is_space) {
            i += 1;
        }
        let Some(&quote) = raw.get(i).filter(|&&q| q == b'"' || q == b'\'') else { return true };
        let Some(length) = raw.get(i + 1..).and_then(|rest| rest.iter().position(|&b| b == quote)) else { return true };
        i += length + 2;
        if raw.get(i).copied().is_some_and(|b| !is_space(b) && !(b == b'/' && i + 1 == raw.len())) {
            return false;
        }
    }
}

fn is_blank(s: &str) -> bool {
    s.bytes().all(|b| matches!(b, b' ' | b'\t' | b'\r' | b'\n'))
}

/// What a reference stands for.
fn resolve_reference(body: &str, offset: usize) -> Result<Cow<'static, str>, XmlError> {
    if let Some(number) = body.strip_prefix('#') {
        let (digits, radix) = match number.strip_prefix('x') {
            Some(hex) => (hex, 16),
            None => (number, 10),
        };
        if digits.is_empty() || body.len() > MAX_REFERENCE_BYTES || !digits.chars().all(|c| c.is_digit(radix)) {
            return Err(malformed(offset, "a character reference that is not a number"));
        }
        // Leading zeros are legal (`&#0000000065;` is `A`) and do not count toward the length of the number; zero itself is no character.
        let significant = digits.trim_start_matches('0');
        let value = if significant.is_empty() { Some(0) } else { u32::from_str_radix(significant, radix).ok().filter(|_| significant.len() <= 8) };
        let c = value.and_then(char::from_u32).filter(|c| xml_char(*c));
        return match c {
            Some(c) => Ok(Cow::Owned(c.to_string())),
            None => Err(malformed(offset, "a character reference to a character XML does not allow")),
        };
    }
    match body {
        "amp" => Ok(Cow::Borrowed("&")),
        "lt" => Ok(Cow::Borrowed("<")),
        "gt" => Ok(Cow::Borrowed(">")),
        "quot" => Ok(Cow::Borrowed("\"")),
        "apos" => Ok(Cow::Borrowed("'")),
        other => Err(XmlError::EntityRefused { offset, what: format!("a reference to the entity &{};", other.chars().take(32).collect::<String>()) }),
    }
}

/// An attribute value as XML 1.0 section 3.3.3 reads it: references resolved, and each literal line break or tab (a `CR LF` is one
/// break) a space. `raw` is as written, between the quotes.
fn attribute_value(raw: &str, offset: usize) -> Result<String, XmlError> {
    check_chars(raw, offset)?;
    let bytes = raw.as_bytes();
    let mut out = String::with_capacity(raw.len());
    let mut run = 0; // the start of the text not yet copied
    let mut i = 0;
    while let Some(&b) = bytes.get(i) {
        if !matches!(b, b'&' | b'<' | b'\r' | b'\n' | b'\t') {
            i += 1;
            continue;
        }
        out.push_str(raw.get(run..i).ok_or_else(|| malformed(offset, "a split character"))?);
        match b {
            b'<' => return Err(malformed(offset, "`<` in an attribute value")),
            b'&' => {
                let rest = bytes.get(i + 1..).unwrap_or_default();
                let end = rest
                    .iter()
                    .take(MAX_REFERENCE_BYTES + 1)
                    .position(|c| *c == b';')
                    .ok_or_else(|| malformed(offset, "`&` that does not start a reference"))?;
                let body = raw.get(i + 1..i + 1 + end).ok_or_else(|| malformed(offset, "a split character"))?;
                out.push_str(&resolve_reference(body, offset)?);
                i += end + 2;
            }
            b'\r' if bytes.get(i + 1) == Some(&b'\n') => {
                out.push(' ');
                i += 2;
            }
            _ => {
                out.push(' ');
                i += 1;
            }
        }
        run = i;
    }
    out.push_str(raw.get(run..).ok_or_else(|| malformed(offset, "a split character"))?);
    Ok(out)
}

/// Pushes onto a list that grows by an eighth and not by doubling: a list that doubles holds up to twice what it needs while it is made (a part of four million
/// siblings made a list of eight million places, 640 MiB, to hold 336 MiB), and the peak of a parse is what a process must have. The room it makes is at least four
/// places, so a small list is as it was, and the growth is `reserve_exact`, which the allocator makes by moving pages where the list is large and by copying
/// where it is small.
fn push_tight<T>(list: &mut Vec<T>, item: T) {
    if list.len() == list.capacity() {
        list.reserve_exact((list.len() / 8).max(4));
    }
    list.push(item);
}

/// How many attributes the raw text of a tag's attributes holds, by a scan of its quotes and not a parse of it: each is a name, an `=`, and a value between quotes of
/// one kind (the other kind may be in the value, and so may an `=`). This is the room the list of attributes is made with, and a count that is wrong is a list that is
/// too small or too large and never a wrong tree (the attributes are then read by the parser, which refuses what is not one); the scan is the speed of a search for a
/// byte, where the count of the parser's own iterator was a second parse of the tag.
fn attribute_count(raw: &[u8]) -> usize {
    let (mut n, mut i) = (0usize, 0usize);
    while let Some(rest) = raw.get(i..) {
        let Some(eq) = rest.iter().position(|&b| b == b'=') else { break };
        i = i.saturating_add(eq).saturating_add(1);
        while raw.get(i).is_some_and(u8::is_ascii_whitespace) {
            i += 1;
        }
        let Some(&quote) = raw.get(i) else { break };
        if quote != b'"' && quote != b'\'' {
            break;
        }
        let Some(inside) = raw.get(i + 1..) else { break };
        let Some(end) = inside.iter().position(|&b| b == quote) else { break };
        i = i.saturating_add(end).saturating_add(2);
        n += 1;
    }
    n
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/container/src/xml/parser/tests.rs"]
mod tests;
