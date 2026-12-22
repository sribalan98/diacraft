//! A kind of picture that a PNG stands in for.

use crate::parts::shape::Media;
use std::borrow::Cow;

/// The SVG namespace.
const SVG_NS: &str = "http://www.w3.org/2000/svg";

/// The most bytes of a text looked through for its root element.
const ROOT_HEAD_BYTES: usize = 64 * 1024;

/// The most attributes of a root element looked through for its namespace.
const ROOT_ATTRS: usize = 256;

/// A kind of picture that a PNG stands in for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Original {
    Svg,
    Webp,
}

impl Original {
    /// The media type.
    pub fn media_type(self) -> &'static str {
        match self {
            Original::Svg => "image/svg+xml",
            Original::Webp => "image/webp",
        }
    }

    /// The extension of a file or a part of this kind.
    pub fn extension(self) -> &'static str {
        match self {
            Original::Svg => "svg",
            Original::Webp => "webp",
        }
    }

    /// What the bytes alone say.
    pub fn of_bytes(bytes: &[u8]) -> Option<Original> {
        if is_webp(bytes) {
            Some(Original::Webp)
        } else if is_svg(bytes) {
            Some(Original::Svg)
        } else {
            None
        }
    }

    /// What a picture is: by its bytes, or an SVG by the type it was given when its bytes are text of XML (an SVG whose root is not `svg` is
    /// still one a person was told they have: it is carried, and a placeholder stands in for it). Bytes of another picture format are that
    /// format whatever type is claimed.
    pub fn of_media(media: &Media) -> Option<Original> {
        Original::of_bytes(&media.bytes).or_else(|| {
            let claimed = media.content_type.split(';').next().unwrap_or_default().trim();
            (claimed.eq_ignore_ascii_case(Original::Svg.media_type()) && looks_like_xml(&media.bytes)).then_some(Original::Svg)
        })
    }
}

/// Whether the bytes begin a RIFF file of the form `WEBP`.
pub fn is_webp(bytes: &[u8]) -> bool {
    bytes.get(..4) == Some(b"RIFF".as_slice()) && bytes.get(8..12) == Some(b"WEBP".as_slice())
}

/// Whether the bytes are text whose root element is `svg` in the SVG namespace, or `svg` with no prefix and no namespace.
pub fn is_svg(bytes: &[u8]) -> bool {
    head(bytes).is_some_and(|text| root_is_svg(&text))
}

/// Whether the bytes could be XML text: after a byte order mark and white space, `<`.
fn looks_like_xml(bytes: &[u8]) -> bool {
    head(bytes).is_some_and(|text| text.trim_ascii_start().first() == Some(&b'<'))
}

/// The head of the bytes as UTF-8 text's bytes: as they are, or made of UTF-16 when they begin with its byte order mark. Bytes that are not XML
/// at all (a first byte other than white space and `<`) are told by that byte alone, so a walk over many pictures costs them nothing.
fn head(bytes: &[u8]) -> Option<Cow<'_, [u8]>> {
    let head = bytes.get(..bytes.len().min(ROOT_HEAD_BYTES))?;
    let utf16 = |big: bool, body: &[u8]| {
        let units = body.as_chunks::<2>().0.iter().map(|&pair| if big { u16::from_be_bytes(pair) } else { u16::from_le_bytes(pair) });
        char::decode_utf16(units).map_while(Result::ok).collect::<String>().into_bytes()
    };
    match head {
        [0xFF, 0xFE, body @ ..] => Some(Cow::Owned(utf16(false, body))),
        [0xFE, 0xFF, body @ ..] => Some(Cow::Owned(utf16(true, body))),
        _ => {
            let body = head.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(head);
            (body.trim_ascii_start().first() == Some(&b'<')).then_some(Cow::Borrowed(body))
        }
    }
}

/// Where `needle` first stands in `hay`.
fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

/// Whether the root element of the XML text `text` is SVG's. The walk is linear: each round passes what it looked through.
fn root_is_svg(mut text: &[u8]) -> bool {
    // What may stand before the root: white space, the declaration, instructions, comments and a document type.
    loop {
        text = text.trim_ascii_start();
        let end: &[u8] = if text.starts_with(b"<?") {
            b"?>"
        } else if text.starts_with(b"<!--") {
            b"-->"
        } else if text.starts_with(b"<!") {
            // A document type with declarations of its own ends at the bracket that closes them.
            match text.iter().position(|&b| b == b'[' || b == b'>') {
                Some(at) if text.get(at) == Some(&b'[') => b"]>",
                Some(_) => b">",
                None => return false,
            }
        } else {
            break;
        };
        let Some(at) = find(text, end) else { return false };
        let Some(rest) = text.get(at.saturating_add(end.len())..) else { return false };
        text = rest;
    }
    let Some(tag) = text.strip_prefix(b"<") else { return false };
    let space_or_end = |b: &u8| b.is_ascii_whitespace() || *b == b'>' || *b == b'/';
    let at = tag.iter().position(space_or_end).unwrap_or(tag.len());
    let Some((name, mut rest)) = tag.split_at_checked(at) else { return false };
    let colon = name.iter().position(|&b| b == b':');
    let (prefix, local) = match colon {
        Some(at) => (name.get(..at).unwrap_or_default(), name.get(at.saturating_add(1)..).unwrap_or_default()),
        None => (&[][..], name),
    };
    if local != b"svg" || rest.is_empty() {
        return false;
    }
    let declaration = if prefix.is_empty() { b"xmlns".to_vec() } else { [b"xmlns:", prefix].concat() };
    for _ in 0..ROOT_ATTRS {
        rest = rest.trim_ascii_start();
        if matches!(rest.first(), None | Some(b'>' | b'/')) {
            break;
        }
        let Some(eq) = rest.iter().position(|&b| b == b'=') else { return false };
        let (attr, after) =
            (rest.get(..eq).unwrap_or_default().trim_ascii_end(), rest.get(eq.saturating_add(1)..).unwrap_or_default().trim_ascii_start());
        let Some((&quote, value)) = after.split_first().filter(|(q, _)| matches!(q, b'"' | b'\'')) else { return false };
        let Some(close) = value.iter().position(|&b| b == quote) else { return false };
        if attr == declaration.as_slice() {
            let value = value.get(..close);
            return value == Some(SVG_NS.as_bytes()) || (prefix.is_empty() && value == Some(b"".as_slice()));
        }
        rest = value.get(close.saturating_add(1)..).unwrap_or_default();
    }
    // No declaration: a root with no prefix is read as SVG, a prefixed one names no namespace.
    prefix.is_empty()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/doc/src/held/standin/original/tests.rs"]
mod tests;
