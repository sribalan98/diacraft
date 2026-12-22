//! The grammar of a style string (S-R1), in one pass.
//!
//! A style is split at every `;`. A piece holding `=` is a pair: the key is everything before the first `=`, the value everything after it (so a value may hold `=`, as the padding of
//! Base64 does). A piece with no `=` is the name of a named style. An empty piece is nothing, so a trailing `;` is optional, and a megabyte of `;` is a million empty pieces and no
//! more. **Nothing is trimmed and case counts**: ` fillColor` with a leading space is another key. The pieces are applied left to right, each over what came before.

mod piece;
mod pieces;

pub use piece::Piece;
pub use pieces::Pieces;

/// The pieces of `style`, in order, empty ones included (a style of `n` bytes has at most `n + 1`, and the walk is one pass).
pub fn pieces(style: &str) -> Pieces<'_> {
    Pieces { rest: Some(style), offset: 0 }
}
