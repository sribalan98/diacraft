//! A bounded XML tree that keeps what a later save needs to write back unchanged: attribute
//! order, prefixes and `xmlns` declarations as ordinary attributes in their place, the white space between elements, text, CDATA,
//! comments and instructions. Values are the strings the file gave: nothing is read as a number. Names are not resolved to
//! namespaces but kept as written (`x:note`), which is how VSDX parts are best read.
//!
//! [`parse_with`] says what a parse refuses and bounds; [`XmlText`] and [`Pull`] read a document of any number of children as a stream,
//! and [`RootWriter`] writes one child by child. The XML declaration and anything before or after the root are not in the tree:
//! [`split_document`] finds the root in the part's bytes, and a save that edits a part patches those bytes. `docs/provenance.md` says
//! what came from DeckCraft's `pptx` crate; the limits and every refusal of hostile input are this crate's.

pub mod escape;
pub mod scan;

mod el;
pub(crate) mod out;
mod parser;
mod pull;
mod xml_text;

pub use crate::limits::XmlLimits;
pub use crate::xml::out::{ChildSpans, RootWriter, SpanKind, XmlWriteError, child_spans, split_document, to_bytes, write_element};
pub use el::{El, Tree};
pub use parser::{is_name, xml_char};
pub use pull::Pull;
pub use xml_text::{PullLimits, XmlText};

use crate::work::Work;
use parser::Parser;
pub(crate) use parser::external_id_only;
use std::borrow::Cow;
use std::fmt;

/// Why an XML part could not be read. The class words are those, which keeps for ODF.
/// An `offset` counts the bytes of the part from its first one, a byte order mark among them; in a UTF-16 part it counts the bytes of its text as UTF-8.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum XmlError {
    /// Not well-formed XML, or in an encoding R24 does not allow. Class `xml_malformed`.
    Malformed { offset: usize, message: String },
    /// A DTD, an entity declaration, or a reference to an entity other than the five predefined ones. Nothing is ever fetched or
    /// expanded: this is the refusal. Class `xml_entity_refused`.
    EntityRefused { offset: usize, what: String },
    /// Elements nested deeper than the limit. Class `xml_too_complex` (the spec's table has no word for a limit on XML).
    TooDeep { limit: usize },
    /// More items than the limit. Class `xml_too_complex`.
    TooManyNodes { limit: usize },
    /// An attribute name or value longer than the limit. Class `xml_too_complex`.
    AttributeTooLarge { limit: usize },
}

/// A child of an element.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Node {
    /// A child element.
    El(El),
    /// A run of text, references resolved, `CR LF` read as `LF`. Adjacent text and references are one run; a CDATA section is
    /// not part of one.
    Text(String),
    /// A CDATA section's content.
    CData(String),
    /// A comment's content, between `<!--` and `-->`.
    Comment(String),
    /// A processing instruction: its target and the rest of it (`<?NewValue V?>` is target `NewValue`, data `V`).
    Pi { target: String, data: String },
}

/// What a parse accepts beyond the default, each off by default.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ParseOptions {
    /// Accept, before the root, one DOCTYPE that carries only an external id (`<!DOCTYPE name PUBLIC "pubid" "system">` or
    /// `<!DOCTYPE name SYSTEM "system">`) and no internal subset, and ignore it: nothing is fetched and nothing is declared, so a reference
    /// to any entity but the five predefined ones is refused as it always is. Old OpenDocument writers put one in a package's manifest
    /// (the ODF plan's ruling; the census); every other DTD stays `xml_entity_refused`.
    pub allow_external_doctype: bool,
    /// Accept a declaration of the encoding `US-ASCII` (in any case) on a document that is UTF-8 with every byte of its text below 0x80, and read it as UTF-8 (a draw.io file from a tool that writes it).
    /// Off by default: the declaration is refused, as every encoding but UTF-8 and UTF-16 is. A document
    /// with a byte at or above 0x80, or that is UTF-16, is refused though this is on, and so is any other encoding: ASCII is the one text that is UTF-8 whatever it is
    /// called. The text is what follows a byte order mark, when there is one.
    pub allow_us_ascii: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Encoding {
    Utf8,
    Utf16,
}

