//! A picture that carries the scene it shows: a PNG with a text chunk, or an SVG with a `metadata` element.
use std::io::Write as _;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use flate2::{Compression, write::ZlibEncoder};

use super::{WriteError, grouped};

/// The media type of a scene: the keyword of the PNG's chunk, and the type the SVG's metadata names.
const SCENE_TYPE: &str = "application/vnd.excalidraw+json";
/// The most bytes of a picture with its scene.
pub const MAX_PICTURE_BYTES: usize = 256 << 20;

/// A byte of the packed scene as the JSON text of an envelope holds it: up to six letters, each of one byte, and how many.
///
/// Each byte stands for the character of its number. A quotation mark, a backslash and what JSON lets stand in no string are written as references.
pub(super) fn letters(byte: u8) -> ([u8; 6], usize) {
    let hex = |n: u8| if n < 10 { b'0' + n } else { b'a' + (n - 10) };
    match byte {
        b'"' | b'\\' => ([b'\\', byte, 0, 0, 0, 0], 2),
        0..0x20 | 0x7f => ([b'\\', b'u', b'0', b'0', hex(byte >> 4), hex(byte & 15)], 6),
        _ => ([byte, 0, 0, 0, 0, 0], 1),
    }
}

/// The envelope of a scene's text, one byte to a character: the text packed as a zlib stream.
fn envelope(scene: &[u8]) -> Result<Vec<u8>, WriteError> {
    let mut zlib = ZlibEncoder::new(Vec::new(), Compression::default());
    let packed = zlib.write_all(scene).and_then(|()| zlib.finish()).map_err(|_| WriteError::memory())?;
    let mut out = Vec::new();
    out.try_reserve(packed.len().saturating_mul(5) / 4).map_err(|_| WriteError::memory())?;
    out.extend_from_slice(br#"{"version":"1","encoding":"bstring","compressed":true,"encoded":""#);
    for byte in packed {
        let (letters, count) = letters(byte);
        out.extend_from_slice(letters.get(..count).unwrap_or(&letters));
    }
    out.extend_from_slice(br#""}"#);
    Ok(out)
}

fn too_large() -> WriteError {
    WriteError::large(format!("the picture with it has more than {} bytes", grouped(MAX_PICTURE_BYTES)))
}
fn unreadable() -> WriteError {
    WriteError { class: "scenejson_malformed", words: "the picture of it has no place for a scene".to_owned() }
}

/// The picture `png` with the scene in its first text chunk, right after its header, whatever else it holds.
pub fn png(png: &[u8], scene: &[u8]) -> Result<Vec<u8>, WriteError> {
    let text = envelope(scene)?;
    if png.len().saturating_add(text.len()).saturating_add(SCENE_TYPE.len() + 13) > MAX_PICTURE_BYTES {
        return Err(too_large());
    }
    diacraft_container::png_text::insert(png, SCENE_TYPE.as_bytes(), &text, MAX_PICTURE_BYTES).ok_or_else(unreadable)
}

/// The picture `svg` with the scene in the first children of its root.
pub fn svg(svg: &[u8], scene: &[u8]) -> Result<Vec<u8>, WriteError> {
    let at = root_content(svg).ok_or_else(unreadable)?;
    let (head, rest) = svg.split_at_checked(at).ok_or_else(unreadable)?;
    let payload = STANDARD.encode(envelope(scene)?);
    let metadata = format!(
        "<!-- svg-source:excalidraw --><metadata><!-- payload-type:{SCENE_TYPE} --><!-- payload-version:2 --><!-- payload-start -->{payload}<!-- payload-end --></metadata>"
    );
    if svg.len().saturating_add(metadata.len()) > MAX_PICTURE_BYTES {
        return Err(too_large());
    }
    Ok([head, metadata.as_bytes(), rest].concat())
}

/// Where the content of the root `svg` element begins: past a declaration, comments and a document type before it, and past the `>` of its start tag. `None` for a text whose root is
/// another element, or an `svg` element with no content.
fn root_content(svg: &[u8]) -> Option<usize> {
    let past = |from: usize, end: &[u8]| Some(from + svg.get(from..)?.windows(end.len()).position(|w| w == end)? + end.len());
    let mut at = if svg.starts_with(b"\xef\xbb\xbf") { 3 } else { 0 };
    loop {
        at += svg.get(at..)?.iter().position(|b| !b.is_ascii_whitespace())?;
        let rest = svg.get(at..)?;
        at = if rest.starts_with(b"<?") {
            past(at, b"?>")?
        } else if rest.starts_with(b"<!--") {
            past(at, b"-->")?
        } else if rest.starts_with(b"<!") {
            past(at, b">")?
        } else if rest.starts_with(b"<svg") && rest.get(4).is_some_and(|b| b.is_ascii_whitespace() || *b == b'>') {
            break;
        } else {
            return None;
        };
    }
    let mut quote = None;
    for (n, byte) in svg.get(at..)?.iter().enumerate() {
        match (quote, byte) {
            (None, b'"' | b'\'') => quote = Some(*byte),
            (None, b'>') => return (svg.get(at + n - 1) != Some(&b'/')).then_some(at + n + 1),
            (Some(open), _) if open == *byte => quote = None,
            _ => {}
        }
    }
    None
}

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/scenejson/src/write/carrier/kani_proofs.rs"]
mod kani_proofs;
