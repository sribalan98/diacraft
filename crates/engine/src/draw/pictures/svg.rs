//! An SVG as a picture: what Insert › Pictures, a dropped file, a copied file and File › Open take
//! for one, its size on paper, what refuses it and what is held and shown as a placeholder.
//!
//! **What is held.** The bytes the file holds, as media typed `image/svg+xml` under `ForeignType` `Bitmap` (the form the draw.io, `.odg` and VSDX readers give an SVG picture), shown through its
//! PNG stand-in (`picture_standin.rs`). An **SVGZ** (a gzip stream) is inflated, and the inflated bytes are what is held, so that every writer holds a plain SVG.
//!
//! **Budgets.** An SVG file is at most [`MAX_SVG_PICTURE_BYTES`] (the SVG reader's cap), and an SVGZ inflates to no more: the inflation stops there. Nothing an SVG names is fetched or run
//! (the reader's own rule). A drawing the reader does not draw is held as it is and shown as a placeholder: the person's picture is never lost.

use std::sync::Arc;

use diacraft_container::Work;
use diacraft_container::inflate::{self, InflateError};
use diacraft_svg::read::{Limits, ReadError, read as read_svg, stated_size};

use super::{Format, Info, no_size};
use crate::draw::Problem;

/// The most bytes of an SVG, inflated or not: the SVG reader's cap, past which nothing could draw or convert it.
pub(crate) const MAX_SVG_PICTURE_BYTES: u64 = Limits::CEILING.max_input_bytes as u64;

/// The most bytes [`inflate_head`] reads: enough to tell an SVG by its root.
pub(crate) const HEAD_BYTES: usize = 64 * 1024;

/// What a file's bytes are, as a picture to insert.
#[derive(Clone, Debug, PartialEq)]
pub struct Taken {
    pub info: Info,
    /// The bytes the drawing is to hold.
    pub bytes: Arc<[u8]>,
    /// Whether the file was an SVGZ, whose inflated bytes are held.
    pub compressed: bool,
    /// Whether the picture is drawn and not shown as a placeholder (what the stand-in's draw says besides).
    pub drawn: bool,
    /// Why it is not, in words.
    pub note: Option<String>,
}

pub(super) fn not_a_picture() -> Problem {
    Problem::bad(format!("the file is not a picture DiaCraft holds: it takes {}, told by the bytes and not by the name", super::WORDS_PICTURES))
}

/// The refusal of an SVG past the most an SVG may be.
pub(crate) fn too_large() -> Problem {
    Problem::bad(format!("the SVG is larger than the {} MiB an SVG picture may be", MAX_SVG_PICTURE_BYTES / (1024 * 1024)))
}

/// Whether the bytes start a gzip stream (RFC 1952), which is what an SVGZ is.
pub(crate) fn is_gzip(bytes: &[u8]) -> bool {
    bytes.starts_with(&[0x1F, 0x8B])
}

/// The first bytes a gzip stream inflates to, at most [`HEAD_BYTES`], whether or not the rest of it can be read. `None` when not a byte of it can be.
pub(crate) fn inflate_head(bytes: &[u8]) -> Option<Vec<u8>> {
    inflate::gzip_head(bytes, HEAD_BYTES).ok()
}

/// The bytes a gzip stream inflates to, never more than [`MAX_SVG_PICTURE_BYTES`].
///
/// # Errors
/// In words, for a stream that is damaged or cut short, one that inflates past the cap, and memory that ran out.
pub(super) fn inflate_svgz(bytes: &[u8]) -> Result<Vec<u8>, Problem> {
    let limits = inflate::Limits { max_out: MAX_SVG_PICTURE_BYTES, ratio: None };
    inflate::gzip(bytes, &limits, &mut Work::default()).map_err(|e| match e {
        InflateError::TooLarge { .. } => {
            Problem::bad(format!("the SVGZ inflates to more than the {} MiB an SVG picture may be", MAX_SVG_PICTURE_BYTES / (1024 * 1024)))
        }
        InflateError::OutOfMemory => Problem::failed("there is not enough memory to inflate the SVGZ"),
        InflateError::Damaged | InflateError::Ratio => Problem::bad("the SVGZ file is broken or cut short: its gzip stream cannot be read"),
    })
}

/// An SVG (`bytes`, inflated when the file was an SVGZ) as a picture.
///
/// # Errors
/// In words: bytes past the cap, XML the reader will not read, a root that is no `svg`, and a root of a size of 0 or one the reader cannot use.
pub(super) fn take(bytes: Vec<u8>, compressed: bool) -> Result<Taken, Problem> {
    if bytes.len() as u64 > MAX_SVG_PICTURE_BYTES {
        return Err(too_large());
    }
    let refused = |why: ReadError| match why {
        ReadError::NotSvg => not_a_picture(),
        ReadError::Xml { .. } => Problem::bad(format!("the file is not a picture DiaCraft holds: {why}")),
        ReadError::Empty => no_size(),
        why => Problem::bad(why.to_string()),
    };
    let (size, drawn, note) = match read_svg(&bytes, &Limits::default()) {
        Ok(selection) => (selection.size, true, None),
        Err(why @ (ReadError::NotSvg | ReadError::Xml { .. })) => return Err(refused(why)),
        // The reader draws no such picture: it is held with the size its root states, unless that is none (a root of a size of 0 or one past use refuses it).
        Err(why) => {
            let size = stated_size(&bytes, &Limits::default()).map_err(refused)?;
            (size, false, Some(held_words(&why)))
        }
    };
    let info = Info { format: Format::Svg, width: size.0, height: size.1 };
    Ok(Taken { info, bytes: Arc::from(bytes), compressed, drawn, note })
}

/// Why an SVG is held and shown as a placeholder, in words (the answer's `note`).
fn held_words(why: &ReadError) -> String {
    let kept = "it is kept as it is and shown as a placeholder";
    match why {
        ReadError::Unsupported { features } => {
            let words: Vec<&str> = features.iter().map(|f| f.words()).collect();
            format!("the SVG holds {}, which DiaCraft does not draw: {kept}", words.join(", "))
        }
        ReadError::TooLarge { what, limit } => format!("the SVG holds more than {limit} {what}, which is past what DiaCraft draws: {kept}"),
        ReadError::Malformed { element, what } => format!("the SVG has a value DiaCraft cannot read (a {element} element has {what}): {kept}"),
        ReadError::Empty => "the SVG draws nothing: it is kept as it is and shows as an empty picture".to_owned(),
        // These refuse the picture, and never reach here.
        ReadError::NotSvg | ReadError::Xml { .. } => format!("the SVG cannot be read: {kept}"),
    }
}

/// What an insertion says when the drawing of an SVG took more than its second.
pub(super) fn slow_words() -> &'static str {
    "the SVG takes too long to draw: it is kept as it is and shown as a placeholder"
}

/// What an insertion says of an SVG past what is drawn at once (the bounds of an open).
pub(super) fn large_words() -> &'static str {
    "the SVG is larger than DiaCraft draws at once: it is kept as it is and shown as a placeholder"
}