/// How the bytes of a document are to be read, from their first bytes: the encoding, and the body that follows the byte order mark if there is one.
enum Form<'b> {
    Utf32,
    Utf8(&'b [u8]),
    Utf16 { body: &'b [u8], little: bool },
}

/// What a parse of some bytes holds besides the tree it builds, at the most, told from the bytes' first bytes and their length and without reading them: for a caller that
/// keeps a budget of memory and counts what a parse needs before it parses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParseSize {
    /// The text the parse reads, at the most, in bytes of UTF-8. A tree holds no more of its characters than this, in the strings of its names, values and text.
    /// The bytes themselves in UTF-8; in UTF-16 a unit of two bytes is at most three bytes of UTF-8, so one and a half times the bytes.
    pub text_bytes: u64,
    /// The bytes of a copy of the text that the parse makes and holds until it has done: none for UTF-8, which is read where it is, and all of the text for UTF-16,
    /// which is decoded into a string of its own.
    pub copy_bytes: u64,
}

/// Why a DOCTYPE is refused: its spelling after `<!DOCTYPE`, or its form.
pub(crate) enum DoctypeRefusal {
    Spelling,
    Dtd,
}

impl XmlError {
    /// The error with its place `bytes` further on: the bytes of a mark that stands before the text.
    pub(crate) fn moved(self, bytes: usize) -> XmlError {
        match self {
            XmlError::Malformed { offset, message } => XmlError::Malformed { offset: offset.saturating_add(bytes), message },
            XmlError::EntityRefused { offset, what } => XmlError::EntityRefused { offset: offset.saturating_add(bytes), what },
            other => other,
        }
    }

    /// The class word: `xml_malformed`, `xml_entity_refused` (both R22) or `xml_too_complex` (this crate's).
    pub fn class(&self) -> &'static str {
        match self {
            XmlError::Malformed { .. } => "xml_malformed",
            XmlError::EntityRefused { .. } => "xml_entity_refused",
            XmlError::TooDeep { .. } | XmlError::TooManyNodes { .. } | XmlError::AttributeTooLarge { .. } => "xml_too_complex",
        }
    }
}

impl fmt::Display for XmlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            XmlError::Malformed { offset, message } => write!(f, "XML is not well-formed at byte {offset}: {}", message.escape_debug()),
            XmlError::EntityRefused { offset, what } => write!(f, "XML at byte {offset} has {}, which is refused", what.escape_debug()),
            XmlError::TooDeep { limit } => write!(f, "XML is nested deeper than {limit} elements"),
            XmlError::TooManyNodes { limit } => write!(f, "XML has more than {limit} items"),
            XmlError::AttributeTooLarge { limit } => write!(f, "an XML attribute is longer than {limit} bytes"),
        }
    }
}

impl std::error::Error for XmlError {}

/// Parses `bytes` with the default limits ([`XmlLimits::default`]). Gives the root element.
pub fn parse(bytes: &[u8]) -> Result<El, XmlError> {
    parse_with(bytes, &XmlLimits::default())
}

/// Parses `bytes` as one XML document with `limits`. Gives the root element.
///
/// **What it refuses**: a DTD of any kind, an entity declaration, and a reference to any entity but the
/// five predefined ones, as `xml_entity_refused`, before anything is expanded: no entity is ever expanded, and nothing is fetched, since
/// no external identifier is followed (the one exception is [`ParseOptions::allow_external_doctype`]). A declared encoding that is not
/// UTF-8 or UTF-16 is an error (see [`ParseOptions::allow_us_ascii`]), as is a document that is not well-formed: a mismatched or
/// missing end tag, a second root, text outside the root, a duplicate attribute, a bad character reference, a character XML 1.0 does not
/// allow (a literal control character or NUL, in text, an attribute, CDATA, a comment or an instruction), `]]>` in text, `--` in a
/// comment, and attributes not separated by white space. Unclosed elements and unknown entities are errors, never folded up or dropped
/// silently, because a damaged part must be heard.
///
/// **What it bounds** ([`XmlLimits`]): depth, items (elements, text runs, comments, instructions and attributes, each one), and the size
/// of an attribute name or value. The tree is built with an explicit stack, so no input makes the parser recurse, and it is never deeper
/// than [`XML_DEPTH_CEILING`](crate::limits::XML_DEPTH_CEILING), so dropping or cloning one recurses a bounded depth too. What a parse
/// costs is counted by [`parse_counted`] in [`Work::xml_events`], one for each event the pull parser gives.
pub fn parse_with(bytes: &[u8], limits: &XmlLimits) -> Result<El, XmlError> {
    parse_counted(bytes, limits, &mut Work::default())
}

