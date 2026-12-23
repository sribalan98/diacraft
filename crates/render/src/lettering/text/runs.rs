//! The body, piece and editor places of the text parts a block's runs are built from.

use diacraft_doc::TextPart;

use super::take_run_prefix;

/// The character, paragraph and tab markers in force while a text's parts are read.
pub(super) struct Markers {
    pub(super) cp: u32,
    pub(super) pp: u32,
    pub(super) tp: u32,
}

/// One piece of a part's text: what shows, how much was taken and whether it was cut.
pub(super) struct Piece {
    pub(super) text: String,
    pub(super) taken: usize,
    pub(super) cut_here: bool,
    pub(super) indent: bool,
    pub(super) prefix_len: usize,
}

pub(super) fn body_of<'a>(part: &'a TextPart, markers: &mut Markers) -> Option<&'a str> {
    match part {
        TextPart::Cp(ix) => {
            markers.cp = *ix;
            None
        }
        TextPart::Pp(ix) => {
            markers.pp = *ix;
            None
        }
        TextPart::Tp(ix) => {
            markers.tp = *ix;
            None
        }
        TextPart::Raw(_) | TextPart::OdfRaw(_) | TextPart::NativeRaw(_) => None,
        TextPart::Chars(s) => Some(s),
        TextPart::Fld { text, .. } => Some(text),
    }
}

pub(super) fn take_piece(body: &str, bytes_left: &mut usize, max_chars: usize, total: usize) -> Option<Piece> {
    let (prefix, clipped) = take_run_prefix(body, bytes_left);
    let whitespace = prefix.bytes().all(|b| matches!(b, b' ' | b'\t' | b'\n' | b'\r'));
    if clipped && whitespace {
        // The unread suffix decides whether this stretch is indentation.
        return None;
    }
    // A stretch of the file's own indentation between markers draws nothing.
    let indent = whitespace && prefix.contains('\n') && prefix.contains(' ');
    let text: String = if indent { String::new() } else { prefix.chars().take(max_chars - total).collect() };
    let cut_here = clipped || (!indent && text.len() < prefix.len());
    let taken = text.chars().count();
    Some(Piece { text, taken, cut_here, indent, prefix_len: prefix.len() })
}

pub(super) fn record_places(places: Option<&mut Vec<usize>>, part: &TextPart, piece: &Piece, total: usize, max_chars: usize) -> bool {
    let Some(places) = places.filter(|_| matches!(part, TextPart::Chars(_))) else {
        return false;
    };
    let count = if piece.indent { piece.prefix_len } else { piece.taken };
    if count > max_chars.saturating_sub(places.len()) {
        return true;
    }
    if piece.indent {
        places.resize(places.len() + count, total);
    } else {
        places.extend(total..total + piece.taken);
    }
    false
}
