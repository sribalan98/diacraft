//! String pictures: the text of a value put where the picture has `@`, in upper case for `@+` and in lower case for `@-`.

use super::dec::{BAD, to_lower, to_upper};
use super::{May, PictureFailure, Tok, is_ch};

/// A piece of the text a string picture prints.
#[derive(Clone, Copy)]
enum TextPiece<'t> {
    Lit(&'t str),
    Text,
    Upper,
    Lower,
    Char(char),
}

pub(super) fn string_picture(text: &str, toks: &[Tok], may: May<'_>) -> Result<String, PictureFailure> {
    // The pieces the output is made of, and its size, before any of it is built: a long text under a picture of thousands of `@` would otherwise ask for
    // gigabytes. Each case of the text is made once at most.
    let (mut upper, mut lower) = (None::<String>, None::<String>);
    let mut pieces: Vec<TextPiece> = Vec::new();
    let mut size = 0usize;
    let mut i = 0;
    while let Some(t) = toks.get(i) {
        let piece = match t {
            Tok::Lit(s) => TextPiece::Lit(s),
            Tok::Ch('@') => match toks.get(i + 1) {
                Some(n) if is_ch(n, '+') => {
                    i += 1;
                    upper.get_or_insert_with(|| to_upper(text));
                    TextPiece::Upper
                }
                Some(n) if is_ch(n, '-') => {
                    i += 1;
                    lower.get_or_insert_with(|| to_lower(text));
                    TextPiece::Lower
                }
                _ => TextPiece::Text,
            },
            Tok::Ch(c) => TextPiece::Char(*c),
        };
        size = size.saturating_add(match piece {
            TextPiece::Lit(s) => s.len(),
            TextPiece::Text => text.len(),
            TextPiece::Upper => upper.as_deref().map_or(0, str::len),
            TextPiece::Lower => lower.as_deref().map_or(0, str::len),
            TextPiece::Char(c) => c.len_utf8(),
        });
        pieces.push(piece);
        i += 1;
    }
    if size > crate::rules::MAX_TEXT_BYTES || !may(size) {
        return Err(BAD);
    }
    let mut out = String::with_capacity(size);
    for piece in pieces {
        match piece {
            TextPiece::Lit(s) => out.push_str(s),
            TextPiece::Text => out.push_str(text),
            TextPiece::Upper => out.push_str(upper.as_deref().unwrap_or_default()),
            TextPiece::Lower => out.push_str(lower.as_deref().unwrap_or_default()),
            TextPiece::Char(c) => out.push(c),
        }
    }
    Ok(out)
}