/// Parses `bytes` as one XML document with `limits`, and adds the events read to `work` (whether it parses or is refused). Gives the
/// root element.
pub fn parse_counted(bytes: &[u8], limits: &XmlLimits, work: &mut Work) -> Result<El, XmlError> {
    parse_with_options(bytes, limits, ParseOptions::default(), work)
}

/// [`parse_counted`], and the items the parse counted against `limits.max_nodes`, which are the items of the tree it made (the elements, the attributes and the other nodes, as the limit
/// counts them): for a caller that parses ahead of its turn with a limit that is not the one it will hold the tree to, and keeps the tree when its items are within that one.
/// **A tree of `n` items parsed within `limits` is the tree that a parse within any limit of `n` or more makes**, the same events and the same bytes, since a limit only ever ends a parse.
pub fn parse_measured(bytes: &[u8], limits: &XmlLimits, work: &mut Work) -> Result<(El, usize), XmlError> {
    let (text, encoding, mark) = decode(bytes)?;
    let mut parser = Parser::new(&text, encoding, mark, limits, ParseOptions::default());
    let out = parser.run();
    work.xml_events = work.xml_events.saturating_add(parser.events);
    out.map(|root| (root, parser.nodes))
}

/// [`parse_counted`], with `options`.
pub fn parse_with_options(bytes: &[u8], limits: &XmlLimits, options: ParseOptions, work: &mut Work) -> Result<El, XmlError> {
    let (text, encoding, mark) = decode(bytes)?;
    let mut parser = Parser::new(&text, encoding, mark, limits, options);
    let out = parser.run();
    work.xml_events = work.xml_events.saturating_add(parser.events);
    out
}

fn malformed(offset: usize, message: impl Into<String>) -> XmlError {
    XmlError::Malformed { offset, message: message.into() }
}

/// Whether a DOCTYPE of `content` is accepted: the caller asks for one, it is written `<!DOCTYPE` and a space (the pull parser takes the keyword in
/// any case and with no space after it, which XML 1.0 production 28 does not), it stands before the root and none was seen, and it holds a name
/// and an external id and no internal subset. It is read and ignored.
pub(crate) fn doctype_accepted(
    allow_external_doctype: bool,
    spelled: bool,
    in_prolog: bool,
    doctype_seen: bool,
    content: &str,
) -> Result<(), DoctypeRefusal> {
    if !allow_external_doctype {
        return Err(DoctypeRefusal::Dtd);
    }
    if !spelled {
        return Err(DoctypeRefusal::Spelling);
    }
    if !in_prolog || doctype_seen || !external_id_only(content) {
        return Err(DoctypeRefusal::Dtd);
    }
    Ok(())
}

/// UTF-16 to text. An unpaired surrogate, or half a unit at the end, is an error and not a replacement character. **The text is made at the size it ends with**:
/// the first pass measures it (and finds the unpaired surrogate), the second fills a string that has room for exactly that, so that the string is never grown
/// by doubling, which would hold up to twice the text for a moment, and a caller that counts the memory of a parse knows what it holds ([`parse_size`]).
fn decode_utf16(body: &[u8], little: bool) -> Result<String, XmlError> {
    let (pairs, rest) = body.as_chunks::<2>();
    if !rest.is_empty() {
        return Err(malformed(body.len(), "UTF-16 that ends in half a unit"));
    }
    let units = || pairs.iter().map(|pair| if little { u16::from_le_bytes(*pair) } else { u16::from_be_bytes(*pair) });
    let mut size = 0usize;
    for decoded in char::decode_utf16(units()) {
        size = size.saturating_add(decoded.map_err(|_| malformed(0, "an unpaired surrogate in UTF-16"))?.len_utf8());
    }
    let mut text = String::with_capacity(size);
    text.extend(char::decode_utf16(units()).flatten());
    Ok(text)
}

