//! Cuts a label into pieces.

use super::Piece;

/// Cuts a label into pieces. Each call looks at the bytes of its own piece and no other.
pub(super) struct Pieces<'a> {
    pub(super) rest: &'a str,
}

impl<'a> Pieces<'a> {
    /// The next piece: `Err` for a `<` that nothing closes.
    pub(super) fn next(&mut self) -> Option<Result<Piece<'a>, ()>> {
        if self.rest.is_empty() {
            return None;
        }
        let (piece, length) = if let Some(inside) = self.rest.strip_prefix("<!--") {
            let Some(end) = inside.find("-->") else { return Some(Err(())) };
            (Piece::Comment, end.saturating_add(7))
        } else if let Some(inside) = self.rest.strip_prefix('<') {
            let Some(end) = tag_end(inside) else { return Some(Err(())) };
            (Piece::Tag(inside.get(..end).unwrap_or_default()), end.saturating_add(2))
        } else {
            let end = self.rest.find('<').unwrap_or(self.rest.len());
            (Piece::Text(self.rest.get(..end).unwrap_or_default()), end)
        };
        self.rest = self.rest.get(length..).unwrap_or_default();
        Some(Ok(piece))
    }
}

/// Where the `>` that closes a tag stands in `inside`, the text after its `<`: the first one outside a quoted value.
fn tag_end(inside: &str) -> Option<usize> {
    let mut quote = None;
    inside.bytes().position(|byte| {
        match quote {
            Some(mark) if byte == mark => quote = None,
            None if matches!(byte, b'"' | b'\'') => quote = Some(byte),
            _ => {}
        }
        quote.is_none() && byte == b'>'
    })
}