fn decode_utf8(body: &[u8]) -> Result<&str, XmlError> {
    std::str::from_utf8(body).map_err(|e| malformed(e.valid_up_to(), "bytes that are not UTF-8"))
}

/// The encoding of `bytes` (UTF-8 or UTF-16, nothing else). A byte order mark is dropped; a document with no mark is UTF-16 only when it begins `<?` in that
/// encoding, as XML 1.0 appendix F says, and UTF-8 otherwise.
fn form_of(bytes: &[u8]) -> Form<'_> {
    if bytes.starts_with(&[0xFF, 0xFE, 0x00, 0x00]) || bytes.starts_with(&[0x00, 0x00, 0xFE, 0xFF]) {
        Form::Utf32
    } else if let Some(body) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        Form::Utf8(body)
    } else if let Some(body) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        Form::Utf16 { body, little: true }
    } else if let Some(body) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        Form::Utf16 { body, little: false }
    } else if bytes.starts_with(&[b'<', 0, b'?', 0]) {
        Form::Utf16 { body: bytes, little: true }
    } else if bytes.starts_with(&[0, b'<', 0, b'?']) {
        Form::Utf16 { body: bytes, little: false }
    } else {
        Form::Utf8(bytes)
    }
}

/// The text of the document, the encoding it was in, and the bytes of the UTF-8 byte order mark before it.
fn decode(bytes: &[u8]) -> Result<(Cow<'_, str>, Encoding, usize), XmlError> {
    match form_of(bytes) {
        Form::Utf32 => Err(malformed(0, "UTF-32 is not an encoding of this reader")),
        Form::Utf8(body) => {
            let mark = bytes.len().saturating_sub(body.len());
            decode_utf8(body).map(|s| (Cow::Borrowed(s), Encoding::Utf8, mark)).map_err(|e| e.moved(mark))
        }
        Form::Utf16 { body, little } => decode_utf16(body, little).map(|text| (Cow::Owned(text), Encoding::Utf16, 0)),
    }
}

/// What a parse of `bytes` holds besides the tree ([`ParseSize`]). Bytes that are not text of this reader's encodings (UTF-32) are refused by the parse before
/// it makes anything, and are sized as UTF-8.
#[must_use]
pub fn parse_size(bytes: &[u8]) -> ParseSize {
    match form_of(bytes) {
        Form::Utf16 { body, .. } => {
            let text = (body.len() as u64).saturating_mul(3) / 2;
            ParseSize { text_bytes: text, copy_bytes: text }
        }
        Form::Utf8(_) | Form::Utf32 => ParseSize { text_bytes: bytes.len() as u64, copy_bytes: 0 },
    }
}

/// The place and the character of the first one in `text` that XML 1.0 does not allow in a document (a control character other than tab, line
/// feed and carriage return, NUL included, or U+FFFE or U+FFFF), found a byte at a time: in UTF-8 those are the bytes below 0x20 and the sequences
/// EF BF BE and EF BF BF (surrogates cannot be in a `str`).
pub fn first_bad_char(text: &str) -> Option<(usize, char)> {
    let bytes = text.as_bytes();
    for (at, &b) in bytes.iter().enumerate() {
        let bad = (b < 0x20 && !matches!(b, b'\t' | b'\n' | b'\r')) || (b == 0xEF && matches!(bytes.get(at + 1..at + 3), Some([0xBF, 0xBE | 0xBF])));
        if bad {
            return text.get(at..).and_then(|rest| rest.chars().next()).map(|c| (at, c));
        }
    }
    None
}

/// The place in the text of `bytes` that the `offset` of an [`XmlError`] names: the text begins after a UTF-8 byte order mark, which the offset counts.
pub fn offset_in_text(bytes: &[u8], offset: usize) -> usize {
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) { offset.saturating_sub(3) } else { offset }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/container/src/xml/tests.rs"]
mod tests;
